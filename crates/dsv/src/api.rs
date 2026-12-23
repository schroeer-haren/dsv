//! Die öffentlichen Funktionen zum Lesen, Prüfen und Schreiben.

// `sealed::Sealed` ist außerhalb des Crates nicht benennbar und darf interne Typen nennen.
#![allow(private_interfaces)]

use alloc::{borrow::Cow, string::String, vec::Vec};

use crate::check as rules;
use crate::convert::{self, Changes};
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
use crate::model::{Ergebnisliste, Vereinsmeldeliste, Wettkampfdefinitionsliste};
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

/// Eine Liste beliebiger Art.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[allow(clippy::large_enum_variant, reason = "je Datei gibt es genau eine")]
#[non_exhaustive]
pub enum Liste {
    /// Ausschreibung.
    Wettkampfdefinitionsliste(Wettkampfdefinitionsliste),
    /// Die Meldung eines Vereins.
    Vereinsmeldeliste(Vereinsmeldeliste),
    /// Protokoll oder Vereinsergebnisliste.
    Ergebnisliste(Ergebnisliste),
}

/// Führt denselben Ausdruck für jede Liste aus.
macro_rules! jede {
    ($self:expr, $liste:ident => $body:expr) => {
        match $self {
            Liste::Wettkampfdefinitionsliste($liste) => $body,
            Liste::Vereinsmeldeliste($liste) => $body,
            Liste::Ergebnisliste($liste) => $body,
        }
    };
}

impl Liste {
    /// Die Listenart der Norm.
    #[must_use]
    pub const fn listenart(&self) -> Listenart {
        match self {
            Self::Wettkampfdefinitionsliste(_) => Listenart::Wettkampfdefinitionsliste,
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
impl Model for Wettkampfdefinitionsliste {}
impl Model for Vereinsmeldeliste {}
impl Model for Ergebnisliste {}

mod sealed {
    use alloc::vec::Vec;

    use super::{Changes, FileName, Listenart, Report, RowSource, RowWriter, Version};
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
        /// Bringt das Modell in die Form der Zielversion, soweit das ohne Raten geht.
        fn convert(&mut self, version: Version, changes: &mut Changes);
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

    fn convert(&mut self, version: Version, changes: &mut Changes) {
        convert::ergebnisliste(self, version, changes);
    }
}

impl sealed::Sealed for Wettkampfdefinitionsliste {
    const NAME: &'static str = "Wettkampfdefinitionsliste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        (listenart == Listenart::Wettkampfdefinitionsliste)
            .then(|| format::wettkampfdefinitionsliste::read(source, report))
    }

    fn listenart(&self) -> Listenart {
        Listenart::Wettkampfdefinitionsliste
    }

    fn losses(&self) -> &[Loss] {
        &self.losses
    }

    fn set_losses(&mut self, losses: Vec<Loss>) {
        self.losses = losses;
    }

    fn check(&self, report: &mut Report) {
        rules::wettkampfdefinitionsliste::check(self, report);
    }

    fn write(&self, writer: &mut RowWriter<'_>) {
        format::wettkampfdefinitionsliste::write(self, writer);
    }

    fn file_name(&self, version: Version) -> FileName<'_> {
        FileName {
            listenart: Listenart::Wettkampfdefinitionsliste,
            version,
            datum: self.abschnitte.iter().filter_map(|a| a.datum).max(),
            ort: &self.veranstaltung.ort,
            verein: None,
            kennzahl: None,
            sequence_number: None,
        }
    }

    fn convert(&mut self, version: Version, changes: &mut Changes) {
        convert::wettkampfdefinitionsliste(self, version, changes);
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

    fn convert(&mut self, version: Version, changes: &mut Changes) {
        convert::vereinsmeldeliste(self, version, changes);
    }
}

impl sealed::Sealed for Liste {
    const NAME: &'static str = "Liste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        match listenart {
            Listenart::Wettkampfdefinitionsliste => {
                sealed::Sealed::read(source, listenart, report).map(Self::Wettkampfdefinitionsliste)
            }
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
        jede!(self, liste => liste.losses())
    }

    fn set_losses(&mut self, losses: Vec<Loss>) {
        jede!(self, liste => liste.set_losses(losses));
    }

    fn check(&self, report: &mut Report) {
        jede!(self, liste => sealed::Sealed::check(liste, report));
    }

    fn write(&self, writer: &mut RowWriter<'_>) {
        jede!(self, liste => sealed::Sealed::write(liste, writer));
    }

    fn file_name(&self, version: Version) -> FileName<'_> {
        jede!(self, liste => liste.file_name(version))
    }

