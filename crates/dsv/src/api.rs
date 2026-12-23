//! Die öffentlichen Funktionen zum Lesen, Prüfen und Schreiben.

// `sealed::Sealed` ist außerhalb des Crates nicht benennbar und darf interne Typen nennen.
#![allow(private_interfaces)]

use alloc::{borrow::Cow, string::String, vec::Vec};

use crate::check as rules;
use crate::diagnostic::{
    Diagnostic, DiagnosticCode, Direction, Finding, Loss, Place, ReadError, Report, Severity,
    WriteError,
};
use crate::document::{Document, lexer};
use crate::file::{DsvFile, FileName, Replaced};
#[cfg(feature = "zip")]
use crate::file::{UnpackedFile, archive};
use crate::format::{self, RowSource, RowWriter};
use crate::model::ergebnisliste::Ergebnisart;
use crate::model::{Ergebnisliste, Vereinsmeldeliste};
use crate::schema::{Listenart, Version, list_def};

/// Eine gelesene Datei: das Modell und was beim Lesen auffiel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reading<L = Liste> {
    /// Name der Datei, die in einer gepackten steckt; `None` bei einer ungepackten.
    pub name: Option<String>,
    /// Version der Datei.
    pub version: Version,
    /// Der Inhalt.
    pub liste: L,
    /// Befunde nach Zeilen.
    pub diagnostics: Vec<Diagnostic>,
}

impl<L: Model> Reading<L> {
    /// Ob mindestens ein Befund ein Fehler ist.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Error)
    }

    /// Ob alles aus der Datei im Modell steht, also `liste.losses` leer ist.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.liste.losses().is_empty()
    }
}

/// Eine Liste beliebiger Art. Die übrigen Listenarten kommen mit den nächsten Paketen.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[non_exhaustive]
pub enum Liste {
    /// Die Meldung eines Vereins.
    Vereinsmeldeliste(Vereinsmeldeliste),
    /// Protokoll oder Vereinsergebnisliste.
    Ergebnisliste(Ergebnisliste),
}

impl Liste {
    /// Die Listenart der Norm.
    #[must_use]
    pub const fn listenart(&self) -> Listenart {
        match self {
            Self::Vereinsmeldeliste(_) => Listenart::Vereinsmeldeliste,
            Self::Ergebnisliste(liste) => liste.listenart.listenart(),
        }
    }
}

/// Ein Modell, das sich lesen und schreiben lässt: [`Liste`] und die einzelnen Listen.
///
/// Die Menge ist abgeschlossen; andere Typen können das Trait nicht umsetzen.
pub trait Model: sealed::Sealed {}

impl Model for Liste {}
impl Model for Vereinsmeldeliste {}
impl Model for Ergebnisliste {}

mod sealed {
    use alloc::vec::Vec;

    use super::{FileName, Listenart, Report, RowSource, RowWriter, Version};
    use crate::diagnostic::Loss;

    /// Was jede Liste können muss. Von außen nicht erreichbar.
    pub trait Sealed: Sized {
        /// Name in Fehlermeldungen.
        const NAME: &'static str;

        /// Liest die Zeilen; `None`, wenn die Listenart nicht zum Modell gehört.
        fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self>;
        fn listenart(&self) -> Listenart;
        fn losses(&self) -> &[Loss];
        fn set_losses(&mut self, losses: Vec<Loss>);
        /// Regeln über mehrere Felder.
        fn check(&self, report: &mut Report);
        fn write(&self, writer: &mut RowWriter<'_>);
        fn file_name(&self, version: Version) -> FileName<'_>;
    }
}

impl sealed::Sealed for Ergebnisliste {
    const NAME: &'static str = "Ergebnisliste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        let art = match listenart {
            Listenart::Wettkampfergebnisliste => Ergebnisart::Wettkampfergebnisliste,
            Listenart::Vereinsergebnisliste => Ergebnisart::Vereinsergebnisliste,
            Listenart::Wettkampfdefinitionsliste | Listenart::Vereinsmeldeliste => return None,
        };
        Some(format::ergebnisliste::read(source, art, report))
    }

    fn listenart(&self) -> Listenart {
        self.listenart.listenart()
    }

    fn losses(&self) -> &[Loss] {
        &self.losses
    }

    fn set_losses(&mut self, losses: Vec<Loss>) {
        self.losses = losses;
    }

    fn check(&self, report: &mut Report) {
        rules::ergebnisliste::check(self, report);
    }

    fn write(&self, writer: &mut RowWriter<'_>) {
        format::ergebnisliste::write(self, writer);
    }

    fn file_name(&self, version: Version) -> FileName<'_> {
        FileName {
            listenart: self.listenart.listenart(),
            version,
            datum: self.abschnitte.iter().filter_map(|a| a.datum).max(),
            ort: &self.veranstaltung.ort,
            verein: self.vereine.first().map(|v| v.name.as_str()),
            kennzahl: self.vereine.first().and_then(|v| v.kennzahl),
            sequence_number: None,
        }
    }
}

