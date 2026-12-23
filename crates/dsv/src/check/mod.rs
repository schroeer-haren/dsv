//! Regeln über mehrere Felder und Zeilen. Sie gelten beim Lesen wie beim Schreiben; wie
//! schwer ein Verstoß wiegt, legt der Code des Befunds fest.
//!
//! [`rows`] sieht nur die Zeilen und gilt damit für jede Liste von selbst. Die übrigen Module
//! prüfen das Modell einer Liste und nur, was sich erst dort zeigt.

pub(crate) mod ergebnisliste;
pub(crate) mod rows;
pub(crate) mod vereinsmeldeliste;
pub(crate) mod wettkampfdefinitionsliste;

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report};
use crate::value::Wertungsklasse;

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
    let (typ, von, bis) = klasse.to_fields();
    let read = Wertungsklasse::from_fields(Some(typ), &von, &bis);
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
