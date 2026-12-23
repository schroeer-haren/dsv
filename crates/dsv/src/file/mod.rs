//! Die fertige Datei: Name und Inhalt.

#[cfg(feature = "zip")]
pub(crate) mod archive;
mod name;

use alloc::{string::String, vec::Vec};

pub(crate) use name::{FileName, Replaced};

use crate::diagnostic::Diagnostic;

#[cfg(feature = "zip")]
use crate::diagnostic::PackError;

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

    /// Packt die Datei als `.DSV8z`, die auf dem Weg kein Programm mehr verändert.
    ///
    /// # Errors
    ///
    /// Bei DSV7: Gepackte Dateien gibt es erst seit DSV8.
    #[cfg(feature = "zip")]
    pub fn pack(&self) -> Result<PackedFile, PackError> {
        PackedFile::new(&self.name, &self.text)
    }

    /// Warnungen und Hinweise; Fehler hätten die Datei verhindert.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

/// Eine Datei, wie [`ReadOptions::unpack`](crate::ReadOptions::unpack) sie liefert.
#[cfg(feature = "zip")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnpackedFile {
    /// Der Name der Datei im Archiv, ohne Pfad. `None`, wenn sie nicht gepackt war.
    ///
    /// Er kommt von außen. Nie ungeprüft als HTML ausgeben oder als Dateiname verwenden.
    pub name: Option<String>,
    /// Der Inhalt.
    pub text: String,
}

/// Eine gepackte DSV8-Datei. [`read`](fn@crate::read) liest sie wie jede andere.
#[cfg(feature = "zip")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PackedFile {
    /// Der Dateiname, etwa `2027-01-10-Haren-SVHaren-Me.DSV8z`.
    pub name: String,
    /// Der Inhalt.
    pub bytes: Vec<u8>,
}

#[cfg(feature = "zip")]
impl PackedFile {
    /// Packt den Text einer DSV8-Datei. `name` ist der Name der ungepackten Datei.
    ///
    /// Wer die Datei gerade geschrieben hat, nimmt [`DsvFile::pack`].
    ///
    /// # Errors
    ///
    /// Wenn der Name kein bloßer Dateiname auf `.DSV8` ist oder der Text keine DSV8-Datei.
    pub fn new(name: &str, text: &str) -> Result<Self, PackError> {
        archive::pack(name, text)
    }
}
