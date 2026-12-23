//! Wettkämpfe und ihre Wertungsklassen. Drei Listen führen beides, und dieselbe Angabe ist in
//! jeder gleich gut oder schlecht.

use alloc::{borrow::ToOwned, format, string::ToString};

use super::check_klasse;
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::model::Wertung;
use crate::schema::codes::Geschlecht;
use crate::value::{Altersklasse, Wertungsklasse};

/// Was die Prüfung von einem Wettkampf wissen muss.
#[derive(Clone, Copy)]
pub(super) struct Event<'a> {
    pub(super) geschlecht: &'a Geschlecht,
    /// Wie viele zusammen starten; `None`, wenn die Datei es offenlässt.
    pub(super) starter: Option<u16>,
    pub(super) place: Place,
}

impl Event<'_> {
    /// Prüft den Wettkampf und seine Wertungen. `hints` sagt, ob sonst etwas auf eine Staffel
    /// deutet.
    pub(super) fn check(
        self,
        wertungen: &[Wertung],
        hints: bool,
        swapped: &mut Swapped,
        report: &mut Report,
    ) {
        self.check_starter(wertungen, hints, report);
        for (index, wertung) in wertungen.iter().enumerate() {
            let place = self.place.at("wertungen", index);
            self.check_geschlecht(&wertung.geschlecht, place, "WERTUNG", report);
            klasse(&wertung.klasse, self.staffel(), place, "WERTUNG", report);
            swapped.add(&wertung.klasse, place, "WERTUNG");
        }
    }

    /// Ob es eine Staffel ist; ohne Zahl der Teilnehmenden ist das offen.
    pub(super) fn staffel(self) -> Option<bool> {
        self.starter.map(|starter| starter > 1)
    }

    /// Einen Wettkampf ohne Zahl hält ein Empfänger für einen Einzelwettkampf. Bei gemischten ist
    /// das fast nie gemeint; wer sie schreibt, legt sich mit 1 oder mehr fest. Bei den übrigen gibt
    /// es einen Hinweis, wenn etwas auf eine Staffel deutet.
    pub(super) fn check_starter(self, wertungen: &[Wertung], hints: bool, report: &mut Report) {
        if self.starter.is_some() {
            return;
        }
        let severity = if *self.geschlecht == Geschlecht::Gemischt {
            strict(report)
        } else if hints
            || wertungen.iter().any(|wertung| {
                nennt_staffel(&wertung.klasse)
                    || wertung.name.to_ascii_lowercase().contains("staffel")
            })
        {
            Severity::Info
        } else {
            return;
        };
        report.push(
            Finding::new(DiagnosticCode::ConditionalFieldRequired)
                .severity(severity)
                .place(self.place)
                .element("WETTKAMPF")
                .field("anzahlStarter"),
        );
    }

    /// Frauen in einem Wettkampf für Männer oder umgekehrt. Alles andere kann gemeint sein.
    pub(super) fn check_geschlecht(
        self,
        geschlecht: &Geschlecht,
        place: Place,
        element: &'static str,
        report: &mut Report,
    ) {
        if matches!(
            (geschlecht, self.geschlecht),
            (Geschlecht::Weiblich, Geschlecht::Maennlich)
                | (Geschlecht::Maennlich, Geschlecht::Weiblich)
        ) {
            report.push(
                Finding::new(DiagnosticCode::ContradictoryValue)
                    .place(place)
                    .element(element)
                    .field("geschlecht")
                    .value(geschlecht.code())
                    .expected(self.geschlecht.code()),
            );
        }
    }
}

/// Zwei Angaben, die jede für sich stimmen, aber nicht zusammen. Gelesen wird das trotzdem.
pub(super) fn contradiction(report: &Report) -> Finding {
    Finding::new(DiagnosticCode::InvalidValue).severity(strict(report))
}

/// Lesen mit Warnung, schreiben gar nicht.
const fn strict(report: &Report) -> Severity {
    if report.is_reading() { Severity::Warning } else { Severity::Error }
}

