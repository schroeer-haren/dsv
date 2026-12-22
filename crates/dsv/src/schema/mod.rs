//! Einzige Quelle des Formatwissens: Elemente, Felder und Codes der Norm.
//!
//! `elements!` macht aus einer Tabelle zweierlei: die Beschreibung zur Laufzeit
//! ([`ElementDef`]) und je Element einen Zeilentyp. Die Übersetzung in `format`
//! zerlegt jeden Zeilentyp vollständig; ein neues Feld übersetzt deshalb erst
//! wieder, wenn alle Stellen es behandeln.

#[macro_use]
mod macros;
pub(crate) mod codes;
mod common;
pub(crate) mod ergebnisliste;
mod field;
mod list;
#[allow(dead_code, reason = "die Zeilentypen benutzt erst das Modell aus Paket P5")]
pub(crate) mod vereinsmeldeliste;
#[allow(dead_code, reason = "die Zeilentypen benutzt erst das Modell aus Paket P6")]
pub(crate) mod wettkampfdefinitionsliste;

pub use field::Note;
pub(crate) use field::{
    Allowed, Cell, FieldDef, FieldType, Format, JaNein, JgAk, Kennzahl, Sechsstellig, Text,
    Vorzeichen,
};
pub(crate) use list::{ElementDef, ListDef, Occurrence, ReadCells, Row, WriteCells, list_def};
pub use list::{Listenart, Version};
