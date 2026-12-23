//! Regeln, die sich an den Zeilen allein entscheiden lassen: innerhalb einer Zeile und
//! zwischen den Elementen einer Datei.
//!
//! Sie brauchen kein Modell. Leser und Schreiber legen jede Zeile vor, die eine aus der
//! Datei, die andere frisch erzeugt; deshalb gelten sie in allen vier Listen und in beiden
//! Richtungen. Welche Regel ein Element trifft, entscheiden seine Felder: Steht ein Element
//! oder Feld nicht in der Liste, bleibt die Regel folgenlos.
//!
//! Nicht hier steht, was erst das Modell zusammenführt, etwa mehrere Zeilen zu einem Start.

use alloc::{collections::BTreeSet, string::String, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::document::trim;
use crate::schema::codes::Klassentyp;
use crate::schema::{ElementDef, FieldDef, FieldType, ListDef, Listenart, Version};
use crate::value::Wertungsklasse;

/// So viele Felder hat höchstens ein Element; ein Test vergleicht das mit dem Schema.
const MAX_FIELDS: usize = 20;

/// Woher eine Zeile kommt.
#[derive(Clone, Copy)]
pub(crate) enum Origin {
    /// Beim Lesen: die Zeile der Datei.
    Line(u32),
    /// Beim Schreiben: die Stelle im Modell.
    Place(Place),
}

/// Eine Zeile, in ihre Felder zerlegt. Das geschieht einmal und ohne Speicher anzufordern:
/// Die Regeln laufen für jede Zeile einer Datei.
struct RowText<'t> {
    def: &'static ElementDef,
    /// Mit umgebendem Leerraum.
    fields: [&'t str; MAX_FIELDS],
    origin: Origin,
}

impl<'t> RowText<'t> {
    /// Das Feld an dieser Stelle; fehlt es in der Zeile, ist es leer.
    fn at(&self, position: usize) -> &'t str {
        self.fields.get(position).copied().map(trim).unwrap_or_default()
    }

    fn finding(&self, code: DiagnosticCode, field: &'static str) -> Finding {
        let finding = Finding::new(code).element(self.def.name).field(field);
        match self.origin {
            Origin::Line(line) => finding.line(line),
            Origin::Place(place) => finding.place(place),
        }
    }
}

/// Was in einer Liste nur einmal vorkommen darf.
struct Unique {
    element: &'static str,
    fields: &'static [&'static str],
    /// Ein Feld, das mitzählt, aber leer sein darf.
    optional: Option<&'static str>,
    /// Ein Feld, das Verschiedenes unterscheidet: Weicht es ab, bleibt es bei einer Warnung.
    distinct: Option<&'static str>,
    /// `AmbiguousReference`, wenn andere Zeilen auf den Eintrag zeigen, sonst
    /// `DuplicateEntry`.
    code: DiagnosticCode,
}

const fn key(element: &'static str, fields: &'static [&'static str]) -> Unique {
    let code = DiagnosticCode::AmbiguousReference;
    Unique { element, fields, optional: None, distinct: None, code }
}

const fn entry(element: &'static str, fields: &'static [&'static str]) -> Unique {
    Unique { code: DiagnosticCode::DuplicateEntry, ..key(element, fields) }
}

const UNIQUE: &[Unique] = &[
    key("ABSCHNITT", &["abschnittsnr"]),
    // Dieselbe Nummer mit anderer Art ist üblich, etwa Vorlauf und Finale.
    key("WETTKAMPF", &["wettkampfnr", "wettkampfart"]),
    key("WERTUNG", &["wertungsId"]),
    // Verschiedene Namen mit derselben Kennzahl sind verdächtig, aber eindeutig zu lesen.
    Unique { distinct: Some("vereinsbezeichnung"), ..key("VEREIN", &["vereinskennzahl"]) },
    key("KARIMELDUNG", &["nummerKampfrichter"]),
    key("TRAINER", &["nummerTrainer"]),
    key("PNMELDUNG", &["veranstaltungsId"]),
    key("STMELDUNG", &["veranstaltungsIdStaffel"]),
    entry("HANDICAP", &["veranstaltungsId"]),
    // Mehrere Wünsche für denselben Abschnitt sind sinnvoll, zweimal derselbe nicht.
    Unique {
        optional: Some("einsatzwunsch"),
        ..entry("KARIABSCHNITT", &["nummerKampfrichter", "abschnittsnummer"])
    },
    entry("STARTPN", &["veranstaltungsId", "wettkampfnummer"]),
    entry("STARTST", &["veranstaltungsIdStaffel", "wettkampfnummer"]),
    entry("STAFFELPERSON", &["veranstaltungsIdStaffel", "wettkampfnummer", "startnummer"]),
    entry("STAFFELPERSON", &["veranstaltungsIdStaffel", "wettkampfnummer", "veranstaltungsId"]),
];

/// Ein Verweis von einem Element auf ein anderes.
struct Reference {
    element: &'static str,
    fields: &'static [&'static str],
    target: &'static str,
    target_fields: &'static [&'static str],
    /// Ob das Ziel auch dahinter stehen darf.
    any_order: bool,
    /// Der Verweis gilt nur, wenn dieses Feld leer ist.
    without: Option<&'static str>,
}

