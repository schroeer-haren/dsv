use alloc::{string::String, vec::Vec};
use core::fmt;

use super::{Diagnostic, Language, message};
use crate::schema::Listenart;

/// Warum es in den Daten nichts zu lesen gibt.
///
/// Alles andere ist ein Befund neben dem Ergebnis.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadError {
    /// Die Eingabe ist leer.
    Empty,
    /// Das Element `FORMAT` fehlt: Das ist keine DSV-Datei.
    NotDsv,
    /// Die Datei ist nicht in UTF-8 geschrieben.
    InvalidEncoding {
        /// Erste betroffene Zeile, ab 1.
        line: u32,
    },
    /// Eine andere Version als DSV7 oder DSV8.
    UnsupportedVersion {
        /// Die Angabe aus der Datei.
        found: String,
    },
    /// Keine Listenart der Norm.
    UnknownListenart {
        /// Die Angabe aus der Datei.
        found: String,
    },
    /// Eine Listenart der Norm, die diese Vorversion noch nicht liest.
    NotYetSupported {
        /// Die Listenart der Datei.
        found: Listenart,
    },
    /// Eine andere Liste als verlangt.
    WrongListenart {
        /// Das verlangte Modell.
        expected: &'static str,
        /// Die Listenart der Datei.
        found: Listenart,
    },
}

impl ReadError {
    /// Stabile Kennung, etwa `unsupported-version`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::NotDsv => "not-dsv",
            Self::InvalidEncoding { .. } => "invalid-encoding",
            Self::UnsupportedVersion { .. } => "unsupported-version",
            Self::UnknownListenart { .. } => "unknown-listenart",
            Self::NotYetSupported { .. } => "not-yet-supported",
            Self::WrongListenart { .. } => "wrong-listenart",
        }
    }

    /// Der Fehler als Satz.
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        message::read_error(self, language)
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::En))
    }
}

impl core::error::Error for ReadError {}

/// Warum sich ein Modell nicht schreiben lässt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteError {
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl WriteError {
    /// Alle Befunde, mindestens einer davon ein Fehler.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Stabile Kennung: `invalid-list`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        "invalid-list"
    }

    /// Der erste Fehler als Satz und die Zahl der übrigen.
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        message::write_error(&self.diagnostics, language)
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::En))
    }
}

impl core::error::Error for WriteError {}
