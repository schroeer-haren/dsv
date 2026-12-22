use alloc::{borrow::ToOwned, format, string::ToString};

use super::check_klasse;
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::model::Wettkampfdefinitionsliste;
use crate::model::wettkampfdefinitionsliste::Wettkampf;
use crate::schema::codes::Geschlecht;
use crate::value::{Altersklasse, Wertungsklasse};

/// Prüft, was erst das Modell zusammenführt. Alles, was sich an den Zeilen entscheiden lässt,
/// prüft [`super::rows`].
pub(crate) fn check(liste: &Wettkampfdefinitionsliste, report: &mut Report) {
    nachweis(liste, report);
    let mut swapped = Swapped::default();
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        let place = Place::ROOT.at("wettkaempfe", index);
        // Einen gemischten Wettkampf ohne Zahl hält ein Empfänger für einen Einzelwettkampf,
        // meist ist es aber eine Staffel. Wer ihn schreibt, legt sich mit 1 oder mehr fest.
        if wettkampf.geschlecht == Geschlecht::Gemischt && wettkampf.strecke.starter.is_none() {
            let severity = strict(report);
            report.push(
                Finding::new(DiagnosticCode::ConditionalFieldRequired)
                    .severity(severity)
                    .place(place)
                    .element("WETTKAMPF")
                    .field("anzahlStarter"),
            );
        }
        for (index, wertung) in wettkampf.wertungen.iter().enumerate() {
            let place = place.at("wertungen", index);
            klasse(&wertung.klasse, wettkampf, place, "WERTUNG", report);
            swapped.add(&wertung.klasse, place, "WERTUNG");
        }
        for (index, pflichtzeit) in wettkampf.pflichtzeiten.iter().enumerate() {
            let place = place.at("pflichtzeiten", index);
            klasse(&pflichtzeit.klasse, wettkampf, place, "PFLICHTZEIT", report);
            swapped.add(&pflichtzeit.klasse, place, "PFLICHTZEIT");
        }
    }
    swapped.report(report);
}

/// Zwei Angaben, die jede für sich stimmen, aber nicht zusammen. Gelesen wird das trotzdem.
fn contradiction(report: &Report) -> Finding {
    Finding::new(DiagnosticCode::InvalidValue).severity(strict(report))
}

/// Lesen mit Warnung, schreiben gar nicht.
const fn strict(report: &Report) -> Severity {
    if report.is_reading() { Severity::Warning } else { Severity::Error }
}

/// Ein Zeitraum, der vor seinem Beginn endet, lässt keine Zeit zu.
fn nachweis(liste: &Wettkampfdefinitionsliste, report: &mut Report) {
    if let Some(nachweis) = &liste.nachweis
        && let (Some(von), Some(bis)) = (nachweis.von, nachweis.bis)
        && bis < von
    {
        let finding = contradiction(report)
            .place(Place::ROOT.field("nachweis"))
            .element("NACHWEIS")
            .field("nachweisBis")
            .value(bis.to_string())
            .expected(format!(">= {von}"));
        report.push(finding);
    }
}

fn klasse(
    klasse: &Wertungsklasse,
    wettkampf: &Wettkampf,
    place: Place,
    element: &'static str,
    report: &mut Report,
) {
    check_klasse(klasse, place, element, report);
    let Wertungsklasse::Altersklasse { von, bis } = klasse else { return };
    // Ohne Zahl der Teilnehmenden ist offen, ob es eine Staffel ist.
    let staffel = wettkampf.strecke.starter.map(|starter| starter > 1);
    for (field, grenze) in [("mindestJgAk", von), ("maximalJgAk", bis)] {
        let expected = match (grenze, staffel) {
            // So alt ist niemand, auch keine Staffel zusammen: Das ist ein Jahrgang.
            (Some(Altersklasse::Masters(1000..) | Altersklasse::MastersStaffel(1000..)), _) => {
                "0, A..E, J, 20, 100+".to_owned()
            }
            (Some(Altersklasse::Masters(alter)), Some(true)) => format!("{alter}+"),
            (Some(Altersklasse::MastersStaffel(alter)), Some(false)) => alter.to_string(),
            _ => continue,
        };
        let value = grenze.as_ref().map(ToString::to_string).unwrap_or_default();
        let finding = contradiction(report)
            .place(place)
            .element(element)
            .field(field)
            .value(value)
            .expected(expected);
        report.push(finding);
        // Eine leere Obergrenze liest sich wie die untere; einmal gemeldet genügt.
        if von == bis {
            break;
        }
    }
}

/// Klassen, die den jüngeren Jahrgang zuerst nennen. Echte Dateien tun das hundertfach, und
/// gemeint ist immer dasselbe; deshalb ein Hinweis je Datei.
#[derive(Default)]
struct Swapped {
    first: Option<(Place, &'static str, u16, u16)>,
    count: u32,
}

impl Swapped {
    fn add(&mut self, klasse: &Wertungsklasse, place: Place, element: &'static str) {
        if let &Wertungsklasse::Jahrgang { von: Some(von), bis: Some(bis) } = klasse
            && von > bis
        {
            self.first.get_or_insert((place, element, von, bis));
            self.count += 1;
        }
    }

    fn report(self, report: &mut Report) {
        if let Some((place, element, von, bis)) = self.first {
            report.push(
                Finding::new(DiagnosticCode::ImplausibleValue)
                    .severity(Severity::Info)
                    .place(place)
                    .element(element)
                    .field("mindestJgAk")
                    .value(von.to_string())
                    .expected(format!("<= {bis} ({}×)", self.count)),
            );
        }
    }
}