impl sealed::Sealed for Vereinsmeldeliste {
    const NAME: &'static str = "Vereinsmeldeliste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        (listenart == Listenart::Vereinsmeldeliste)
            .then(|| format::vereinsmeldeliste::read(source, report))
    }

    fn listenart(&self) -> Listenart {
        Listenart::Vereinsmeldeliste
    }

    fn losses(&self) -> &[Loss] {
        &self.losses
    }

    fn set_losses(&mut self, losses: Vec<Loss>) {
        self.losses = losses;
    }

    fn check(&self, report: &mut Report) {
        rules::vereinsmeldeliste::check(self, report);
    }

    fn write(&self, writer: &mut RowWriter<'_>) {
        format::vereinsmeldeliste::write(self, writer);
    }

    fn file_name(&self, version: Version) -> FileName<'_> {
        FileName {
            listenart: Listenart::Vereinsmeldeliste,
            version,
            datum: self.abschnitte.iter().filter_map(|a| a.datum).max(),
            ort: &self.veranstaltung.ort,
            verein: Some(self.verein.name.as_str()),
            kennzahl: self.verein.kennzahl,
            sequence_number: None,
        }
    }
}

impl sealed::Sealed for Liste {
    const NAME: &'static str = "Liste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        match listenart {
            Listenart::Vereinsmeldeliste => {
                sealed::Sealed::read(source, listenart, report).map(Self::Vereinsmeldeliste)
            }
            _ => sealed::Sealed::read(source, listenart, report).map(Self::Ergebnisliste),
        }
    }

    fn listenart(&self) -> Listenart {
        Self::listenart(self)
    }

    fn losses(&self) -> &[Loss] {
        match self {
            Self::Vereinsmeldeliste(liste) => liste.losses(),
            Self::Ergebnisliste(liste) => liste.losses(),
        }
    }

    fn set_losses(&mut self, losses: Vec<Loss>) {
        match self {
            Self::Vereinsmeldeliste(liste) => liste.set_losses(losses),
            Self::Ergebnisliste(liste) => liste.set_losses(losses),
        }
    }

    fn check(&self, report: &mut Report) {
        match self {
            Self::Vereinsmeldeliste(liste) => sealed::Sealed::check(liste, report),
            Self::Ergebnisliste(liste) => sealed::Sealed::check(liste, report),
        }
    }

    fn write(&self, writer: &mut RowWriter<'_>) {
        match self {
            Self::Vereinsmeldeliste(liste) => sealed::Sealed::write(liste, writer),
            Self::Ergebnisliste(liste) => sealed::Sealed::write(liste, writer),
        }
    }

    fn file_name(&self, version: Version) -> FileName<'_> {
        match self {
            Self::Vereinsmeldeliste(liste) => liste.file_name(version),
            Self::Ergebnisliste(liste) => liste.file_name(version),
        }
    }
}

/// Liest eine DSV-Datei beliebiger Art, auch eine gepackte (`.DSV8z`).
///
/// # Errors
///
/// Nur, wenn es nichts Verwertbares gibt, siehe [`ReadError`]. Alles andere steht in
/// [`Reading::diagnostics`].
pub fn read(data: impl AsRef<[u8]>) -> Result<Reading, ReadError> {
    read_as(data)
}