/// Ob eine Grenze das Gesamtalter einer Masters-Staffel ist.
pub(super) fn nennt_staffel(klasse: &Wertungsklasse) -> bool {
    let Wertungsklasse::Altersklasse { von, bis } = klasse else { return false };
    [von, bis].into_iter().any(|grenze| matches!(grenze, Some(Altersklasse::MastersStaffel(_))))
}

/// Die Reihenfolge der Altersklassen; A ist die älteste. Wo J steht, sagt die Norm nicht.
pub(super) const fn rank(klasse: Altersklasse) -> Option<u8> {
    Some(match klasse {
        Altersklasse::A => 0,
        Altersklasse::B => 1,
        Altersklasse::C => 2,
        Altersklasse::D => 3,
        Altersklasse::E => 4,
        _ => return None,
    })
}

/// Art und Platz einer Altersklasse; vergleichen lassen sich nur Klassen derselben Art. `J` steht
/// hinter den Buchstaben: `A` bis `J` kommt infrage, `J` bis `A` nicht. Ab 1000 ist es ein Jahrgang,
/// den schon [`klasse`] beanstandet.
fn order(klasse: Altersklasse) -> Option<(u8, u16)> {
    match klasse {
        Altersklasse::J => Some((0, u16::from(u8::MAX))),
        Altersklasse::Masters(alter @ ..1000) => Some((1, alter)),
        Altersklasse::MastersStaffel(alter @ ..1000) => Some((2, alter)),
        letter => rank(letter).map(|rank| (0, rank.into())),
    }
}

/// Grenzen, die lesbar sind, aber kaum so gemeint: ein Jahrgang `12` und Klassen, die mit der
/// falschen Grenze beginnen, etwa `E` bis `A` oder `30` bis `25`.
fn grenzen(klasse: &Wertungsklasse, place: Place, element: &'static str, report: &mut Report) {
    let finding = |code| Finding::new(code).place(place).element(element);
    match klasse {
        Wertungsklasse::Jahrgang { von, bis } => {
            let short = |grenze: &Option<u16>| grenze.filter(|jahr| (1..1000).contains(jahr));
            let lower = short(von).map(|jahr| ("mindestJgAk", jahr));
            if let Some((field, jahr)) = lower.or(short(bis).map(|jahr| ("maximalJgAk", jahr))) {
                let finding = finding(DiagnosticCode::ImplausibleValue).field(field);
                let finding = finding.severity(strict(report));
                report.push(finding.value(jahr.to_string()).expected("1000..9998"));
            }
        }
        Wertungsklasse::Altersklasse { von: Some(von), bis: Some(bis) }
            if order(*von).zip(order(*bis)).is_some_and(|(a, b)| a.0 == b.0 && a.1 > b.1) =>
        {
            let finding = finding(DiagnosticCode::ContradictoryValue).field("mindestJgAk");
            report.push(finding.value(format!("{von};{bis}")).expected(format!("{bis};{von}")));
        }
        _ => {}
    }
}

/// Prüft eine Klasse. `staffel` sagt, ob sie für eine Staffel gilt; `None`, wenn das offen ist.
pub(super) fn klasse(
    klasse: &Wertungsklasse,
    staffel: Option<bool>,
    place: Place,
    element: &'static str,
    report: &mut Report,
) {
    check_klasse(klasse, place, element, report);
    grenzen(klasse, place, element, report);
    let Wertungsklasse::Altersklasse { von, bis } = klasse else { return };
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
/// gemeint ist immer dasselbe; deshalb ein Hinweis je Liste. Der Schreiber bringt sie in die
/// Reihenfolge der Norm, siehe [`Wertungsklasse::ordered`].
#[derive(Default)]
pub(super) struct Swapped {
    first: Option<(Place, &'static str)>,
    count: u32,
}

impl Swapped {
    pub(super) fn add(&mut self, klasse: &Wertungsklasse, place: Place, element: &'static str) {
        if matches!(klasse, Wertungsklasse::Jahrgang { von: Some(von), bis: Some(bis) } if von > bis)
        {
            self.first.get_or_insert((place, element));
            self.count += 1;
        }
    }

    pub(super) fn report(self, report: &mut Report) {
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
