use alloc::{
    borrow::ToOwned,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
};

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::model::ergebnisliste::{
    Disqualifiziert, Ergebnisart, Platzierung, Staffelstart, Vereinsbezug, Wettkampf,
};
use crate::model::{Ergebnisliste, WettkampfKey};
use crate::schema::codes::{
    Ausuebung, Bestenliste, Geschlecht, Nichtwertung, Technik, Wettkampfart,
};
use crate::value::{Wertungsklasse, Zeit};

/// Prüft eine Ergebnisliste auf Bezüge und Bedingungen.
pub(crate) fn check(liste: &Ergebnisliste, report: &mut Report) {
    let known = Known::new(liste);
    abschnitte(liste, &known, report);
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        check_wettkampf(wettkampf, Place::ROOT.at("wettkaempfe", index), &known, report);
    }
    klassen(liste, report);
    kennungen(liste, report);
    personen(liste, &known, report);
    staffeln(liste, &known, report);
}

/// Worauf eine Liste verweisen kann.
struct Known<'a> {
    abschnitte: BTreeSet<u8>,
    wettkaempfe: BTreeMap<WettkampfKey, &'a Wettkampf>,
    /// Der Wettkampf je Wertung.
    wertungen: BTreeMap<u32, WettkampfKey>,
    /// Vereine mit Kennzahl; die übrigen erkennt man nur am Namen.
    kennzahlen: BTreeSet<u16>,
    vereinsnamen: BTreeSet<&'a str>,
}

impl<'a> Known<'a> {
    fn new(liste: &'a Ergebnisliste) -> Self {
        let mut wettkaempfe = BTreeMap::new();
        let mut wertungen = BTreeMap::new();
        for wettkampf in &liste.wettkaempfe {
            wettkaempfe.entry(wettkampf.key()).or_insert(wettkampf);
            for wertung in &wettkampf.wertungen {
                wertungen.entry(wertung.id).or_insert_with(|| wettkampf.key());
            }
        }
        Self {
            abschnitte: liste.abschnitte.iter().map(|a| a.nummer).collect(),
            wettkaempfe,
            wertungen,
            kennzahlen: liste.vereine.iter().filter_map(|v| v.kennzahl).collect(),
            vereinsnamen: liste.vereine.iter().map(|v| v.name.as_str()).collect(),
        }
    }

    fn verein(&self, verein: &Vereinsbezug) -> bool {
        verein.kennzahl.map_or_else(
            || self.vereinsnamen.contains(verein.name.as_str()),
            |kennzahl| self.kennzahlen.contains(&kennzahl),
        )
    }
}

fn describe(key: &WettkampfKey) -> String {
    format!("{} {}", key.nummer, key.art.code())
}

fn abschnitte(liste: &Ergebnisliste, known: &Known<'_>, report: &mut Report) {
    let mut seen = BTreeSet::new();
    for (index, abschnitt) in liste.abschnitte.iter().enumerate() {
        if !seen.insert(abschnitt.nummer) {
            report.push(
                Finding::new(DiagnosticCode::AmbiguousReference)
                    .place(Place::ROOT.at("abschnitte", index))
                    .element("ABSCHNITT")
                    .field("abschnittsnr")
                    .value(abschnitt.nummer.to_string()),
            );
        }
    }
    for (index, kampfrichter) in liste.kampfgericht.iter().enumerate() {
        if !known.abschnitte.contains(&kampfrichter.abschnitt) {
            report.push(
                Finding::new(DiagnosticCode::DanglingReference)
                    .place(Place::ROOT.at("kampfgericht", index))
                    .element("KAMPFGERICHT")
                    .field("abschnittsnr")
                    .value(kampfrichter.abschnitt.to_string()),
            );
        }
    }
}

