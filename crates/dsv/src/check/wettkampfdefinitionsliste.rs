use alloc::{format, string::ToString};

use super::wettkampf::{Event, Swapped, contradiction, klasse, nennt_staffel};
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::model::Wettkampfdefinitionsliste;

/// Prüft, was erst das Modell zusammenführt. Alles, was sich an den Zeilen entscheiden lässt,
/// prüft [`super::rows`].
pub(crate) fn check(liste: &Wettkampfdefinitionsliste, report: &mut Report) {
    nachweis(liste, report);
    meldeschluss(liste, report);
    let mut swapped = Swapped::default();
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        let place = Place::ROOT.at("wettkaempfe", index);
        let starter = wettkampf.strecke.starter;
        let event = Event { geschlecht: &wettkampf.geschlecht, starter, place };
        let hints = wettkampf.pflichtzeiten.iter().any(|zeit| nennt_staffel(&zeit.klasse));
        event.check(&wettkampf.wertungen, hints, &mut swapped, report);
        for (index, pflichtzeit) in wettkampf.pflichtzeiten.iter().enumerate() {
            let place = place.at("pflichtzeiten", index);
            if let Some(geschlecht) = &pflichtzeit.geschlecht {
                event.check_geschlecht(geschlecht, place, "PFLICHTZEIT", report);
            }
            klasse(&pflichtzeit.klasse, event.staffel(), place, "PFLICHTZEIT", report);
            swapped.add(&pflichtzeit.klasse, place, "PFLICHTZEIT");
            if pflichtzeit.zeit.hundredths() == 0 {
                report.push(
                    Finding::new(DiagnosticCode::ImplausibleValue)
                        .severity(Severity::Warning)
                        .place(place)
                        .element("PFLICHTZEIT")
                        .field("pflichtzeit")
                        .value(pflichtzeit.zeit.to_string()),
                );
            }
        }
    }
    swapped.report(report);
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

/// Nach dem letzten Abschnitt meldet niemand mehr.
fn meldeschluss(liste: &Wettkampfdefinitionsliste, report: &mut Report) {
    let schluss = liste.meldeschluss.as_ref().and_then(|schluss| schluss.datum);
    let ende = liste.abschnitte.iter().filter_map(|abschnitt| abschnitt.datum).max();
    if let Some((schluss, ende)) = schluss.zip(ende).filter(|(schluss, ende)| schluss > ende) {
        report.push(
            Finding::new(DiagnosticCode::ContradictoryValue)
                .place(Place::ROOT.field("meldeschluss"))
                .element("MELDESCHLUSS")
                .field("datum")
                .value(schluss.to_string())
                .expected(format!("<= {ende}")),
        );
    }
}