/// Liest eine DSV-Datei, die eine bestimmte Liste enthalten soll.
///
/// # Errors
///
/// Wie [`read`], dazu [`ReadError::WrongListenart`] bei einer anderen Liste.
pub fn read_as<L: Model>(data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError> {
    ReadOptions::new().read_as(data)
}

/// Einstellungen zum Lesen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadOptions {
    #[cfg_attr(not(feature = "zip"), allow(dead_code, reason = "gilt nur für gepackte Dateien"))]
    max_unpacked_bytes: usize,
}

impl Default for ReadOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ReadOptions {
    /// Die Vorgaben, die auch [`read`] benutzt.
    #[must_use]
    pub const fn new() -> Self {
        // Die größten echten Dateien haben ein Megabyte.
        Self { max_unpacked_bytes: 16 * 1024 * 1024 }
    }

    /// Wie groß der Inhalt einer gepackten Datei höchstens sein darf; Vorgabe 16 MiB.
    #[must_use]
    pub const fn max_unpacked_bytes(mut self, bytes: usize) -> Self {
        self.max_unpacked_bytes = bytes;
        self
    }

    /// Liest eine DSV-Datei beliebiger Art, siehe [`read`](fn@read).
    ///
    /// # Errors
    ///
    /// Wie [`read`](fn@read).
    pub fn read(&self, data: impl AsRef<[u8]>) -> Result<Reading, ReadError> {
        self.read_as(data)
    }

    /// Liest eine bestimmte Liste, siehe [`read_as`](fn@read_as).
    ///
    /// # Errors
    ///
    /// Wie [`read_as`](fn@read_as).
    pub fn read_as<L: Model>(&self, data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError> {
        let (name, content) = self.open(data.as_ref())?;
        read_text(&content).map(|reading| Reading { name, ..reading })
    }

    /// Nimmt eine Datei als [`Document`] an, auch eine gepackte. Wie [`Document::parse`], aber
    /// mit der eigenen Grenze.
    ///
    /// # Errors
    ///
    /// Wie [`Document::parse`].
    pub fn document(&self, data: impl AsRef<[u8]>) -> Result<Document, ReadError> {
        let (name, content) = self.open(data.as_ref())?;
        Ok(Document::new(name, lexer::decode(&content)?))
    }

    /// Holt die Datei aus einer gepackten (`.DSV8z`), ohne sie zu deuten.
    ///
    /// Eine ungepackte Datei kommt unverändert zurück, nur ohne Namen. So braucht niemand vorher
    /// nachzusehen, was er bekommen hat.
    ///
    /// # Errors
    ///
    /// Wenn sich die Datei nicht entpacken lässt, leer oder nicht in UTF-8 geschrieben ist.
    #[cfg(feature = "zip")]
    pub fn unpack(&self, data: impl AsRef<[u8]>) -> Result<UnpackedFile, ReadError> {
        let (name, content) = self.open(data.as_ref())?;
        Ok(UnpackedFile { name, text: lexer::decode(&content)?.into() })
    }

    /// Der Inhalt und, bei einer gepackten Datei, sein Name.
    #[cfg_attr(
        not(feature = "zip"),
        allow(clippy::unnecessary_wraps, clippy::unused_self, reason = "gibt es nur gepackt")
    )]
    fn open<'a>(&self, data: &'a [u8]) -> Result<(Option<String>, Cow<'a, [u8]>), ReadError> {
        #[cfg(feature = "zip")]
        if archive::is_archive(data) {
            let archive::Unpacked { name, content } =
                archive::unpack(data, self.max_unpacked_bytes)?;
            return Ok((Some(name), Cow::Owned(content)));
        }
        Ok((None, Cow::Borrowed(data)))
    }
}

/// Holt die Datei aus einer gepackten, siehe [`ReadOptions::unpack`].
///
/// # Errors
///
/// Wie [`ReadOptions::unpack`].
#[cfg(feature = "zip")]
pub fn unpack(data: impl AsRef<[u8]>) -> Result<UnpackedFile, ReadError> {
    ReadOptions::new().unpack(data)
}

