//! Was `cargo xtask` aus dem Schema braucht. Kein Teil der Schnittstelle.

use std::string::String;
use std::vec::Vec;

use crate::diagnostic::{
    ArchiveProblem, Diagnostic, Direction, Loss, PackError, ReadError, Report, WriteError,
};
use crate::document::EditError;
use crate::file::{FileName, Replaced};
use crate::format::reader::Header;
use crate::format::{RowSource, RowWriter, header, model_field};
pub use crate::schema::Note;
use crate::schema::ergebnisliste::ErgebnisRow;
use crate::schema::vereinsmeldeliste::MeldungRow;
use crate::schema::wettkampfdefinitionsliste::DefinitionRow;
use crate::schema::{FieldDef, Format, Listenart, Occurrence, Version, codes, list_def};

/// Eine Zeile einer Code-Tabelle.
#[derive(Debug, Clone, Copy)]
pub struct CodeRow {
    /// Der Code, wie er in der Datei steht.
    pub code: &'static str,
    /// Name in JSON und TypeScript.
    pub json: &'static str,
    /// Klartext.
    pub label: &'static str,
    /// Gilt erst ab dieser Version.
    pub since: Option<Version>,
}

impl CodeRow {
    pub(crate) const fn new(code: &'static str, json: &'static str, label: &'static str) -> Self {
        Self { code, json, label, since: None }
    }

    pub(crate) const fn since(self, version: Version) -> Self {
        Self { since: Some(version), ..self }
    }
}

/// Tabelle eines Code-Typs, dazu abweichende Schreibweisen mit der Variante, für die sie
/// stehen.
pub trait CodeTable: ts_rs::TS {
    /// Die Codes in der Reihenfolge der Norm.
    const ROWS: &'static [CodeRow];
    /// Abweichende Schreibweise und ihr üblicher Code.
    const ALIASES: &'static [(&'static str, &'static str)];
}

/// Ein Code-Typ, fertig zum Ausgeben.
#[derive(Debug)]
pub struct Codes {
    /// Name des Typs.
    pub name: String,
    /// Doku-Kommentar.
    pub docs: String,
    /// Der Typ als Union.
    pub union: String,
    /// Die Codes in der Reihenfolge der Norm.
    pub rows: &'static [CodeRow],
    /// Abweichende Schreibweise und ihr üblicher Code.
    pub aliases: &'static [(&'static str, &'static str)],
}

fn table<T: CodeTable>() -> Codes {
    let config = ts_rs::Config::new();
    Codes {
        name: T::name(&config),
        docs: T::docs().unwrap_or_default(),
        union: T::inline(&config),
        rows: T::ROWS,
        aliases: T::ALIASES,
    }
}

/// Die Kennungen aller Fehler, die der Kern kennt, für den Typ `DsvErrorCode`.
///
/// Die `match`-Blöcke tun nichts. Sie lassen den Compiler melden, wenn eine Variante dazukommt,
/// die unten in der Liste fehlt.
#[must_use]
pub fn error_codes() -> Vec<&'static str> {
    const fn read(error: &ReadError) -> &'static str {
        match error {
            ReadError::Empty
            | ReadError::NotDsv
            | ReadError::InvalidEncoding { .. }
            | ReadError::UnsupportedVersion { .. }
            | ReadError::UnknownListenart { .. }
            | ReadError::WrongListenart { .. }
            | ReadError::TooLarge { .. }
            | ReadError::InvalidArchive { .. } => error.code(),
        }
    }
    const fn edit(error: &EditError) -> &'static str {
        match error {
            EditError::NoElement { .. }
            | EditError::UnknownField { .. }
            | EditError::ForbiddenCharacter { .. }
            | EditError::NotRepresentable { .. } => error.code(),
        }
    }
    let (found, field, line) = (String::new, String::new(), 1);
    let listenart = Listenart::Vereinsmeldeliste;
    std::vec![
        read(&ReadError::Empty),
        read(&ReadError::NotDsv),
        read(&ReadError::InvalidEncoding { line }),
        read(&ReadError::UnsupportedVersion { found: found() }),
        read(&ReadError::UnknownListenart { found: found() }),
        read(&ReadError::WrongListenart { expected: "", found: listenart }),
        read(&ReadError::TooLarge { limit: 0 }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::Damaged }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::Encrypted }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::Unsupported }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::Nested }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::WrongFileCount }),
        read(&ReadError::InvalidArchive { reason: ArchiveProblem::InvalidName }),
        WriteError { diagnostics: Vec::new() }.code(),
        PackError::NotDsv8.code(),
        edit(&EditError::NoElement { line }),
        edit(&EditError::UnknownField { line, field }),
        edit(&EditError::ForbiddenCharacter { line, character: ';' }),
        edit(&EditError::NotRepresentable { line }),
    ]
}

