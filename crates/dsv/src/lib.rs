//! Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands (DSV7 und DSV8).
//!
//! Zwei Einstiege, je nach Absicht:
//!
//! - [`read`] und [`write`](fn@write) arbeiten mit dem **Modell**: Personen, Starts, Zeiten.
//!   Lesen ist tolerant und nennt Mängel als Befunde, Schreiben ist streng.
//! - [`Document`] hält die **Datei** selbst, Byte für Byte, und ändert einzelne Felder.
//!
//! ```
//! use dsv::{Ergebnisliste, Language};
//!
//! # let bytes = include_bytes!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
//! let gelesen = dsv::read_as::<Ergebnisliste>(bytes)?;
//! for befund in &gelesen.diagnostics {
//!     println!("{}", befund.message(Language::De));
//! }
//! assert!(gelesen.is_complete());
//! # Ok::<(), dsv::ReadError>(())
//! ```
//!
//! Was beim Lesen nicht ins Modell passt, steht dort unter `losses`. Solange da etwas
//! steht, verweigert [`write`](fn@write) die Datei: Nichts geht still verloren.

// Nur die Werkzeuge des Repositorys brauchen die Standardbibliothek.
#![cfg_attr(not(feature = "tooling"), no_std)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;
#[cfg(test)]
extern crate std;

#[macro_use]
mod schema;
mod api;
mod check;
mod convert;
mod diagnostic;
mod document;
mod file;
mod format;
mod model;
#[cfg(feature = "serde")]
mod text_serde;
#[cfg(feature = "tooling")]
#[doc(hidden)]
pub mod tooling;
mod value;

#[cfg(feature = "zip")]
pub use api::unpack;
pub use api::{Liste, Model, ReadOptions, Reading, WriteOptions, check, read, read_as, write};
pub use convert::{Change, ChangeKind, Conversion, convert};
#[cfg(feature = "zip")]
pub use diagnostic::PackError;
pub use diagnostic::{
    ArchiveProblem, Diagnostic, DiagnosticCode, Language, Loss, ReadError, Severity, WriteError,
};
pub use document::{Document, EditError, Element, FieldEdit, Line, LineKind};
pub use file::DsvFile;
#[cfg(feature = "zip")]
pub use file::{PackedFile, UnpackedFile};
pub use model::{
    Ausrichter, Ergebnisliste, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Vereinsmeldeliste,
    Wertung, WettkampfKey, Wettkampfdefinitionsliste, ergebnisliste, vereinsmeldeliste,
    wettkampfdefinitionsliste,
};
pub use schema::codes::{
    Ausuebung, Bahnlaenge, Bestenliste, Enm, Geschlecht, Kampfrichtergruppe, Kampfrichterposition,
    Meldegeldtyp, Nachweisbahn, Nichtwertung, Startklasse, StartklasseBrust, StartklasseLagen,
    Technik, Wettkampfart, Zeitmessung,
};
pub use schema::{Listenart, Version};
pub use value::{
    Altersklasse, Betrag, Datum, Kennzahl, ParseValueError, Strecke, Uhrzeit, Wertungsklasse, Zeit,
};