fn check_wettkampf(wettkampf: &Wettkampf, place: Place, known: &Known<'_>, report: &mut Report) {
    let finding = |code, field| Finding::new(code).place(place).element("WETTKAMPF").field(field);
    let first = known.wettkaempfe.get(&wettkampf.key());

    if first.is_some_and(|first| !core::ptr::eq(*first, wettkampf)) {
        report.push(
            finding(DiagnosticCode::AmbiguousReference, "wettkampfnr")
                .value(describe(&wettkampf.key())),
        );
    }
    if !known.abschnitte.contains(&wettkampf.abschnitt) {
        report.push(
            finding(DiagnosticCode::DanglingReference, "abschnittsnr")
                .value(wettkampf.abschnitt.to_string()),
        );
    }

    // Kicks sind Beinschläge des Schmetterlings.
    let kicks =
        matches!(wettkampf.ausuebung, Ausuebung::KicksBauchlage | Ausuebung::KicksRueckenlage);
    if kicks && wettkampf.technik != Technik::Schmetterling {
        report.push(
            finding(DiagnosticCode::InvalidValue, "ausuebung")
                .value(wettkampf.ausuebung.code())
                .expected("technik S"),
        );
    }
    // In echten Dateien häufig anders, etwa bei Masters; deshalb nie ein Fehler.
    if wettkampf.geschlecht == Geschlecht::Gemischt
        && wettkampf.bestenliste != Bestenliste::Standard
    {
        report.push(
            finding(DiagnosticCode::InvalidValue, "zuordnungBestenliste")
                .severity(Severity::Warning)
                .value(wettkampf.bestenliste.code())
                .expected("SW"),
        );
    }

    match &wettkampf.qualifikation {
        Some(qualifikation) => {
            let exists = match &qualifikation.art {
                Some(art) => known
                    .wettkaempfe
                    .contains_key(&WettkampfKey::new(qualifikation.nummer, art.clone())),
                // Der Vorlauf ist die kleinste Art; der nächste Schlüssel hat dieselbe Nummer oder
                // keiner hat sie.
                None => known
                    .wettkaempfe
                    .range(WettkampfKey::new(qualifikation.nummer, Wettkampfart::Vorlauf)..)
                    .next()
                    .is_some_and(|(key, _)| key.nummer == qualifikation.nummer),
            };
            if !exists {
                report.push(
                    finding(DiagnosticCode::DanglingReference, "qualifikationswettkampfnr")
                        .value(qualifikation.nummer.to_string()),
                );
            }
        }
        None if matches!(wettkampf.art, Wettkampfart::Zwischenlauf | Wettkampfart::Finale) => {
            report.push(finding(
                DiagnosticCode::ConditionalFieldRequired,
                "qualifikationswettkampfnr",
            ));
        }
        None => {}
    }
}

/// Klassen, die in der Datei etwas anderes hießen als im Modell.
fn klassen(liste: &Ergebnisliste, report: &mut Report) {
    let mut check = |klasse: &Wertungsklasse, place, element| {
        if !klasse.is_faithful() {
            report.push(
                Finding::new(DiagnosticCode::InvalidValue)
                    .place(place)
                    .element(element)
                    .field("mindestJgAk")
                    .value(klasse.to_string()),
            );
        }
    };
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        let place = Place::ROOT.at("wettkaempfe", index);
        for (index, wertung) in wettkampf.wertungen.iter().enumerate() {
            check(&wertung.klasse, place.at("wertungen", index), "WERTUNG");
        }
    }
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        if let Some(klasse) = &staffel.klasse {
            check(klasse, Place::ROOT.at("staffeln", index), "STAFFEL");
        }
    }
}

/// Kennungen von Wertungen, Vereinen und Personen dürfen nur einmal vorkommen.
fn kennungen(liste: &Ergebnisliste, report: &mut Report) {
    let mut ids = BTreeSet::new();
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        for (position, wertung) in wettkampf.wertungen.iter().enumerate() {
            if !ids.insert(wertung.id) {
                report.push(
                    Finding::new(DiagnosticCode::AmbiguousReference)
                        .place(Place::ROOT.at("wettkaempfe", index).at("wertungen", position))
                        .element("WERTUNG")
                        .field("wertungsId")
                        .value(wertung.id.to_string()),
                );
            }
        }
    }
    let mut kennzahlen = BTreeSet::new();
    for (index, verein) in liste.vereine.iter().enumerate() {
        // Die 0 steht für alle Vereine außerhalb des DSV.
        let Some(kennzahl) = verein.kennzahl.filter(|&k| k != 0) else { continue };
        if !kennzahlen.insert(kennzahl) {
            report.push(
                Finding::new(DiagnosticCode::AmbiguousReference)
                    .place(Place::ROOT.at("vereine", index))
                    .element("VEREIN")
                    .field("vereinskennzahl")
                    .value(kennzahl.to_string()),
            );
        }
    }
}

