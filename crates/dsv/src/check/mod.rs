//! Regeln über mehrere Felder und Zeilen. Sie gelten beim Lesen wie beim Schreiben; wie
//! schwer ein Verstoß wiegt, legt der Code des Befunds fest.
//!
//! [`rows`] sieht nur die Zeilen und gilt damit für jede Liste von selbst. Die übrigen Module
//! prüfen das Modell einer Liste und nur, was sich erst dort zeigt.

pub(crate) mod ergebnisliste;
pub(crate) mod rows;
pub(crate) mod vereinsmeldeliste;
mod wettkampf;
pub(crate) mod wettkampfdefinitionsliste;

use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
};

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::schema::Format;
use crate::value::{Kennzahl, Wertungsklasse};

/// Meldet beim Schreiben eine Klasse, die in der Datei etwas anderes hieße als im Modell, etwa
/// ein Jahrgang 9999. Dem Text sieht man das nicht an. Was dort auffällt, meldet [`rows`].
pub(crate) fn check_klasse(
    klasse: &Wertungsklasse,
    place: Place,
    element: &'static str,
    report: &mut Report,
) {
    if report.is_reading() {
        return;
    }
    let (typ, von, bis) = klasse.to_cells();
    let read = Wertungsklasse::from_cells(Some(typ), &von, &bis);
    if let Some(mismatch) = klasse.mismatch().filter(|_| read.mismatch().is_none()) {
        report.push(
            Finding::new(DiagnosticCode::InvalidValue)
                .place(place)
                .element(element)
                .field(mismatch.field)
                .value(mismatch.value)
                .expected(mismatch.expected),
        );
    }
}

/// Vereine im Ausland haben weder Kennzahl noch Landesverband. Ein deutscher Verein mit
/// Kennzahl gehört dem DSV an und damit einem Landesverband. Umgekehrt hat jeder Verein eines
/// Landesverbands eine Kennzahl; nur Auswahlmannschaften (99) kennen ihre nicht immer.
///
/// Deutsche Vereine ohne beides gibt es: Echte Dateien führen Gliederungen der DLRG so.
fn check_vereinsdaten(
    nation: &str,
    kennzahl: Option<Kennzahl>,
    landesverband: Option<u16>,
    place: Place,
    report: &mut Report,
) {
    // Ein Kürzel in falscher Form ist schon gemeldet.
    if !Format::Nation.matches(nation) {
        return;
    }
    // Echte Protokolle nennen deutsche Vereine mit fremder Nation. Welche Angabe falsch ist, weiß
    // dort niemand mehr; in der eigenen Meldung lässt es sich klären.
    let severity = if report.rejects_wrong_form() { Severity::Error } else { Severity::Warning };
    let mut wrong = |field, value: String, expected: &str| {
        report.push(
            Finding::new(DiagnosticCode::ImplausibleValue)
                .severity(severity)
                .place(place)
                .element("VEREIN")
                .field(field)
                .value(value)
                .expected(format!("{nation}: {expected}")),
        );
    };
    let kennzahl = kennzahl.filter(|kennzahl| kennzahl.is_some());
    if nation == "GER" {
        if kennzahl.is_some() && landesverband == Some(0) {
            wrong("landesschwimmverband", "0".to_owned(), "1..18, 99");
        }
        if kennzahl.is_none() && landesverband.is_some_and(|verband| (1..=18).contains(&verband)) {
            report.push(
                Finding::new(DiagnosticCode::ConditionalFieldRequired)
                    .severity(severity)
                    .place(place)
                    .element("VEREIN")
                    .field("vereinskennzahl")
                    .expected("0001..9999"),
            );
        }
        return;
    }
    if let Some(kennzahl) = kennzahl {
        wrong("vereinskennzahl", kennzahl.to_string(), "0");
    }
    if let Some(landesverband) = landesverband.filter(|&landesverband| landesverband != 0) {
        wrong("landesschwimmverband", landesverband.to_string(), "0");
    }
}