    fn convert(&mut self, version: Version, changes: &mut Changes) {
        jede!(self, liste => sealed::Sealed::convert(liste, version, changes));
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
    max_bytes: usize,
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
        Self { max_bytes: 16 * 1024 * 1024 }
    }

    /// Wie viele Bytes eine Datei höchstens haben darf, bei einer gepackten ihr Inhalt; Vorgabe
    /// 16 MiB. Das Modell braucht ein Vielfaches davon an Speicher.
    #[must_use]
    pub const fn max_bytes(mut self, bytes: usize) -> Self {
        self.max_bytes = bytes;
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
    pub fn read_document(&self, data: impl AsRef<[u8]>) -> Result<Document, ReadError> {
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
    fn open<'a>(&self, data: &'a [u8]) -> Result<(Option<String>, Cow<'a, [u8]>), ReadError> {
        #[cfg(feature = "zip")]
        if archive::is_archive(data) {
            let archive::Unpacked { name, content } = archive::unpack(data, self.max_bytes)?;
            return Ok((Some(name), Cow::Owned(content)));
        }
        if data.len() > self.max_bytes {
            return Err(ReadError::TooLarge { limit: self.max_bytes });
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
    let source = RowSource::new(text, listenart);

    let mut report = Report::new(Direction::Read, version, listenart, format::model_field);
    let mut liste = L::read(&source, listenart, &mut report)
        .ok_or(ReadError::WrongListenart { expected: L::NAME, found: listenart })?;
    liste.check(&mut report);
    let (diagnostics, losses) = report.finish();
    liste.set_losses(losses);
    Ok(Reading { name: None, version, liste, diagnostics })
}

/// Die Stellen, an denen ein Modell nicht zu dieser Version passt: Werte und Angaben, die sie
/// nicht kennt, und Pflichtfelder, die es erst mit ihr gibt.
pub(crate) fn not_in_version<L: Model>(liste: &L, version: Version) -> Vec<String> {
    let listenart = liste.listenart();
    let list = list_def(listenart);
    let mut report = Report::new(Direction::Write, version, listenart, format::model_field);
    let mut writer = RowWriter::new(list, &mut report);
    liste.write(&mut writer);
    writer.finish();
    let is_new_field = |d: &Diagnostic| {
        let field =
            d.element.as_deref().and_then(|element| list.find(element)).and_then(|def| {
                def.fields.iter().find(|field| Some(field.name) == d.field.as_deref())
            });
        field.is_some_and(|field| field.since == Some(version))
    };
    let (diagnostics, _) = report.finish();
    diagnostics
        .into_iter()
        .filter(|d| match d.code {
            DiagnosticCode::NotInVersion => true,
            DiagnosticCode::MissingRequiredField => is_new_field(d),
            _ => false,
        })
        .filter_map(|d| d.path)
        .collect()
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

    /// Unterscheidet im Dateinamen mehrere Dateien vom selben Tag und Ort: `Haren2`. Gezählt wird
    /// ab 1; eine 0 lehnt `write` ab.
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
        let mut writer = RowWriter::new(list_def(listenart), &mut report);
        liste.write(&mut writer);
        let text = writer.finish();
        // Gezählt wird ab 1; `Haren0` gibt es nach der Norm nicht.
        if self.sequence_number == Some(0) {
            report.push(
                Finding::new(DiagnosticCode::InvalidValue)
                    .place(Place::ROOT.field("sequence_number"))
                    .element("Dateiname")
                    .value("0")
                    .expected("1.."),
            );
        }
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
        match name {
            Some(name) if !failed => Ok(DsvFile { name, text, diagnostics }),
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
