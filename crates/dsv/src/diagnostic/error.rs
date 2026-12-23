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
    /// Eine andere Liste als verlangt.
    WrongListenart {
        /// Das verlangte Modell.
        expected: &'static str,
        /// Die Listenart der Datei.
        found: Listenart,
    },
    /// Die Datei ist zu groß, bei einer gepackten ihr Inhalt.
    TooLarge {
        /// Die Grenze in Bytes, siehe `ReadOptions::max_bytes`.
        limit: usize,
    },
    /// Eine gepackte Datei, die sich nicht entpacken lässt.
    InvalidArchive {
        /// Was mit ihr nicht stimmt.
        reason: ArchiveProblem,
    },
}

/// Warum sich eine gepackte Datei nicht entpacken lässt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArchiveProblem {
    /// Beschädigt, abgeschnitten oder größer als angegeben.
    Damaged,
    /// Mit einem Kennwort geschützt.
    Encrypted,
    /// Mehrteilig, ZIP64 oder anders als mit Deflate gepackt.
    Unsupported,
    /// Die Datei darin ist selbst gepackt.
    Nested,
    /// Nicht genau eine Datei im Archiv.
    WrongFileCount,
    /// Die Datei darin liegt in einem Ordner, oder ihr Name enthält Steuer- oder
    /// Richtungszeichen oder ist länger als 255 Bytes.
    InvalidName,
}

impl ArchiveProblem {
    const fn code(self) -> &'static str {
        match self {
            Self::Damaged => "archive-damaged",
            Self::Encrypted => "archive-encrypted",
            Self::Unsupported => "archive-unsupported",
            Self::Nested => "archive-nested",
            Self::WrongFileCount => "archive-file-count",
            Self::InvalidName => "archive-file-name",
        }
    }

    pub(super) const fn describe(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Damaged, Language::De) => "Sie ist beschädigt",
            (Self::Damaged, Language::En) => "it is damaged",
            (Self::Encrypted, Language::De) => "Sie ist mit einem Kennwort geschützt",
            (Self::Encrypted, Language::En) => "it is protected by a password",
            (Self::Unsupported, Language::De) => {
                "Sie ist aufgeteilt, im Format ZIP64 oder ungewöhnlich gepackt"
            }
            (Self::Unsupported, Language::En) => "it is split, in ZIP64 format or packed unusually",
            (Self::Nested, Language::De) => "Die Datei darin ist noch einmal gepackt",
            (Self::Nested, Language::En) => "the file inside is packed as well",
            (Self::WrongFileCount, Language::De) => "Sie muss genau eine Datei enthalten",
            (Self::WrongFileCount, Language::En) => "it must contain exactly one file",
            (Self::InvalidName, Language::De) => {
                "Die Datei darin liegt in einem Ordner oder hat einen unzulässigen Namen"
            }
            (Self::InvalidName, Language::En) => {
                "the file inside is in a folder or has a name that is not allowed"
            }
        }
    }
}

/// Warum sich eine Datei nicht packen lässt.
#[cfg(feature = "zip")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackError {
    /// Der Name ist kein bloßer Dateiname auf `.DSV8`.
    InvalidName,
    /// Der Text ist keine DSV8-Datei oder beginnt mit einer Bytereihenfolge-Marke. Gepackte
    /// Dateien gibt es erst seit DSV8.
    NotDsv8,
}

#[cfg(feature = "zip")]
impl PackError {
    /// Stabile Kennung: `not-packable`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        "not-packable"
    }

    /// Der Fehler als Satz.
    #[must_use]
    pub fn message(self, language: Language) -> String {
        let text = match (self, language) {
            (Self::InvalidName, Language::De) => {
                "Zum Packen muss der Dateiname auf .DSV8 enden und darf keinen Pfad enthalten."
            }
            (Self::InvalidName, Language::En) => {
                "To be packed, the file name must end in .DSV8 and contain no path."
            }
            (Self::NotDsv8, Language::De) => "Packen lassen sich nur Dateien in DSV8.",
            (Self::NotDsv8, Language::En) => "Only DSV8 files can be packed.",
        };
        text.into()
    }
}

#[cfg(feature = "zip")]
impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::En))
    }
}

#[cfg(feature = "zip")]
impl core::error::Error for PackError {}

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
            Self::WrongListenart { .. } => "wrong-listenart",
            Self::TooLarge { .. } => "too-large",
            Self::InvalidArchive { reason } => reason.code(),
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