/// Alle öffentlichen Code-Typen.
#[must_use]
pub fn code_types() -> Vec<Codes> {
    std::vec![
        table::<codes::Bahnlaenge>(),
        table::<codes::Zeitmessung>(),
        table::<codes::Technik>(),
        table::<codes::Ausuebung>(),
        table::<codes::Wettkampfart>(),
        table::<codes::Geschlecht>(),
        table::<codes::Bestenliste>(),
        table::<codes::Nichtwertung>(),
        table::<codes::Enm>(),
        table::<codes::Kampfrichterposition>(),
        table::<codes::Kampfrichtergruppe>(),
        table::<codes::Meldegeldtyp>(),
        table::<codes::Nachweisbahn>(),
        table::<codes::Startklasse>(),
        table::<codes::StartklasseBrust>(),
        table::<codes::StartklasseLagen>(),
    ]
}

/// Codes, die es nur in der Datei gibt; im Modell stecken sie in `Wertungsklasse`.
#[must_use]
pub fn file_only_codes() -> Codes {
    table::<codes::Klassentyp>()
}

/// Alle Listenarten in der Reihenfolge der Norm.
pub const LISTENARTEN: [Listenart; 4] = Listenart::ALL;

/// Ein Element einer Listenart.
#[derive(Debug, Clone)]
pub struct ElementInfo {
    /// Name in der Datei.
    pub name: &'static str,
    /// Bedeutung.
    pub doc: &'static str,
    /// Seiten der Norm DSV8.
    pub spec: &'static str,
    /// Wie oft das Element mindestens vorkommt.
    pub min: u32,
    /// Wie oft höchstens; `None` heißt beliebig oft.
    pub max: Option<u32>,
    /// Gibt es erst ab dieser Version.
    pub since: Option<Version>,
    /// Felder in der vorgeschriebenen Reihenfolge.
    pub fields: Vec<FieldInfo>,
}

/// Ein Feld eines Elements.
#[derive(Debug, Clone)]
pub struct FieldInfo {
    /// Name des Felds.
    pub name: &'static str,
    /// Bedeutung.
    pub doc: &'static str,
    /// Datentyp.
    pub kind: &'static str,
    /// Ob das Feld ausgefüllt sein muss.
    pub required: bool,
    /// Schreibweise der Norm für „keine Angabe“.
    pub none: Option<&'static str>,
    /// Unterlassungswert.
    pub default: Option<&'static str>,
    /// Zulässiger Zahlenbereich, Grenzen eingeschlossen; auch der des Datentyps, falls er
    /// enger ist als die 32 Bit der Norm.
    pub range: Option<(u32, u32)>,
    /// Gibt es erst ab dieser Version.
    pub since: Option<Version>,
    /// Codes gelten beim Lesen auch in anderer Groß- und Kleinschreibung.
    pub any_case: bool,
    /// Abweichende Schreibweise, die mit Warnung gelesen wird, und ihr üblicher Code.
    pub alias: Option<(&'static str, &'static str)>,
    /// Form, die über den Datentyp hinausgeht, in Kurzschrift.
    pub format: Option<&'static str>,
    /// Name des Code-Typs, falls das Feld einen hat.
    pub code_type: Option<&'static str>,
    /// Codes, die in dieser Listenart in mindestens einer Version vorkommen dürfen.
    pub codes: Vec<CodeInfo>,
}

/// Ein Code eines Felds und was er je Version gilt; `None` heißt: gibt es dort nicht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeInfo {
    /// Der Code, wie er in der Datei steht.
    pub code: &'static str,
    /// Geltung in DSV7.
    pub dsv7: Option<Note>,
    /// Geltung in DSV8.
    pub dsv8: Option<Note>,
}

/// Die Elemente einer Listenart, ohne den Rahmen aus `FORMAT` und `DATEIENDE`.
#[must_use]
pub fn elements(listenart: Listenart) -> Vec<ElementInfo> {
    let elements = list_def(listenart).elements;
    elements.iter().map(|occurrence| element(occurrence, listenart)).collect()
}

fn element(occurrence: &Occurrence, listenart: Listenart) -> ElementInfo {
    let &Occurrence { def, min, max, since } = occurrence;
    let fields = def.fields.iter().map(|f| field(f, listenart)).collect();
    ElementInfo { name: def.name, doc: def.doc.trim(), spec: def.spec, min, max, since, fields }
}

fn field(def: &FieldDef, listenart: Listenart) -> FieldInfo {
    let mut codes: Vec<CodeInfo> = Vec::new();
    for allowed in def.codes {
        let code = allowed.code;
        let note = |version| {
            let mut matching = def.codes.iter().filter(|a| a.code == code);
            matching.find(|a| a.applies(version, listenart)).map(|a| a.note)
        };
        let info = CodeInfo { code, dsv7: note(Version::Dsv7), dsv8: note(Version::Dsv8) };
        if info.dsv8.or(info.dsv7).is_some() && !codes.contains(&info) {
            codes.push(info);
        }
    }
    FieldInfo {
        name: def.name,
        doc: def.doc.trim(),
        kind: def.kind,
        required: def.required,
        none: def.none,
        default: def.default,
        range: def.range.or(def.limit.map(|limit| (0, limit))),
        since: def.since,
        any_case: def.any_case,
        alias: def.alias,
        format: def.format.map(Format::expected),
        code_type: def.code_type,
        codes,
    }
}

