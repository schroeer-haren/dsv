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
    meldeschluss(liste, report);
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
        starter(wettkampf, place, report);
        for (index, wertung) in wettkampf.wertungen.iter().enumerate() {
            let place = place.at("wertungen", index);
            geschlecht(&wertung.geschlecht, &wettkampf.geschlecht, place, report);
            klasse(&wertung.klasse, wettkampf, place, "WERTUNG", report);
            swapped.add(&wertung.klasse, place, "WERTUNG");
        }
        for (index, pflichtzeit) in wettkampf.pflichtzeiten.iter().enumerate() {
            let place = place.at("pflichtzeiten", index);
            klasse(&pflichtzeit.klasse, wettkampf, place, "PFLICHTZEIT", report);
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

/// Ein leeres Feld heißt Einzelwettkampf. Deuten Wertungen auf eine Staffel, fehlt die Zahl wohl.
/// Gemischte Wettkämpfe sind schon strenger geprüft.
fn starter(wettkampf: &Wettkampf, place: Place, report: &mut Report) {
    if wettkampf.strecke.starter.is_some() || wettkampf.geschlecht == Geschlecht::Gemischt {
        return;
    }
    let staffel = |klasse: &Wertungsklasse| {
        let Wertungsklasse::Altersklasse { von, bis } = klasse else { return false };
        [von, bis].into_iter().any(|g| matches!(g, Some(Altersklasse::MastersStaffel(_))))
    };
    let wertungen = &wettkampf.wertungen;
    let hinted = wertungen
        .iter()
        .any(|w| staffel(&w.klasse) || w.name.to_ascii_lowercase().contains("staffel"));
    if hinted || wettkampf.pflichtzeiten.iter().any(|p| staffel(&p.klasse)) {
        report.push(
            Finding::new(DiagnosticCode::ConditionalFieldRequired)
                .severity(Severity::Info)
                .place(place)
                .element("WETTKAMPF")
                .field("anzahlStarter"),
        );
    }
}

/// Frauen in einem Wettkampf für Männer oder umgekehrt. Alles andere kann gemeint sein.
fn geschlecht(wertung: &Geschlecht, wettkampf: &Geschlecht, place: Place, report: &mut Report) {
    if matches!(
        (wertung, wettkampf),
        (Geschlecht::Weiblich, Geschlecht::Maennlich)
            | (Geschlecht::Maennlich, Geschlecht::Weiblich)
    ) {
        report.push(
            Finding::new(DiagnosticCode::ContradictoryValue)
                .place(place)
                .element("WERTUNG")
                .field("geschlecht")
                .value(wertung.code())
                .expected(wettkampf.code()),
        );
    }
}

/// Grenzen, die lesbar sind, aber kaum so gemeint: ein Jahrgang `12` und Klassen von `E` bis `A`.
fn grenzen(klasse: &Wertungsklasse, place: Place, element: &'static str, report: &mut Report) {
    let finding = |code| {
        Finding::new(code).severity(Severity::Warning).place(place).element(element)
    };
    match klasse {
        Wertungsklasse::Jahrgang { von, bis } => {
            let short = |grenze: &Option<u16>| grenze.filter(|jahr| (1..1000).contains(jahr));
            let lower = short(von).map(|jahr| ("mindestJgAk", jahr));
            if let Some((field, jahr)) = lower.or(short(bis).map(|jahr| ("maximalJgAk", jahr))) {
                let finding = finding(DiagnosticCode::ImplausibleValue).field(field);
                report.push(finding.value(jahr.to_string()).expected("1000..9998"));
            }
        }
        Wertungsklasse::Altersklasse { von: Some(von), bis: Some(bis) } => {
            // A ist die älteste.
            let rank = |klasse: &Altersklasse| match klasse {
                Altersklasse::A => Some(0),
                Altersklasse::B => Some(1),
                Altersklasse::C => Some(2),
                Altersklasse::D => Some(3),
                Altersklasse::E => Some(4),
                _ => None,
            };
            if rank(von).zip(rank(bis)).is_some_and(|(von, bis)| von > bis) {
                let finding = finding(DiagnosticCode::ContradictoryValue).field("mindestJgAk");
                report.push(finding.value(format!("{von};{bis}")).expected(format!("{bis};{von}")));
            }
        }
        _ => {}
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
    grenzen(klasse, place, element, report);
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
/// gemeint ist immer dasselbe; deshalb ein Hinweis je Liste.
#[derive(Default)]
struct Swapped {
    first: Option<(Place, &'static str)>,
    count: u32,
}

impl Swapped {
    fn add(&mut self, klasse: &Wertungsklasse, place: Place, element: &'static str) {
        if matches!(klasse, Wertungsklasse::Jahrgang { von: Some(von), bis: Some(bis) } if von > bis)
        {
            self.first.get_or_insert((place, element));
            self.count += 1;
        }
    }

    fn report(self, report: &mut Report) {
        if let Some((place, element)) = self.first {
            report.push(
                Finding::new(DiagnosticCode::SwappedBounds)
                    .place(place)
                    .element(element)
                    .field("mindestJgAk")
                    .value(self.count.to_string()),
            );
        }
    }
}
