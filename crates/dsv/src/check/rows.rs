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
use crate::document::lexer::Fields;
use crate::schema::codes::Klassentyp;
use crate::schema::{ElementDef, FieldDef, FieldType, ListDef, Listenart, Version};
use crate::value::Wertungsklasse;

/// Eine Zeile als Text.
pub(crate) struct RowText<'t> {
    pub(crate) def: &'static ElementDef,
    pub(crate) fields: Fields<'t>,
    /// Beim Lesen: die Zeile der Datei.
    pub(crate) line: Option<u32>,
    /// Beim Schreiben: die Stelle im Modell.
    pub(crate) place: Option<Place>,
}

impl<'t> RowText<'t> {
    /// Das Feld an dieser Stelle; fehlt es in der Zeile, ist es leer.
    fn at(&self, position: usize) -> &'t str {
        self.fields.clone().nth(position).unwrap_or_default()
    }

    fn finding(&self, code: DiagnosticCode, field: &'static str) -> Finding {
        let finding = Finding::new(code).element(self.def.name).field(field);
        match (self.line, self.place) {
            (Some(line), _) => finding.line(line),
            (None, Some(place)) => finding.place(place),
            (None, None) => finding,
        }
    }
}

/// Was in einer Liste nur einmal vorkommen darf.
struct Unique {
    element: &'static str,
    fields: &'static [&'static str],
    /// Ein Feld, das mitzählt, aber leer sein darf.
    optional: Option<&'static str>,
    /// `AmbiguousReference`, wenn andere Zeilen auf den Eintrag zeigen, sonst
    /// `DuplicateEntry`.
    code: DiagnosticCode,
}

