//! Das fachliche Modell: was in einer Datei gemeint ist, unabhängig von ihren Zeilen.

mod common;
pub mod ergebnisliste;
pub mod vereinsmeldeliste;

pub use common::{
    Ausrichter, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Wertung, WettkampfKey,
};
pub use ergebnisliste::Ergebnisliste;
pub use vereinsmeldeliste::Vereinsmeldeliste;
