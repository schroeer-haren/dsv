use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
};

use crate::diagnostic::{Code, Finding, Place, Report, Severity};
use crate::model::ergebnisliste::{Ergebnisart, Platzierung, Vereinsbezug, Wettkampf};
use crate::model::{Ergebnisliste, WettkampfKey};
use crate::schema::codes::{
    Ausuebung, Bestenliste, Geschlecht, Nichtwertung, Technik, Wettkampfart,
};
use crate::value::Wertungsklasse;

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
                Finding::new(Code::AmbiguousReference)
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
                Finding::new(Code::DanglingReference)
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
            finding(Code::AmbiguousReference, "wettkampfnr").value(describe(&wettkampf.key())),
        );
    }
    if !known.abschnitte.contains(&wettkampf.abschnitt) {
        report.push(
            finding(Code::DanglingReference, "abschnittsnr").value(wettkampf.abschnitt.to_string()),
        );
    }

    // Kicks sind Beinschläge des Schmetterlings.
    let kicks =
        matches!(wettkampf.ausuebung, Ausuebung::KicksBauchlage | Ausuebung::KicksRueckenlage);
    if kicks && wettkampf.technik != Technik::Schmetterling {
        report.push(
            finding(Code::InvalidValue, "ausuebung")
                .value(wettkampf.ausuebung.code())
                .expected("technik S"),
        );
    }
    // In echten Dateien häufig anders, etwa bei Masters; deshalb nie ein Fehler.
    if wettkampf.geschlecht == Geschlecht::Gemischt
        && wettkampf.bestenliste != Bestenliste::Standard
    {
        report.push(
            finding(Code::InvalidValue, "zuordnungBestenliste")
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
                None => known.wettkaempfe.keys().any(|key| key.nummer == qualifikation.nummer),
            };
            if !exists {
                report.push(
                    finding(Code::DanglingReference, "qualifikationswettkampfnr")
                        .value(qualifikation.nummer.to_string()),
                );
            }
        }
        None if matches!(wettkampf.art, Wettkampfart::Zwischenlauf | Wettkampfart::Finale) => {
            report.push(finding(Code::ConditionalFieldRequired, "qualifikationswettkampfnr"));
        }
        None => {}
    }
}

/// Klassen, die in der Datei etwas anderes hießen als im Modell.
fn klassen(liste: &Ergebnisliste, report: &mut Report) {
    let mut check = |klasse: &Wertungsklasse, place, element| {
        if !klasse.is_faithful() {
            report.push(
                Finding::new(Code::InvalidValue)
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
                    Finding::new(Code::AmbiguousReference)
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
                Finding::new(Code::AmbiguousReference)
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
    fn finding(self, code: Code, field: &'static str) -> Finding {
        self.row(code, field, 0)
    }

    fn row(self, code: Code, field: &'static str, platzierung: usize) -> Finding {
        Finding::new(code)
            .place(self.start.at("platzierungen", platzierung))
            .element(self.element)
            .field(field)
    }
}

/// Was für Einzel- und Staffelstarts gleich ist.
fn check_result(
    key: &WettkampfKey,
    platzierungen: &[Platzierung],
    nichtwertung: Option<&Nichtwertung>,
    place: ResultPlace,
    known: &Known<'_>,
    report: &mut Report,
) {
    if !known.wettkaempfe.contains_key(key) {
        report.push(place.finding(Code::DanglingReference, "wettkampfnr").value(describe(key)));
    }
    if platzierungen.is_empty() && !report.is_reading() {
        report.push(
            Finding::new(Code::StartWithoutWertung).place(place.start).element(place.element),
        );
    }
    let mut seen = BTreeSet::new();
    for (index, platzierung) in platzierungen.iter().enumerate() {
        // Eine Wertung gehört zu genau einem Wettkampf.
        if known.wertungen.get(&platzierung.wertung) != Some(key) {
            report.push(
                place
                    .row(Code::DanglingReference, "wertungsId", index)
                    .value(platzierung.wertung.to_string()),
            );
        }
        if !seen.insert(platzierung.wertung) {
            report.push(
                place
                    .row(Code::DuplicateEntry, "wertungsId", index)
                    .value(platzierung.wertung.to_string()),
            );
        }
        if let (Some(platz), Some(_)) = (platzierung.platz, nichtwertung) {
            report.push(
                place
                    .row(Code::InvalidValue, "platz", index)
                    .value(platz.to_string())
                    .expected("0"),
            );
        }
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
    if known.verein(verein) {
        return;
    }
    // In der Vereinsergebnisliste hat eine Person kein Feld für ihren Verein; ein fremder
    // ginge beim Schreiben verloren.
    if liste.listenart == Ergebnisart::Vereinsergebnisliste {
        if !report.is_reading() {
            report.push(
                Finding::new(Code::NotInListenart).place(place.field("verein")).element(element),
            );
        }
        return;
    }
    // Hat der Start keine Zeile, meldet das schon eine andere Regel.
    report.push(
        Finding::new(Code::UnknownVerein)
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
                Finding::new(Code::AmbiguousReference)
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
                        .finding(Code::DuplicateEntry, "wettkampfnr")
                        .value(describe(&start.wettkampf)),
                );
            }
            check_result(
                &start.wettkampf,
                &start.platzierungen,
                start.nichtwertung.as_ref(),
                place,
                known,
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
                Finding::new(Code::AmbiguousReference)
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
                    place.finding(Code::AmbiguousReference, field).value(staffel.id.to_string()),
                );
            }
            check_result(
                &start.wettkampf,
                &start.platzierungen,
                start.nichtwertung.as_ref(),
                place,
                known,
                report,
            );

            // Die Norm verlangt alle Mitglieder oder keins.
            let expected = known.wettkaempfe.get(&start.wettkampf).and_then(|w| w.strecke.starter);
            let named = start.besetzung.len();
            if let Some(expected) = expected.filter(|&e| named > 0 && named < usize::from(e)) {
                report.push(
                    place
                        .finding(Code::IncompleteRelay, "veranstaltungsId")
                        .value(named.to_string())
                        .expected(expected.to_string()),
                );
            }
        }
    }
}