const fn reference(
    element: &'static str,
    fields: &'static [&'static str],
    target: &'static str,
    target_fields: &'static [&'static str],
) -> Reference {
    Reference { element, fields, target, target_fields, any_order: false, without: None }
}

/// Das Feld, an dem ein doppelter Eintrag oder ein leerer Verweis gemeldet wird: das letzte, in
/// dem er sich von anderen derselben Person oder Staffel unterscheidet. Die Art eines Wettkampfs
/// ergänzt nur seine Nummer.
fn blamed(fields: &[&'static str]) -> Option<&'static str> {
    let numbers = fields.iter().rev().find(|field| !field.ends_with("wettkampfart"));
    numbers.copied()
}

/// Alle Verweise, die eine Zeile für sich allein nennt. Ergebnisse, Zeiten und Besetzung in
/// den Ergebnislisten fehlen: Dort ordnet das Modell zu und meldet, was nicht passt.
const REFERENCES: &[Reference] = &[
    reference("WETTKAMPF", &["abschnittsnr"], "ABSCHNITT", &["abschnittsnr"]),
    // Wettkämpfe stehen in der Reihenfolge, in der sie stattfinden; der Vorlauf muss nicht
    // davor stehen.
    Reference {
        any_order: true,
        ..reference(
            "WETTKAMPF",
            &["qualifikationswettkampfnr", "qualifikationswettkampfart"],
            "WETTKAMPF",
            &["wettkampfnr", "wettkampfart"],
        )
    },
    Reference {
        any_order: true,
        without: Some("qualifikationswettkampfart"),
        ..reference("WETTKAMPF", &["qualifikationswettkampfnr"], "WETTKAMPF", &["wettkampfnr"])
    },
    reference("KAMPFGERICHT", &["abschnittsnr"], "ABSCHNITT", &["abschnittsnr"]),
    reference(
        "WERTUNG",
        &["wettkampfnr", "wettkampfart"],
        "WETTKAMPF",
        &["wettkampfnr", "wettkampfart"],
    ),
    reference(
        "PFLICHTZEIT",
        &["wettkampfnr", "wettkampfart"],
        "WETTKAMPF",
        &["wettkampfnr", "wettkampfart"],
    ),
    reference("MELDEGELD", &["wettkampfnr"], "WETTKAMPF", &["wettkampfnr"]),
    reference("KARIABSCHNITT", &["nummerKampfrichter"], "KARIMELDUNG", &["nummerKampfrichter"]),
    reference("KARIABSCHNITT", &["abschnittsnummer"], "ABSCHNITT", &["abschnittsnr"]),
    reference("PNMELDUNG", &["nummerTrainer"], "TRAINER", &["nummerTrainer"]),
    reference("HANDICAP", &["veranstaltungsId"], "PNMELDUNG", &["veranstaltungsId"]),
    reference("STARTPN", &["veranstaltungsId"], "PNMELDUNG", &["veranstaltungsId"]),
    reference("STARTPN", &["wettkampfnummer"], "WETTKAMPF", &["wettkampfnr"]),
    reference("STARTST", &["veranstaltungsIdStaffel"], "STMELDUNG", &["veranstaltungsIdStaffel"]),
    reference("STARTST", &["wettkampfnummer"], "WETTKAMPF", &["wettkampfnr"]),
    // Eine Aufstellung ohne den Start ihrer Staffel meldet niemanden.
    reference(
        "STAFFELPERSON",
        &["veranstaltungsIdStaffel", "wettkampfnummer"],
        "STARTST",
        &["veranstaltungsIdStaffel", "wettkampfnummer"],
    ),
    reference("STAFFELPERSON", &["veranstaltungsId"], "PNMELDUNG", &["veranstaltungsId"]),
];

/// Elemente, von denen nur eins in der Datei stehen darf.
const EXCLUSIVE: [&str; 2] = ["LASTSCHRIFT", "BANKVERBINDUNG"];

/// Eine Regel innerhalb einer Zeile. Sie gilt für jedes Element, das alle Felder hat, und
/// bekommt deren Inhalt in derselben Reihenfolge.
struct Within {
    fields: &'static [&'static str],
    check: fn(&[&str], &RowText<'_>, &mut Report),
}

const WITHIN: &[Within] = &[
    Within { fields: &["technik", "ausuebung"], check: kicks },
    Within { fields: &["geschlecht", "zuordnungBestenliste"], check: bestenliste },
    Within { fields: &["wettkampfart", "qualifikationswettkampfnr"], check: qualifikation },
    Within { fields: &["meldegeldTyp", "wettkampfnr"], check: wettkampfmeldegeld },
    Within {
        fields: &["nationalitaet1", "nationalitaet2", "nationalitaet3"],
        check: nationalitaeten,
    },
    Within { fields: &["wertungsklasseTyp", "mindestJgAk", "maximalJgAk"], check: klasse },
];

/// Kicks sind Beinschläge des Schmetterlings.
fn kicks(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    if let &[technik, ausuebung @ ("KB" | "KR")] = values
        && technik != "S"
    {
        report.push(
            row.finding(DiagnosticCode::InvalidValue, "ausuebung")
                .value(ausuebung)
                .expected("technik S"),
        );
    }
}

/// Gemischte Wettkämpfe gehören nach der Norm zu `SW`. In echten Dateien ist das häufig
/// anders, etwa bei Masters; deshalb nie ein Fehler.
fn bestenliste(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    if let &["X", zuordnung] = values
        && !matches!(zuordnung, "" | "SW")
    {
        report.push(
            row.finding(DiagnosticCode::InvalidValue, "zuordnungBestenliste")
                .severity(Severity::Warning)
                .value(zuordnung)
                .expected("SW"),
        );
    }
}

/// Zwischenlauf und Finale nennen den Lauf, über den man sich qualifiziert. Echte Dateien
/// lassen das oft weg, etwa bei direkten Finals; geschrieben werden sie trotzdem.
///
/// In der Meldeliste ist schon die Wettkampfart selbst einen Hinweis wert. Ein zweiter zur
/// selben Zeile sagte nichts Neues.
fn qualifikation(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    if matches!(values, ["Z" | "F", ""]) && report.listenart != Listenart::Vereinsmeldeliste {
        let code = DiagnosticCode::ConditionalFieldRequired;
        report.push(row.finding(code, "qualifikationswettkampfnr"));
    }
}

/// Ohne Wettkampf sagt das Wettkampfmeldegeld nicht, wofür es gilt.
fn wettkampfmeldegeld(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    if let &[typ, ""] = values
        && typ.eq_ignore_ascii_case("Wkmeldegeld")
    {
        report.push(
            row.finding(DiagnosticCode::ConditionalFieldRequired, "wettkampfnr")
                .severity(Severity::Error),
        );
    }
}

/// Die zweite Nationalität setzt die erste voraus, die dritte die zweite.
fn nationalitaeten(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    let field = match values {
        ["", rest @ ..] if rest.iter().any(|value| !value.is_empty()) => "nationalitaet1",
        [_, "", third] if !third.is_empty() => "nationalitaet2",
        _ => return,
    };
    let severity = if report.rejects_wrong_form() { Severity::Error } else { Severity::Warning };
    report.push(row.finding(DiagnosticCode::ConditionalFieldRequired, field).severity(severity));
}

/// Grenzen, die nicht zum Typ der Klasse passen, etwa `JG;A`.
fn klasse(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    let &[typ, von, bis] = values else { return };
    let typ = <Klassentyp as FieldType>::decode(typ, report.version);
    let is_age = typ == Some(Klassentyp::Altersklasse);
    let klasse = Wertungsklasse::from_cells(typ, von, bis);
    if let (true, Wertungsklasse::Offen, Origin::Line(line)) = (is_age, &klasse, row.origin) {
        report.note_open_age(line, row.def.name);
    }
    if let Some(mismatch) = klasse.mismatch() {
        report.push(
            row.finding(DiagnosticCode::InvalidValue, mismatch.field)
                .value(mismatch.value)
                .expected(mismatch.expected),
        );
    }
}

/// Felder eines Elements mit ihrer Stelle in der Zeile.
type Positions = Vec<Position>;
type Position = (usize, &'static FieldDef);

/// So viele Felder hat höchstens ein Schlüssel oder eine Regel.
const MAX_PARTS: usize = 3;

/// Ein Schlüssel aus bis zu drei Feldern, siehe [`part_of`].
type Key = [u64; MAX_PARTS];

/// Ein Eintrag aus [`UNIQUE`] mit den Stellen seiner Felder.
struct UniqueRule {
    rule: &'static Unique,
    at: Positions,
    optional: Option<Position>,
    distinct: Option<Position>,
    /// Schon vorgekommene Schlüssel.
    seen: BTreeSet<Key>,
    /// Dasselbe mit dem Feld aus `distinct`.
    named: BTreeSet<(Key, String)>,
}

/// Was für ein Element der Liste zu prüfen ist, mit aufgelösten Stellen der Felder.
#[derive(Default)]
struct ElementRules {
    within: Vec<(&'static Within, Positions)>,
    unique: Vec<UniqueRule>,
    /// Als Ziel: Stellen und Index in `targets`.
    target: Vec<(Positions, usize)>,
    /// Verweis, Stellen, Stelle des Felds aus `without`, Index in `targets`.
    references: Vec<(&'static Reference, Positions, Option<Position>, usize)>,
    exclusive: Option<usize>,
    /// So viele Felder vom Anfang der Zeile brauchen die Regeln.
    needed: usize,
}

impl ElementRules {
    fn needs(&mut self, at: &Positions) {
        let last = at.iter().map(|&(position, _)| position + 1).max().unwrap_or_default();
        self.needed = self.needed.max(last);
    }
}

/// Ein Verweis, dessen Ziel bis zu dieser Zeile noch nicht vorkam.
struct Open {
    reference: &'static Reference,
    target: usize,
    key: Key,
    origin: Origin,
    finding: Finding,
}

/// Prüft die Zeilen einer Datei der Reihe nach.
pub(crate) struct RowRules {
    /// Je Element der Liste, in der Reihenfolge der [`ListDef`].
    elements: Vec<ElementRules>,
    /// Ziele von Verweisen: Element, Felder und vorgekommene Schlüssel.
    targets: Vec<(&'static str, &'static [&'static str], BTreeSet<Key>)>,
    open: Vec<Open>,
    /// Zeile und Stelle der Elemente aus [`EXCLUSIVE`].
    exclusive: [Option<Finding>; 2],
}

impl RowRules {
    pub(crate) fn new(list: &'static ListDef, version: Version) -> Self {
        let mut rules = Self {
            elements: list.elements.iter().map(|_| ElementRules::default()).collect(),
            targets: Vec::new(),
            open: Vec::new(),
            exclusive: [None, None],
        };
        let defs = || list.elements.iter().map(|occurrence| occurrence.def);
        let find = |element: &str, fields: &[&str]| {
            let def = defs().find(|def| def.name == element)?;
            positions(def, fields, version)
        };

        for unique in UNIQUE {
            let Some(at) = find(unique.element, unique.fields) else { continue };
            let single = |field| find(unique.element, &[field])?.first().copied();
            let optional = unique.optional.and_then(single);
            let distinct = unique.distinct.and_then(single);
            for (element, def) in rules.elements.iter_mut().zip(defs()) {
                if def.name == unique.element {
                    element.needs(&at);
                    element.needs(&optional.into_iter().chain(distinct).collect());
                    element.unique.push(UniqueRule {
                        rule: unique,
                        at: at.clone(),
                        optional,
                        distinct,
                        seen: BTreeSet::new(),
                        named: BTreeSet::new(),
                    });
                }
            }
        }
        for reference in REFERENCES {
            let (Some(from), Some(to)) = (
                find(reference.element, reference.fields),
                find(reference.target, reference.target_fields),
            ) else {
                continue;
            };
            let without = reference
                .without
                .and_then(|field| find(reference.element, &[field])?.first().copied());
            let target = rules.target(reference.target, reference.target_fields, &to, list);
            for (element, def) in rules.elements.iter_mut().zip(defs()) {
                if def.name == reference.element {
                    element.needs(&from);
                    element.needs(&without.into_iter().collect());
                    element.references.push((reference, from.clone(), without, target));
                }
            }
        }
        for (element, def) in rules.elements.iter_mut().zip(defs()) {
            element.exclusive = EXCLUSIVE.iter().position(|&name| name == def.name);
            element.within = WITHIN
                .iter()
                .filter_map(|rule| Some((rule, positions(def, rule.fields, version)?)))
                .collect();
            for (_, at) in &element.within {
                let last = at.iter().map(|&(position, _)| position + 1).max();
                element.needed = element.needed.max(last.unwrap_or_default());
            }
            if element.exclusive.is_some() {
                element.needed = element.needed.max(1);
            }
        }
        rules
    }

    /// Der Index eines Ziels; mehrere Verweise teilen es sich.
    fn target(
        &mut self,
        element: &'static str,
        fields: &'static [&'static str],
        at: &Positions,
        list: &'static ListDef,
    ) -> usize {
        let known = self.targets.iter().position(|(e, f, _)| *e == element && *f == fields);
        known.unwrap_or_else(|| {
            let index = self.targets.len();
            self.targets.push((element, fields, BTreeSet::new()));
            for (rules, occurrence) in self.elements.iter_mut().zip(list.elements) {
                if occurrence.def.name == element {
                    rules.needs(at);
                    rules.target.push((at.clone(), index));
                }
            }
            index
        })
    }

    /// Prüft eine Zeile. `position` ist die Stelle ihres Elements in der [`ListDef`], `list`
    /// ihre Feldliste.
    pub(crate) fn row(
        &mut self,
        position: usize,
        def: &'static ElementDef,
        list: &str,
        origin: Origin,
        report: &mut Report,
    ) {
        let Some(rules) = self.elements.get_mut(position).filter(|rules| rules.needed > 0) else {
            return;
        };
        let mut row = RowText { def, fields: [""; MAX_FIELDS], origin };
        for (slot, field) in row.fields.iter_mut().zip(list.split(';')).take(rules.needed) {
            *slot = field;
        }
        let row = &row;

        for (rule, at) in &rules.within {
            let mut values = [""; MAX_PARTS];
            for (value, &(position, _)) in values.iter_mut().zip(at) {
                *value = row.at(position);
            }
            (rule.check)(values.get(..at.len()).unwrap_or_default(), row, report);
        }
        for unique in &mut rules.unique {
            let UniqueRule { rule, at, optional, distinct, seen, named } = unique;
            let (Some(mut key), Some(field)) = (key_of(row, at), blamed(rule.fields)) else {
                continue;
            };
            if let (Some(optional), Some(slot)) = (optional, key.get_mut(at.len())) {
                let Some(part) = part_of(row.at(optional.0)) else { continue };
                *slot = part;
            }
            let known = !seen.insert(key);
            let same = distinct
                .is_none_or(|(position, _)| !named.insert((key, String::from(row.at(position)))));
            if known {
                let finding = row.finding(rule.code, field).value(shown(row, at));
                report.push(if same { finding } else { finding.severity(Severity::Warning) });
            }
        }
        for (at, target) in &rules.target {
            if let (Some(key), Some((_, _, keys))) =
                (key_of(row, at), self.targets.get_mut(*target))
            {
                keys.insert(key);
            }
        }
        for (reference, at, without, target) in &rules.references {
            if without.is_some_and(|(position, _)| !row.at(position).is_empty()) {
                continue;
            }
            let (Some(key), Some(field)) = (key_of(row, at), blamed(reference.fields)) else {
                continue;
            };
            if self.targets.get(*target).is_some_and(|(_, _, keys)| keys.contains(&key)) {
                continue;
            }
            let finding = row.finding(DiagnosticCode::DanglingReference, field);
            self.open.push(Open {
                reference,
                target: *target,
                key,
                origin,
                finding: finding.value(shown(row, at)),
            });
        }
        if let Some(slot) = rules.exclusive.and_then(|index| self.exclusive.get_mut(index)) {
            let field = row.def.fields.first().map_or("", |field| field.name);
            slot.get_or_insert_with(|| {
                row.finding(DiagnosticCode::MutuallyExclusiveElements, field)
            });
        }
    }

    /// Meldet, was sich erst am Ende der Datei entscheidet.
    pub(crate) fn finish(self, report: &mut Report) {
        for open in self.open {
            let exists =
                self.targets.get(open.target).is_some_and(|(_, _, keys)| keys.contains(&open.key));
            match open.origin {
                _ if !exists => report.push(open.finding),
                Origin::Line(line) if !open.reference.any_order => {
                    report.note_early(line, open.reference.element, open.reference.target);
                }
                _ => {}
            }
        }
        if let [Some(finding), Some(_)] = self.exclusive {
            report.push(finding.expected(EXCLUSIVE.join(" | ")));
        }
    }
}

/// Die Stellen der Felder; `None`, wenn das Element in dieser Version eins nicht hat.
fn positions(def: &'static ElementDef, fields: &[&str], version: Version) -> Option<Positions> {
    let position = |name: &&str| {
        let fields = def.fields.iter().filter(|field| field.exists_in(version));
        fields.enumerate().find(|(_, field)| field.name == *name)
    };
    fields.iter().map(position).collect()
}

/// Der Schlüssel einer Zeile; `None`, sobald ein Teil fehlt, unlesbar ist oder „keine Angabe“
/// heißt. Das meldet schon die Prüfung des Felds.
fn key_of(row: &RowText<'_>, at: &Positions) -> Option<Key> {
    let mut key = Key::default();
    for (slot, &(position, def)) in key.iter_mut().zip(at) {
        let value = row.at(position);
        if value.is_empty() || def.is_none(value) {
            return None;
        }
        *slot = part_of(value).filter(|part| *part < CODE || !def.codes.is_empty())?;
    }
    Some(key)
}

/// Ab hier sind Teile eines Schlüssels Codes und keine Zahlen.
const CODE: u64 = 1 << 63;

/// Ein Feld als Zahl: `04` und `4` sind gleich, ein Code steht mit seinen Bytes für sich.
/// `None`, wenn der Wert länger ist als jeder Code und jede Zahl der Norm.
fn part_of(value: &str) -> Option<u64> {
    if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
        return value.parse().ok().filter(|number| *number < CODE);
    }
    let bytes = value.bytes().fold(0, |sum: u64, byte| (sum << 8) | u64::from(byte));
    (value.len() < 8).then_some(CODE | bytes)
}

/// Ein Schlüssel, wie er in der Zeile steht.
fn shown(row: &RowText<'_>, at: &Positions) -> String {
    let parts: Vec<_> = at.iter().map(|&(position, _)| row.at(position)).collect();
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::list_def;

    #[test]
    fn die_groessen_reichen() {
        for listenart in Listenart::ALL {
            for occurrence in list_def(listenart).elements {
                let def = occurrence.def;
                assert!(def.fields.len() <= MAX_FIELDS, "{}", def.name);
            }
        }
        let parts = UNIQUE
            .iter()
            .map(|u| u.fields.len() + usize::from(u.optional.is_some()))
            .chain(REFERENCES.iter().map(|r| r.fields.len()))
            .chain(WITHIN.iter().map(|w| w.fields.len()));
        assert_eq!(parts.max(), Some(MAX_PARTS));
    }

    #[test]
    fn schluessel_vergleichen_den_wert() {
        assert_eq!(part_of("04"), part_of("4"));
        assert_ne!(part_of("V"), part_of("E"));
        assert_ne!(part_of(""), part_of("0"));
        assert_ne!(part_of("0"), None);
        assert_eq!(part_of("99999999999999999999"), None);
        assert_eq!(part_of("langerCode"), None);
    }
}