/// Wo ein Verstoß an einem Ergebnis gemeldet wird. Zeile und Felder gehören in der Datei
/// zur ersten Platzierung des Starts.
#[derive(Clone, Copy)]
struct ResultPlace {
    start: Place,
    element: &'static str,
}

impl ResultPlace {
    fn finding(self, code: DiagnosticCode, field: &'static str) -> Finding {
        self.row(code, field, 0)
    }

    fn row(self, code: DiagnosticCode, field: &'static str, platzierung: usize) -> Finding {
        Finding::new(code)
            .place(self.start.at("platzierungen", platzierung))
            .element(self.element)
            .field(field)
    }
}

/// Was Einzel- und Staffelstart gemeinsam haben.
struct Ergebnis<'a> {
    key: &'a WettkampfKey,
    platzierungen: &'a [Platzierung],
    endzeit: Option<Zeit>,
    nichtwertung: Option<&'a Nichtwertung>,
}

/// Regeln, die für Einzel- und Staffelstarts gleich sind.
fn check_result(
    ergebnis: &Ergebnis<'_>,
    place: ResultPlace,
    known: &Known<'_>,
    report: &mut Report,
) {
    let Ergebnis { key, platzierungen, endzeit, nichtwertung } = *ergebnis;
    if !known.wettkaempfe.contains_key(key) {
        report.push(
            place.finding(DiagnosticCode::DanglingReference, "wettkampfnr").value(describe(key)),
        );
    }
    if platzierungen.is_empty() && !report.is_reading() {
        report.push(
            Finding::new(DiagnosticCode::StartWithoutWertung)
                .place(place.start)
                .element(place.element),
        );
    }
    // Eine 0 schreibt die Norm für „keine Angabe“; im Modell sagt sie dasselbe wie `None`.
    let has_time = endzeit.is_some_and(|zeit| zeit.hundredths() > 0);
    let mut time_missing = false;
    check_duplicates(
        platzierungen.iter().map(|platzierung| platzierung.wertung),
        |index, wertung| {
            place
                .row(DiagnosticCode::DuplicateEntry, "wertungsId", index)
                .value(wertung.to_string())
        },
        report,
    );
    for (index, platzierung) in platzierungen.iter().enumerate() {
        // Eine Wertung gehört zu genau einem Wettkampf.
        if known.wertungen.get(&platzierung.wertung) != Some(key) {
            report.push(
                place
                    .row(DiagnosticCode::DanglingReference, "wertungsId", index)
                    .value(platzierung.wertung.to_string()),
            );
        }
        match (platzierung.platz.filter(|&platz| platz > 0), nichtwertung) {
            (Some(platz), Some(_)) => report.push(
                place
                    .row(DiagnosticCode::InvalidValue, "platz", index)
                    .value(platz.to_string())
                    .expected("0"),
            ),
            (Some(_), None) => time_missing |= !has_time,
            // Kommt in echten Dateien vor.
            (None, None) => {
                report.push(place.row(DiagnosticCode::ConditionalFieldRequired, "platz", index));
            }
            (None, Some(_)) => {}
        }
    }
    // Geschrieben ergäbe das `00:00:00,00` neben einem Platz: eine gültige Zeile, die nicht
    // stimmt.
    if time_missing {
        let severity = if report.is_reading() { Severity::Warning } else { Severity::Error };
        report.push(
            place.finding(DiagnosticCode::ConditionalFieldRequired, "endzeit").severity(severity),
        );
    }
}

/// Meldet Einträge, die die Datei nicht auseinanderhalten kann. Der Leser verwürfe den
/// zweiten als Widerspruch.
fn check_duplicates<K: Ord + Copy>(
    keys: impl ExactSizeIterator<Item = K> + Clone,
    finding: impl Fn(usize, K) -> Finding,
    report: &mut Report,
) {
    // Fast alle Listen sind kurz; dort ist Vergleichen schneller, als eine Menge anzulegen.
    let short = keys.len() <= 32;
    let mut seen = BTreeSet::new();
    for (index, key) in keys.clone().enumerate() {
        let known =
            if short { keys.clone().take(index).any(|k| k == key) } else { !seen.insert(key) };
        if known {
            report.push(finding(index, key));
        }
    }
}