fn read_text<L: Model>(data: &[u8]) -> Result<Reading<L>, ReadError> {
    let text = lexer::decode(data)?;
    let header = format::header(text)?;
    let (version, listenart) = (header.version, header.listenart);
    let source = RowSource::new(text, listenart)?;

    let mut report = Report::new(Direction::Read, version, listenart, format::model_field);
    let mut liste = L::read(&source, listenart, &mut report).ok_or(match listenart {
        Listenart::Wettkampfdefinitionsliste => ReadError::NotYetSupported { found: listenart },
        _ => ReadError::WrongListenart { expected: L::NAME, found: listenart },
    })?;
    liste.check(&mut report);
    let (diagnostics, losses) = report.finish();
    liste.set_losses(losses);
    Ok(Reading { name: None, version, liste, diagnostics })
}

/// Prüft ein Modell, ohne es zu schreiben: dieselben Befunde wie bei [`write`](fn@write).
pub fn check(liste: &impl Model, version: Version) -> Vec<Diagnostic> {
    match write(liste, version) {
        Ok(file) => file.diagnostics,
        Err(error) => error.diagnostics,
    }
}

/// Prüft ein Modell und schreibt es als neue Datei.
///
/// # Errors
///
/// Wenn mindestens ein Befund ein Fehler ist. Eine Möglichkeit, das zu übergehen, gibt es
/// nicht.
pub fn write(liste: &impl Model, version: Version) -> Result<DsvFile, WriteError> {
    WriteOptions::new(version).write(liste)
}

/// Einstellungen zum Schreiben.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteOptions {
    version: Version,
    sequence_number: Option<u32>,
}

impl WriteOptions {
    /// Schreibt in dieser Version.
    #[must_use]
    pub const fn new(version: Version) -> Self {
        Self { version, sequence_number: None }
    }

    /// Unterscheidet im Dateinamen mehrere Dateien vom selben Tag und Ort: `Haren2`.
    #[must_use]
    pub const fn sequence_number(mut self, number: u32) -> Self {
        self.sequence_number = Some(number);
        self
    }

    /// Prüft und schreibt, siehe [`write`](fn@write).
    ///
    /// # Errors
    ///
    /// Wenn mindestens ein Befund ein Fehler ist.
    pub fn write<L: Model>(&self, liste: &L) -> Result<DsvFile, WriteError> {
        let listenart = liste.listenart();
        let mut report =
            Report::new(Direction::Write, self.version, listenart, format::model_field);
        for loss in liste.losses() {
            report.push_loss(loss);
        }
        liste.check(&mut report);
        let text = list_def(listenart).map(|list| {
            let mut writer = RowWriter::new(list, &mut report);
            liste.write(&mut writer);
            writer.finish()
        });
        let name =
            FileName { sequence_number: self.sequence_number, ..liste.file_name(self.version) };
        let built = name.build();
        // Fehlt eine Angabe ganz, ist das schon gemeldet. Hier geht es um Namen ohne ein einziges
        // lateinisches Zeichen.
        if let Some((_, replaced)) = built.as_ref().filter(|_| !report.has_errors()) {
            for part in replaced {
                report.push(replacement(part, &name));
            }
        }
        let name = built.map(|(name, _)| name);
        let failed = report.has_errors();
        let (diagnostics, _) = report.finish();
        match (name, text) {
            (Some(name), Some(text)) if !failed => Ok(DsvFile { name, text, diagnostics }),
            _ => Err(WriteError { diagnostics }),
        }
    }
}

/// Warnt, dass ein Name im Dateinamen durch etwas anderes ersetzt ist.
fn replacement(part: &Replaced, name: &FileName<'_>) -> Finding {
    let (place, element, field, value, used) = match part {
        Replaced::Ort => {
            let place = Place::ROOT.field("veranstaltung");
            (place, "VERANSTALTUNG", "veranstaltungsort", name.ort, "Ort")
        }
        Replaced::Verein(used) => {
            let place = match name.listenart {
                Listenart::Vereinsmeldeliste => Place::ROOT.field("verein"),
                _ => Place::ROOT.at("vereine", 0),
            };
            let value = name.verein.unwrap_or_default();
            (place, "VEREIN", "vereinsbezeichnung", value, used.as_str())
        }
    };
    Finding::new(DiagnosticCode::ReplacedInFileName)
        .place(place)
        .element(element)
        .field(field)
        .value(value)
        .expected(used)
}