/// Die Stelle eines Felds in seinem Element, ab 1.
#[must_use]
pub fn field_position(
    listenart: Listenart,
    version: Version,
    element: &str,
    field: &str,
) -> Option<usize> {
    let def = list_def(listenart).find(element)?;
    let mut fields = def.fields.iter().filter(|f| f.exists_in(version));
    fields.position(|f| f.name == field).map(|index| index + 1)
}

/// Was sich ohne Modell über eine Datei sagen lässt: die Prüfungen von Rahmen, Feldern und
/// Zeilen. So lassen sie sich auch ohne das Modell prüfen.
#[derive(Debug, Clone)]
pub struct RowCheck {
    /// Listenart der Datei.
    pub listenart: Listenart,
    /// Version der Datei.
    pub version: Version,
    /// Befunde nach Zeilen.
    pub diagnostics: Vec<Diagnostic>,
    /// Was nicht in die Zeilentypen passt.
    pub losses: Vec<Loss>,
    /// Die Zeilen neu geschrieben, oder warum das nicht geht.
    pub written: Result<String, Vec<Diagnostic>>,
}

/// Angaben für einen Dateinamen.
#[derive(Debug, Clone, Copy)]
pub struct NameParts<'a> {
    /// Listenart.
    pub listenart: Listenart,
    /// Version.
    pub version: Version,
    /// Tag des letzten Abschnitts.
    pub datum: Option<crate::Datum>,
    /// Ort der Veranstaltung.
    pub ort: &'a str,
    /// Verein, bei den beiden Vereinslisten.
    pub verein: Option<&'a str>,
    /// Unterscheidet mehrere Dateien vom selben Tag und Ort.
    pub sequence_number: Option<u32>,
}

/// Der Dateiname nach der Norm und die Elemente, deren Name darin ersetzt ist; `None`, wenn eine
/// Angabe fehlt.
#[must_use]
pub fn file_name(parts: NameParts<'_>) -> Option<(String, Vec<&'static str>)> {
    let NameParts { listenart, version, datum, ort, verein, sequence_number } = parts;
    // Ohne Ort oder Verein lehnt `write` ab; hier fehlt die ganze Liste.
    let club = matches!(listenart, Listenart::Vereinsmeldeliste | Listenart::Vereinsergebnisliste);
    if ort.trim().is_empty() || (club && verein.is_none_or(|name| name.trim().is_empty())) {
        return None;
    }
    let name = FileName { listenart, version, datum, ort, verein, kennzahl: None, sequence_number };
    let (name, replaced) = name.build()?;
    let element = |part: &Replaced| match part {
        Replaced::Ort => "VERANSTALTUNG",
        Replaced::Verein(_) => "VEREIN",
    };
    Some((name, replaced.iter().map(element).collect()))
}

/// Entpackt eine gepackte Datei: Name und Inhalt.
///
/// # Errors
///
/// Wie [`read`](fn@crate::read) bei gepackten Dateien.
pub fn unpack(data: &[u8]) -> Result<(String, Vec<u8>), ReadError> {
    let limit = 16 * 1024 * 1024;
    crate::file::archive::unpack(data, limit).map(|file| (file.name, file.content))
}

/// Eine Zeile einer beliebigen Liste.
#[allow(clippy::large_enum_variant, reason = "nur für Werkzeuge und Tests")]
enum AnyRow<'a> {
    Definition(DefinitionRow<'a>),
    Meldung(MeldungRow<'a>),
    Ergebnis(ErgebnisRow<'a>),
}

/// Liest eine Datei Zeile für Zeile und schreibt sie wieder.
///
/// # Errors
///
/// Wie [`read`](fn@crate::read).
pub fn check_rows(text: &str) -> Result<RowCheck, ReadError> {
    let Header { version, listenart } = header(text)?;
    let source = RowSource::new(text, listenart);
    let mut report = Report::new(Direction::Read, version, listenart, model_field);
    let mut rows = Vec::new();
    source.for_each(&mut report, |source, report| {
        rows.extend(source.read(report, |name, cells| match listenart {
            Listenart::Wettkampfdefinitionsliste => {
                DefinitionRow::read(name, cells).map(AnyRow::Definition)
            }
            Listenart::Vereinsmeldeliste => MeldungRow::read(name, cells).map(AnyRow::Meldung),
            Listenart::Vereinsergebnisliste | Listenart::Wettkampfergebnisliste => {
                ErgebnisRow::read(name, cells).map(AnyRow::Ergebnis)
            }
        }));
    });
    let (diagnostics, losses) = report.finish();

    let mut report = Report::new(Direction::Write, version, listenart, model_field);
    for loss in &losses {
        report.push_loss(loss);
    }
    let mut writer = RowWriter::new(list_def(listenart), &mut report);
    for row in &rows {
        match row {
            AnyRow::Definition(row) => row.write(&mut writer),
            AnyRow::Meldung(row) => row.write(&mut writer),
            AnyRow::Ergebnis(row) => row.write(&mut writer),
        }
    }
    let text = writer.finish();
    let failed = report.has_errors();
    let written = if failed { Err(report.finish().0) } else { Ok(text) };
    Ok(RowCheck { listenart, version, diagnostics, losses, written })
}
