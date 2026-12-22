//! Die fertige Datei: Name und Inhalt.

mod name;

use alloc::{string::String, vec::Vec};

pub(crate) use name::{FileName, NameError};

use crate::diagnostic::Diagnostic;

/// Eine geschriebene DSV-Datei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsvFile {
    pub(crate) name: String,
    pub(crate) text: String,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl DsvFile {
    /// Der Dateiname nach der Norm, etwa `2027-01-10-Haren-SVHaren-Pr.DSV8`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Der Inhalt; UTF-8 ohne Bytereihenfolge-Marke, Zeilenende CRLF.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Der Inhalt, ohne ihn zu kopieren.
    #[must_use]
    pub fn into_text(self) -> String {
        self.text
    }

    /// Warnungen und Hinweise; Fehler hätten die Datei verhindert.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