/// Die Stellen in einer Staffel: ab 1, höchstens so viele wie Teilnehmende.
fn check_position(position: u8, starter: Option<u16>, finding: Finding, report: &mut Report) {
    // Eine 0 bei der Zahl der Teilnehmenden sagt nichts.
    let last = starter.filter(|&starter| starter > 0).unwrap_or(u16::MAX);
    if position == 0 || u16::from(position) > last {
        let expected = if last == u16::MAX { "1..".to_owned() } else { format!("1..{last}") };
        report.push(finding.value(position.to_string()).expected(expected));
    }
}

/// Besetzung, Zeiten und Disqualifikation einer Staffel.
fn check_staffelstart(
    start: &Staffelstart,
    starter: Option<u16>,
    result: ResultPlace,
    report: &mut Report,
) {
    let row = |list, element, code, field| {
        move |index| {
            Finding::new(code).place(result.start.at(list, index)).element(element).field(field)
        }
    };
    let (invalid, duplicate) = (DiagnosticCode::InvalidValue, DiagnosticCode::DuplicateEntry);

    let besetzung = || start.besetzung.iter().map(|schwimmer| schwimmer.position);
    let wrong = row("besetzung", "STAFFELPERSON", invalid, "startnummer");
    let twice = row("besetzung", "STAFFELPERSON", duplicate, "startnummer");
    for (index, position) in besetzung().enumerate() {
        check_position(position, starter, wrong(index), report);
    }
    check_duplicates(besetzung(), |index, key| twice(index).value(key.to_string()), report);

    let zeiten = || start.zwischenzeiten.iter().map(|zeit| (zeit.position, zeit.meter));
    let wrong = row("zwischenzeiten", "STZWISCHENZEIT", invalid, "startnummer");
    let twice = row("zwischenzeiten", "STZWISCHENZEIT", duplicate, "distanz");
    for (index, (position, _)) in zeiten().enumerate() {
        check_position(position, starter, wrong(index), report);
    }
    check_duplicates(zeiten(), |index, (_, meter)| twice(index).value(meter.to_string()), report);

    let abloesen = || start.abloesen.iter().map(|abloese| abloese.position);
    let wrong = row("abloesen", "STABLOESE", invalid, "startnummer");
    let twice = row("abloesen", "STABLOESE", duplicate, "startnummer");
    for (index, position) in abloesen().enumerate() {
        check_position(position, starter, wrong(index), report);
    }
    check_duplicates(abloesen(), |index, key| twice(index).value(key.to_string()), report);

    // Eine 0 schriebe die Datei als „ganze Staffel“; dafür gibt es einen eigenen Wert.
    if let Some(Disqualifiziert::Position(position)) = start.disqualifiziert {
        let finding = result.finding(invalid, "startnummerDisqualifiziert");
        check_position(position, starter, finding, report);
    }
}

fn check_verein(
    verein: &Vereinsbezug,
    place: Place,
    element: &'static str,
    liste: &Ergebnisliste,
    known: &Known<'_>,
    report: &mut Report,
) {
    // In der Vereinsergebnisliste hat eine Person kein Feld für ihren Verein. Weicht er vom
    // Verein der Liste ab, auch nur im Namen, ginge die Angabe beim Schreiben verloren.
    if liste.listenart == Ergebnisart::Vereinsergebnisliste {
        let own = liste.vereine.first();
        let same = own.is_some_and(|v| v.name == verein.name && v.kennzahl == verein.kennzahl);
        if !same && !report.is_reading() {
            report.push(
                Finding::new(DiagnosticCode::NotInListenart)
                    .place(place.field("verein"))
                    .element(element),
            );
        }
        return;
    }
    if known.verein(verein) {
        return;
    }
    // Hat der Start keine Zeile, meldet das schon eine andere Regel.
    report.push(
        Finding::new(DiagnosticCode::UnknownVerein)
            .place(place.at("starts", 0).at("platzierungen", 0))
            .element(element)
            .field("verein")
            .value(verein.name.as_str()),
    );
}

