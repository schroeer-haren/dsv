//! Befunde, Fehler und ihre Texte.

mod code;
mod error;
mod label;
mod loss;
mod message;
mod place;
mod report;
mod short;

use alloc::string::String;
use core::fmt;

pub use code::DiagnosticCode;
#[cfg(feature = "zip")]
pub use error::PackError;
pub use error::{ArchiveProblem, ReadError, WriteError};
pub use loss::Loss;
pub(crate) use place::Place;
pub(crate) use report::{Direction, Finding, Report};
pub(crate) use short::{MAX_VALUE, shorten};

/// Wie schwer ein Befund wiegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
pub enum Severity {
    /// Hinweis ohne Handlungsbedarf.
    Info,
    /// Auffällig, aber verwertbar.
    Warning,
    /// Verstoß gegen die Norm. Beim Schreiben verhindert er die Datei.
    Error,
}

/// Sprache der Meldungen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Language {
    /// Deutsch.
    De,
    /// Englisch.
    En,
}

/// Ein Befund beim Lesen, Prüfen oder Schreiben.
///
/// Auswerten lässt er sich über `code` und die Angaben; der Wortlaut der Meldung darf sich
/// jederzeit ändern.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Diagnostic {
    /// Stabile Kennung, etwa `missing-required-field`.
    pub code: DiagnosticCode,
    /// Schwere. Ein Fehler verhindert beim Schreiben die Datei.
    pub severity: Severity,
    /// Ob die Angabe im Modell fehlt und deshalb unter `losses` steht.
    pub data_lost: bool,
    /// Zeile der gelesenen Datei, ab 1.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub line: Option<u32>,
    /// Stelle im Modell, etwa `personen[3].starts[0].endzeit`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub path: Option<String>,
    /// Element der Norm, etwa `PNERGEBNIS`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub element: Option<String>,
    /// Feld des Elements, etwa `endzeit`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub field: Option<String>,
    /// Der beanstandete Wert, höchstens 200 Zeichen. Er stammt aus der Datei und kann Namen oder
    /// DSV-IDs enthalten.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub value: Option<String>,
    /// Was erwartet war.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub expected: Option<String>,
}

impl Diagnostic {
    /// Der Befund als Satz. Er nennt den Wert gekürzt und kann deshalb Namen enthalten; in
    /// Protokolle gehören nur `code`, `path` und `line`.
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        message::diagnostic(self, language)
    }
}

/// Der englische Text von [`message`](Diagnostic::message).
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::En))
    }
}