const fn key(element: &'static str, fields: &'static [&'static str]) -> Unique {
    Unique { element, fields, optional: None, code: DiagnosticCode::AmbiguousReference }
}

const fn entry(element: &'static str, fields: &'static [&'static str]) -> Unique {
    Unique { element, fields, optional: None, code: DiagnosticCode::DuplicateEntry }
}

const UNIQUE: &[Unique] = &[
    key("ABSCHNITT", &["abschnittsnr"]),
    // Dieselbe Nummer mit anderer Art ist üblich, etwa Vorlauf und Finale.
    key("WETTKAMPF", &["wettkampfnr", "wettkampfart"]),
    key("WERTUNG", &["wertungsId"]),
    key("VEREIN", &["vereinskennzahl"]),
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
    // Wie bei den Formen: Nur die Meldeliste lehnte das schon immer ab.
    let strict = !report.is_reading() && report.listenart == Listenart::Vereinsmeldeliste;
    let severity = if strict { Severity::Error } else { Severity::Warning };
    report.push(row.finding(DiagnosticCode::ConditionalFieldRequired, field).severity(severity));
}

/// Grenzen, die nicht zum Typ der Klasse passen, etwa `JG;A`.
fn klasse(values: &[&str], row: &RowText<'_>, report: &mut Report) {
    let &[typ, von, bis] = values else { return };
    let typ = <Klassentyp as FieldType>::decode(typ, report.version);
    let klasse = Wertungsklasse::from_fields(typ, von, bis);
    if let Some(mismatch) = klasse.mismatch() {
        report.push(
            row.finding(DiagnosticCode::InvalidValue, mismatch.field)
                .value(mismatch.value)
                .expected(mismatch.expected),
        );
    }
}

/// Stellen von Feldern in einem Element.
type Positions = Vec<usize>;

/// Ein Schlüssel aus mehreren Feldern.
struct Key {
    /// Vergleichsform: `04` und `4` meinen dieselbe Nummer.
    normal: String,
    /// Wie er in der Zeile steht.
    shown: String,
}

/// Was für ein Element der Liste zu prüfen ist, mit aufgelösten Stellen der Felder.
#[derive(Default)]
struct ElementRules {
    within: Vec<(&'static Within, Positions)>,
    /// Regel, Stellen, Stelle des freiwilligen Felds, Index in `seen`.
    unique: Vec<(&'static Unique, Positions, Option<usize>, usize)>,
    /// Als Ziel: Stellen und Index in `targets`.
    target: Vec<(Positions, usize)>,
    /// Verweis, Stellen, Stelle des Felds aus `without`, Index in `targets`.
    references: Vec<(&'static Reference, Positions, Option<usize>, usize)>,
    exclusive: Option<usize>,
}

impl ElementRules {
    fn is_empty(&self) -> bool {
        self.within.is_empty()
            && self.unique.is_empty()
            && self.target.is_empty()
            && self.references.is_empty()
            && self.exclusive.is_none()
    }
}

/// Ein Verweis, dessen Ziel bis zu dieser Zeile noch nicht vorkam.
struct Open {
    reference: &'static Reference,
    target: usize,
    key: String,
    line: Option<u32>,
    finding: Finding,
}

/// Prüft die Zeilen einer Datei der Reihe nach.
pub(crate) struct RowRules {
    version: Version,
    /// Je Element der Liste, in der Reihenfolge der [`ListDef`].
    elements: Vec<ElementRules>,
    /// Je Eintrag in [`UNIQUE`], der die Liste betrifft: schon vorgekommene Schlüssel.
    seen: Vec<BTreeSet<String>>,
    /// Ziele von Verweisen: Element, Felder und vorgekommene Schlüssel.
    targets: Vec<(&'static str, &'static [&'static str], BTreeSet<String>)>,
    open: Vec<Open>,
    /// Zeile und Stelle der Elemente aus [`EXCLUSIVE`].
    exclusive: [Option<Finding>; 2],
}

impl RowRules {
    pub(crate) fn new(list: &'static ListDef, version: Version) -> Self {
        let mut rules = Self {
            version,
            elements: list.elements.iter().map(|_| ElementRules::default()).collect(),
            seen: Vec::new(),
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
            let optional =
                unique.optional.and_then(|field| find(unique.element, &[field])?.first().copied());
            let index = rules.seen.len();
            rules.seen.push(BTreeSet::new());
            for (element, def) in rules.elements.iter_mut().zip(defs()) {
                if def.name == unique.element {
                    element.unique.push((unique, at.clone(), optional, index));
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
                    rules.target.push((at.clone(), index));
                }
            }
            index
        })
    }

    /// Prüft eine Zeile. `position` ist die Stelle ihres Elements in der [`ListDef`].
    pub(crate) fn row(&mut self, position: usize, row: &RowText<'_>, report: &mut Report) {
        let Some(rules) = self.elements.get(position).filter(|rules| !rules.is_empty()) else {
            return;
        };
        for (rule, at) in &rules.within {
            let values: Vec<_> = at.iter().map(|&position| row.at(position)).collect();
            (rule.check)(&values, row, report);
        }
        for (rule, at, optional, seen) in &rules.unique {
            let (Some(key), Some(field)) = (key_of(row, at, self.version), rule.fields.first())
            else {
                continue;
            };
            let mut normal = key.normal;
            if let Some(optional) = optional {
                normal.push(';');
                normal.push_str(row.at(*optional));
            }
            if self.seen.get_mut(*seen).is_some_and(|seen| !seen.insert(normal)) {
                report.push(row.finding(rule.code, field).value(key.shown));
            }
        }
        for (at, target) in &rules.target {
            if let (Some(key), Some((_, _, keys))) =
                (key_of(row, at, self.version), self.targets.get_mut(*target))
            {
                keys.insert(key.normal);
            }
        }
        for (reference, at, without, target) in &rules.references {
            if without.is_some_and(|position| !row.at(position).is_empty()) {
                continue;
            }
            let (Some(key), Some(field)) =
                (key_of(row, at, self.version), reference.fields.first())
            else {
                continue;
            };
            if self.targets.get(*target).is_some_and(|(_, _, keys)| keys.contains(&key.normal)) {
                continue;
            }
            self.open.push(Open {
                reference,
                target: *target,
                key: key.normal,
                line: row.line,
                finding: row.finding(DiagnosticCode::DanglingReference, field).value(key.shown),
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
            match open.line {
                _ if !exists => report.push(open.finding),
                Some(line) if !open.reference.any_order => {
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
fn positions(def: &ElementDef, fields: &[&str], version: Version) -> Option<Positions> {
    let position = |name: &&str| {
        def.fields.iter().filter(|field| field.exists_in(version)).position(|f| f.name == *name)
    };
    fields.iter().map(position).collect()
}

/// Der Schlüssel einer Zeile; `None`, sobald ein Teil fehlt, unlesbar ist oder „keine Angabe“
/// heißt. Das meldet schon die Prüfung des Felds.
fn key_of(row: &RowText<'_>, at: &Positions, version: Version) -> Option<Key> {
    let mut key = Key { normal: String::new(), shown: String::new() };
    for &position in at {
        let value = row.at(position);
        let mut defs = row.def.fields.iter().filter(|field| field.exists_in(version));
        let def: &FieldDef = defs.nth(position)?;
        if value.is_empty() || def.is_none(value) {
            return None;
        }
        let digits = value.bytes().all(|b| b.is_ascii_digit());
        if !digits && def.codes.is_empty() {
            return None;
        }
        let normal = if digits { value.trim_start_matches('0') } else { value };
        key.normal.push_str(normal);
        key.normal.push(';');
        if !key.shown.is_empty() {
            key.shown.push(' ');
        }
        key.shown.push_str(value);
    }
    Some(key)
}
