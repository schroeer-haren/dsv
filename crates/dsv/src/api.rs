//! Die öffentlichen Funktionen zum Lesen, Prüfen und Schreiben.

// `sealed::Sealed` ist außerhalb des Crates nicht benennbar und darf interne Typen nennen.
#![allow(private_interfaces)]

use alloc::{string::String, vec::Vec};

use crate::check as rules;
use crate::convert::{self, Changes};
use crate::diagnostic::{
    Diagnostic, DiagnosticCode, Direction, Finding, Loss, ReadError, Report, Severity, WriteError,
};
use crate::document::lexer;
use crate::file::{DsvFile, FileName, NameError};
use crate::format::{self, RowSource, RowWriter};
use crate::model::ergebnisliste::Ergebnisart;
use crate::model::{Ergebnisliste, Wettkampfdefinitionsliste};
use crate::schema::{Listenart, Version, list_def};

/// Eine gelesene Datei: das Modell und was beim Lesen auffiel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reading<L = Liste> {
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

/// Eine Liste beliebiger Art. Die Vereinsmeldeliste kommt mit Paket 5.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[allow(clippy::large_enum_variant, reason = "je Datei gibt es genau eine")]
#[non_exhaustive]
pub enum Liste {
    /// Ausschreibung.
    Wettkampfdefinitionsliste(Wettkampfdefinitionsliste),
    /// Protokoll oder Vereinsergebnisliste.
    Ergebnisliste(Ergebnisliste),
}

/// Führt denselben Ausdruck für jede Liste aus.
macro_rules! jede {
    ($self:expr, $liste:ident => $body:expr) => {
        match $self {
            Liste::Wettkampfdefinitionsliste($liste) => $body,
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
            sequence_number: None,
        }
    }

    fn convert(&mut self, version: Version, changes: &mut Changes) {
        convert::wettkampfdefinitionsliste(self, version, changes);
    }
}

impl sealed::Sealed for Liste {
    const NAME: &'static str = "Liste";

    fn read(source: &RowSource<'_>, listenart: Listenart, report: &mut Report) -> Option<Self> {
        match listenart {
            Listenart::Wettkampfdefinitionsliste => {
                <Wettkampfdefinitionsliste as sealed::Sealed>::read(source, listenart, report)
                    .map(Self::Wettkampfdefinitionsliste)
            }
            Listenart::Vereinsmeldeliste => None,
            Listenart::Wettkampfergebnisliste | Listenart::Vereinsergebnisliste => {
                <Ergebnisliste as sealed::Sealed>::read(source, listenart, report)
                    .map(Self::Ergebnisliste)
            }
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

/// Liest eine DSV-Datei beliebiger Art.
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
    let text = lexer::decode(data.as_ref())?;
    let header = format::header(text)?;
    let (version, listenart) = (header.version, header.listenart);
    let source = RowSource::new(text, listenart)?;

    let mut report = Report::new(Direction::Read, version, listenart, format::model_field);
    let mut liste = L::read(&source, listenart, &mut report).ok_or(match listenart {
        Listenart::Vereinsmeldeliste => ReadError::NotYetSupported { found: listenart },
        _ => ReadError::WrongListenart { expected: L::NAME, found: listenart },
    })?;
    liste.check(&mut report);
    let (diagnostics, losses) = report.finish();
    liste.set_losses(losses);
    Ok(Reading { version, liste, diagnostics })
}

/// Die Stellen, an denen ein Modell nicht zu dieser Version passt: Werte und Angaben, die sie
/// nicht kennt, und Pflichtfelder, die es erst mit ihr gibt.
pub(crate) fn not_in_version<L: Model>(liste: &L, version: Version) -> Vec<String> {
    let listenart = liste.listenart();
    let Some(list) = list_def(listenart) else { return Vec::new() };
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
        let name = name.build();
        if let Err(missing) = name {
            // Fehlt die Angabe ganz, ist das schon gemeldet. Hier geht es um einen Ort
            // oder Verein, von dem im Dateinamen kein Zeichen übrig bliebe.
            if !report.has_errors() {
                let (element, field) = match missing {
                    NameError::Datum => ("ABSCHNITT", "abschnittsdatum"),
                    NameError::Ort => ("VERANSTALTUNG", "veranstaltungsort"),
                    NameError::Verein => ("VEREIN", "vereinsbezeichnung"),
                };
                report.push(
                    Finding::new(DiagnosticCode::InvalidValue)
                        .element(element)
                        .field(field)
                        .expected("A-Z, a-z, 0-9"),
                );
            }
        }
        let failed = report.has_errors();
        let (diagnostics, _) = report.finish();
        match (name, text) {
            (Ok(name), Some(text)) if !failed => Ok(DsvFile { name, text, diagnostics }),
            _ => Err(WriteError { diagnostics }),
        }
    }
}