fn personen(liste: &Ergebnisliste, known: &Known<'_>, report: &mut Report) {
    let protokoll = liste.listenart == Ergebnisart::Wettkampfergebnisliste;
    let element = if protokoll { "PNERGEBNIS" } else { "PERSONENERGEBNIS" };
    let mut ids = BTreeSet::new();
    for (index, person) in liste.personen.iter().enumerate() {
        let place = Place::ROOT.at("personen", index);
        if !ids.insert(person.id) {
            // Im Protokoll steht die Person in jeder ihrer Ergebniszeilen.
            let (row, element) = if protokoll {
                (place.at("starts", 0).at("platzierungen", 0), element)
            } else {
                (place, "PERSON")
            };
            report.push(
                Finding::new(DiagnosticCode::AmbiguousReference)
                    .place(row)
                    .element(element)
                    .field("veranstaltungsId")
                    .value(person.id.to_string()),
            );
        }
        check_verein(&person.verein, place, element, liste, known, report);

        let mut seen = BTreeSet::new();
        for (index, start) in person.starts.iter().enumerate() {
            let place = ResultPlace { start: place.at("starts", index), element };
            if !seen.insert(&start.wettkampf) {
                report.push(
                    place
                        .finding(DiagnosticCode::DuplicateEntry, "wettkampfnr")
                        .value(describe(&start.wettkampf)),
                );
            }
            let ergebnis = Ergebnis {
                key: &start.wettkampf,
                platzierungen: &start.platzierungen,
                endzeit: start.endzeit,
                nichtwertung: start.nichtwertung.as_ref(),
            };
            check_result(&ergebnis, place, known, report);
            check_duplicates(
                start.zwischenzeiten.iter().map(|zeit| zeit.meter),
                |index, meter| {
                    Finding::new(DiagnosticCode::DuplicateEntry)
                        .place(place.start.at("zwischenzeiten", index))
                        .element("PNZWISCHENZEIT")
                        .field("distanz")
                        .value(meter.to_string())
                },
                report,
            );
        }
    }
}

fn staffeln(liste: &Ergebnisliste, known: &Known<'_>, report: &mut Report) {
    let protokoll = liste.listenart == Ergebnisart::Wettkampfergebnisliste;
    let element = if protokoll { "STERGEBNIS" } else { "STAFFELERGEBNIS" };
    // Zeiten und Besetzung nennen nur Kennung und Wettkampf. Beides zusammen muss deshalb
    // eindeutig sein; im Protokoll darf dieselbe Kennung in zwei Wettkämpfen stehen.
    let mut ids = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        let place = Place::ROOT.at("staffeln", index);
        if !protokoll && !ids.insert(staffel.id) {
            report.push(
                Finding::new(DiagnosticCode::AmbiguousReference)
                    .place(place)
                    .element("STAFFEL")
                    .field("veranstaltungsIdStaffel")
                    .value(staffel.id.to_string()),
            );
        }
        check_verein(&staffel.verein, place, element, liste, known, report);

        for (index, start) in staffel.starts.iter().enumerate() {
            let place = ResultPlace { start: place.at("starts", index), element };
            if !seen.insert((staffel.id, &start.wettkampf)) {
                let field = if protokoll { "veranstaltungsId" } else { "veranstaltungsIdStaffel" };
                report.push(
                    place
                        .finding(DiagnosticCode::AmbiguousReference, field)
                        .value(staffel.id.to_string()),
                );
            }
            let ergebnis = Ergebnis {
                key: &start.wettkampf,
                platzierungen: &start.platzierungen,
                endzeit: start.endzeit,
                nichtwertung: start.nichtwertung.as_ref(),
            };
            check_result(&ergebnis, place, known, report);

            let expected = known.wettkaempfe.get(&start.wettkampf).and_then(|w| w.strecke.starter);
            check_staffelstart(start, expected, place, report);

            // Die Norm verlangt alle Mitglieder oder keins.
            let named = start.besetzung.len();
            if let Some(expected) = expected.filter(|&e| named > 0 && named < usize::from(e)) {
                report.push(
                    place
                        .finding(DiagnosticCode::IncompleteRelay, "veranstaltungsId")
                        .value(named.to_string())
                        .expected(expected.to_string()),
                );
            }
        }
    }
}
