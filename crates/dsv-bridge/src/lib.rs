//! JSON hinein, JSON heraus: die gemeinsame Grundlage beider Hüllen.
//!
//! Jede Funktion gibt einen JSON-Text zurück, entweder `{"ok": …}` oder
//! `{"error": {"code", "message", "diagnostics"}}`. Fachlogik gibt es hier keine. Aus den
//! Antworten macht der gemeinsame TypeScript-Code in `npm/shared` Objekte und Ausnahmen.

#![forbid(unsafe_code)]

mod explain;
mod json_path;
mod repair;

use std::collections::BTreeMap;

use dsv::{
    Diagnostic, DiagnosticCode, Document, EditError, Ergebnisliste, FieldEdit, Language, LineKind,
    Liste, Model, PackError, PackedFile, ReadError, ReadOptions, Reading, Severity,
    Vereinsmeldeliste, Version, WriteError, WriteOptions,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use explain::explain;

/// Liest eine Datei. `options`: `{ expect?, language?, maxUnpackedBytes? }`.
#[must_use]
pub fn read(data: &[u8], options: &str) -> String {
    respond(|| {
        let ReadInput { expect, language, max_unpacked_bytes } =
            parse("options", options, Language::En)?;
        let language = language.into();
        let mut options = ReadOptions::new();
        if let Some(bytes) = max_unpacked_bytes {
            options = options.max_unpacked_bytes(bytes);
        }
        match expect {
            None => reading(options.read(data), language),
            Some(Expect::Vereinsmeldeliste) => {
                reading(options.read_as::<Vereinsmeldeliste>(data), language)
            }
            Some(Expect::Ergebnisliste) => {
                reading(options.read_as::<Ergebnisliste>(data), language)
            }
        }
    })
}

/// Holt die Datei aus einer gepackten. `options`: `{ language?, maxUnpackedBytes? }`.
#[must_use]
pub fn unpack(data: &[u8], options: &str) -> String {
    respond(|| {
        let input: UnpackInput = parse("options", options, Language::En)?;
        let file = input.options().unpack(data).map_err(|e| input.failure(&e))?;
        Ok(ok(&UnpackedOutput { name: file.name.as_deref(), text: &file.text }))
    })
}

/// Prüft ein Modell. `options`: `{ version, language?, broken? }`. `broken` nennt Stellen, die die
/// andere Seite schon beanstandet hat; dort steht `null`.
#[must_use]
pub fn check(liste: &str, options: &str) -> String {
    respond(|| {
        let options: WriteInput = parse("options", options, Language::En)?;
        let liste = model(liste, &options)?;
        let language = options.language.into();
        let diagnostics = dsv::check(&liste, options.version()?);
        Ok(ok(&Entry::list(&diagnostics, language)))
    })
}

/// Prüft ein Modell und schreibt es. `options`: `{ version, language?, sequenceNumber?, broken? }`.
#[must_use]
pub fn write(liste: &str, options: &str) -> String {
    respond(|| {
        let input: WriteInput = parse("options", options, Language::En)?;
        let language = input.language.into();
        let mut options = WriteOptions::new(input.version()?);
        if let Some(number) = input.sequence_number {
            options = options.sequence_number(number);
        }
        let liste = model(liste, &input)?;
        let file = options.write(&liste).map_err(|error| Failure::write(&error, language))?;
        Ok(ok(&FileOutput {
            name: file.name(),
            text: file.text(),
            diagnostics: Entry::list(file.diagnostics(), language),
        }))
    })
}

/// Packt eine geschriebene DSV8-Datei. Der Inhalt steht als Base64 in der Antwort, weil sie
/// JSON ist.
#[must_use]
pub fn pack(name: &str, text: &str) -> String {
    respond(|| {
        let PackedFile { name, bytes, .. } = PackedFile::new(name, text).map_err(Failure::pack)?;
        Ok(ok(&PackedOutput { name, base64: base64(&bytes) }))
    })
}

/// Zerlegt eine Datei, ohne sie zu deuten. Den Text selbst schickt die Antwort nur bei einer
/// gepackten zurück, und Zeilen ohne Element zählt sie nicht auf: Beides hat die andere Seite
/// sonst schon. `options`: `{ language?, maxUnpackedBytes? }`.
#[must_use]
pub fn document(data: &[u8], options: &str) -> String {
    respond(|| {
        let input: UnpackInput = parse("options", options, Language::En)?;
        let document = input.options().document(data).map_err(|e| input.failure(&e))?;
        let text = document.name().map(|_| document.as_str());
        Ok(ok(&DocumentOutput::new(&document, text)))
    })
}

/// Ändert Felder einer Datei. `edits`: `[{ line, field, value }]`. Die Antwort enthält auch
/// den neuen Text.
#[must_use]
pub fn document_set_fields(data: &[u8], edits: &str) -> String {
    respond(|| {
        let edits: Vec<EditInput> = parse("edits", edits, Language::En)?;
        let mut document = Document::parse(data).map_err(|e| Failure::read(&e, Language::En))?;
        document
            .set_fields(edits.into_iter().map(|e| FieldEdit::new(e.line, e.field, e.value)))
            .map_err(|error| Failure::edit(&error))?;
        Ok(ok(&DocumentOutput::new(&document, Some(document.as_str()))))
    })
}

fn reading<L: Model + Serialize>(
    result: Result<Reading<L>, ReadError>,
    language: Language,
) -> Result<String, Failure> {
    let reading = result.map_err(|error| Failure::read(&error, language))?;
    Ok(ok(&ReadOutput {
        version: reading.version.number(),
        has_errors: reading.has_errors(),
        complete: reading.is_complete(),
        name: reading.name,
        diagnostics: Entry::list(&reading.diagnostics, language),
        liste: reading.liste,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReadInput {
    expect: Option<Expect>,
    #[serde(default)]
    language: LanguageInput,
    max_unpacked_bytes: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UnpackInput {
    #[serde(default)]
    language: LanguageInput,
    max_unpacked_bytes: Option<usize>,
}

impl UnpackInput {
    fn options(&self) -> ReadOptions {
        let options = ReadOptions::new();
        self.max_unpacked_bytes.map_or(options, |bytes| options.max_unpacked_bytes(bytes))
    }

    fn failure(&self, error: &ReadError) -> Failure {
        Failure::read(error, self.language.into())
    }
}

#[derive(Deserialize)]
enum Expect {
    Vereinsmeldeliste,
    Ergebnisliste,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WriteInput {
    version: u8,
    #[serde(default)]
    language: LanguageInput,
    sequence_number: Option<u32>,
    #[serde(default)]
    broken: Vec<String>,
}

impl WriteInput {
    fn version(&self) -> Result<Version, Failure> {
        Version::from_number(self.version)
            .ok_or_else(|| Failure::input("options.version", "expected 7 or 8"))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditInput {
    line: u32,
    field: String,
    value: String,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum LanguageInput {
    De,
    #[default]
    En,
}

impl From<LanguageInput> for Language {
    fn from(language: LanguageInput) -> Self {
        match language {
            LanguageInput::De => Self::De,
            LanguageInput::En => Self::En,
        }
    }
}

#[derive(Serialize)]
struct Success<'a, T> {
    ok: &'a T,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadOutput<L> {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    version: u8,
    liste: L,
    diagnostics: Vec<Entry>,
    has_errors: bool,
    complete: bool,
}

#[derive(Serialize)]
struct FileOutput<'a> {
    name: &'a str,
    text: &'a str,
    diagnostics: Vec<Entry>,
}

#[derive(Serialize)]
struct UnpackedOutput<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    text: &'a str,
}

#[derive(Serialize)]
struct PackedOutput {
    name: String,
    base64: String,
}

/// Ein Befund mit seinem Text in der gewünschten Sprache.
#[derive(Serialize)]
struct Entry {
    #[serde(flatten)]
    diagnostic: Diagnostic,
    message: String,
}

impl Entry {
    fn list(diagnostics: &[Diagnostic], language: Language) -> Vec<Self> {
        diagnostics
            .iter()
            .map(|diagnostic| Self {
                diagnostic: diagnostic.clone(),
                message: diagnostic.message(language),
            })
            .collect()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DocumentOutput<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    listenart: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<&'a str>,
    /// Zu jedem Elementnamen der Datei die Namen seiner Felder, soweit bekannt.
    field_names: BTreeMap<&'a str, Vec<&'static str>>,
    elements: Vec<ElementOutput<'a>>,
    /// Nummern der Kommentarzeilen, die eindeutig sind, und der übrigen.
    comments: Vec<u32>,
    malformed_comments: Vec<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ElementOutput<'a> {
    line: u32,
    name: &'a str,
    fields: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    comment: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    leading_comment: Option<&'a str>,
}

impl<'a> DocumentOutput<'a> {
    fn new(document: &'a Document, text: Option<&'a str>) -> Self {
        let mut output = Self {
            name: document.name(),
            text,
            listenart: document.listenart(),
            version: document.version(),
            field_names: BTreeMap::new(),
            elements: Vec::new(),
            comments: Vec::new(),
            malformed_comments: Vec::new(),
        };
        for line in document.lines() {
            match line.kind {
                LineKind::Element(element) => {
                    output
                        .field_names
                        .entry(element.name())
                        .or_insert_with(|| element.field_names().collect());
                    output.elements.push(ElementOutput {
                        line: line.number,
                        name: element.name(),
                        fields: element.fields().collect(),
                        comment: element.comment(),
                        leading_comment: element.leading_comment(),
                    });
                }
                LineKind::Comment => output.comments.push(line.number),
                LineKind::MalformedComment => output.malformed_comments.push(line.number),
                // Was keinen Eintrag hat, gilt auf der anderen Seite als leer.
                _ => {}
            }
        }
        output.field_names.retain(|_, names| !names.is_empty());
        output
    }
}

/// Warum ein Aufruf scheiterte; wird im gemeinsamen TypeScript-Code zum `DsvError`.
#[derive(Serialize, Default)]
struct Failure {
    code: &'static str,
    message: String,
    diagnostics: Vec<Problem>,
    /// Zeile der Datei, Wert und Erwartung, wie bei einem Befund.
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected: Option<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Problem {
    Finding(Entry),
    /// Die Eingabe hat nicht die Form des Modells.
    #[serde(rename_all = "camelCase")]
    Input {
        code: &'static str,
        severity: &'static str,
        data_lost: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        message: String,
    },
}

#[derive(Serialize)]
struct Failed<'a> {
    error: &'a Failure,
}

impl Failure {
    fn read(error: &ReadError, language: Language) -> Self {
        let (line, value, expected) = match error {
            ReadError::InvalidEncoding { line } => (Some(*line), None, None),
            ReadError::UnsupportedVersion { found } => {
                (None, Some(found.clone()), Some("7, 8".to_owned()))
            }
            ReadError::UnknownListenart { found } => (None, Some(found.clone()), None),
            ReadError::WrongListenart { expected, found } => {
                (None, Some(found.to_string()), Some((*expected).to_owned()))
            }
            ReadError::TooLarge { limit } => (None, None, Some(format!("0..{limit}"))),
            _ => (None, None, None),
        };
        let (code, message) = (error.code(), error.message(language));
        Self { code, message, line, value, expected, ..Self::default() }
    }

    fn edit(error: &EditError) -> Self {
        Self { code: error.code(), message: error.to_string(), ..Self::default() }
    }

    fn pack(error: PackError) -> Self {
        Self { code: error.code(), message: error.to_string(), ..Self::default() }
    }

    fn write(error: &WriteError, language: Language) -> Self {
        let entries = Entry::list(error.diagnostics(), language);
        Self {
            code: error.code(),
            message: error.message(language),
            diagnostics: entries.into_iter().map(Problem::Finding).collect(),
            ..Self::default()
        }
    }

    fn input(path: &str, message: &str) -> Self {
        Self {
            code: "invalid-input",
            message: format!("{path}: {message}"),
            diagnostics: vec![Problem::input(path.to_owned(), message.to_owned())],
            ..Self::default()
        }
    }
}

impl Problem {
    const fn input(path: String, message: String) -> Self {
        Self::Input {
            code: "invalid-input",
            severity: "error",
            data_lost: false,
            path: Some(path),
            message,
        }
    }
}

/// Liest ein Modell.
fn model(json: &str, options: &WriteInput) -> Result<Liste, Failure> {
    let language = options.language.into();
    if json.starts_with('[') {
        let message = explain("invalid type: sequence, expected struct ", "liste", language);
        return Err(Failure::input("liste", &message));
    }
    // Zuerst nur die Art: Sie entscheidet, welche Felder es geben darf.
    let Head { listenart } = parse("liste", json, language)?;
    match listenart.as_deref() {
        Some("Vereinsmeldeliste") => sound(json, options, Liste::Vereinsmeldeliste),
        Some("Wettkampfergebnisliste" | "Vereinsergebnisliste") => {
            sound(json, options, Liste::Ergebnisliste)
        }
        _ => Err(Failure::input(
            "listenart",
            match language {
                Language::De => "Erwartet ist der Name einer Liste, etwa Vereinsmeldeliste",
                _ => "expected the name of a list such as Vereinsmeldeliste",
            },
        )),
    }
}

/// Liest eine Liste. Hat sie nicht die richtige Form, nennt der Fehler alle Stellen und dazu, was
/// an den übrigen Angaben falsch ist.
fn sound<L: Model + DeserializeOwned>(
    json: &str,
    options: &WriteInput,
    wrap: fn(L) -> Liste,
) -> Result<Liste, Failure> {
    let language = options.language.into();
    let version = options.version()?;
    let mut repaired = repair::read::<L>(json, options.broken.clone(), language);
    if repaired.is_sound()
        && let Some(liste) = repaired.model.take()
    {
        return Ok(wrap(liste));
    }
    let mut diagnostics = Vec::new();
    for problem in &repaired.problems {
        diagnostics.push(Problem::input(problem.path.clone(), problem.message.clone()));
    }
    let findings = repaired.model.as_ref().map(|liste| dsv::check(liste, version));
    let findings: Vec<_> = findings
        .into_iter()
        .flatten()
        .filter(|d| {
            let path = d.path.as_deref();
            is_local(d) && path.is_some_and(|path| !repaired.touches(path))
        })
        .collect();
    let room = repair::LIMIT.saturating_sub(diagnostics.len());
    let more = repaired.more || findings.len() > room;
    let findings = findings.get(..findings.len().min(room)).unwrap_or_default();
    diagnostics.extend(Entry::list(findings, language).into_iter().map(Problem::Finding));
    if more {
        diagnostics.push(Problem::Input {
            code: "too-many-diagnostics",
            severity: "warning",
            data_lost: false,
            path: None,
            message: match language {
                Language::De => "Weitere Fehler sind nicht aufgeführt",
                _ => "more errors are not listed",
            }
            .to_owned(),
        });
    }
    // Den Satz bildet die andere Seite, sie kennt auch ihre eigenen Stellen.
    let message = repaired.problems.first().map(|problem| problem.message.clone());
    Err(Failure {
        code: "invalid-input",
        message: message.unwrap_or_default(),
        diagnostics,
        ..Failure::default()
    })
}

/// Ob ein Fehler nur an seinem Feld liegt. Alles andere, etwa ein Verweis ins Leere, könnte auch von
/// einem Ersatzwert an anderer Stelle herrühren.
fn is_local(diagnostic: &Diagnostic) -> bool {
    diagnostic.severity == Severity::Error
        && matches!(
            diagnostic.code,
            DiagnosticCode::MissingRequiredField
                | DiagnosticCode::InvalidValue
                | DiagnosticCode::UnknownCode
                | DiagnosticCode::NotInVersion
                | DiagnosticCode::ImplausibleValue
                | DiagnosticCode::ForbiddenCharacter
        )
}

/// Was ein Modell über sich selbst sagt; alles andere bleibt hier außer Acht.
#[derive(Deserialize)]
struct Head {
    listenart: Option<String>,
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        // Drei Bytes ergeben vier Zeichen zu je sechs Bit; fehlende Bytes ein `=`.
        let bits = (0..3).fold(0, |bits, i| bits << 8 | chunk.get(i).copied().map_or(0, u32::from));
        for position in 0..4 {
            let index = (bits >> (18 - 6 * position)) & 63;
            let digit = ALPHABET.get(index as usize).copied().map_or('=', char::from);
            out.push(if position > chunk.len() { '=' } else { digit });
        }
    }
    out
}

/// Liest eine Eingabe; ein Fehler nennt die Stelle, etwa `personen[3].jahrgang`.
fn parse<'de, T: Deserialize<'de>>(
    name: &str,
    json: &'de str,
    language: Language,
) -> Result<T, Failure> {
    serde_json::from_str(json).map_err(|error| {
        let path = json_path::path_of(json, &error).to_string();
        let path = if path.is_empty() { name } else { &path };
        // Zeile und Spalte des JSON-Texts sagen dem Nutzer nichts.
        let message = error.to_string();
        let message = message.split(" at line ").next().unwrap_or_default();
        let field = path.rsplit('.').next().unwrap_or(path);
        Failure::input(path, &explain(message, field, language))
    })
}

fn ok<T: Serialize>(value: &T) -> String {
    encode(&Success { ok: value })
}

fn respond(call: impl FnOnce() -> Result<String, Failure>) -> String {
    call().unwrap_or_else(|error| encode(&Failed { error: &error }))
}

/// Die Typen hier haben nur Text als Schlüssel, deshalb kann das nicht scheitern.
fn encode<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| {
        r#"{"error":{"code":"internal","message":"serialization failed","diagnostics":[]}}"#.into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATEI: &[u8] = include_bytes!("../../../test/fixtures/synth/vereinsergebnis.dsv8");

    fn json(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn lesen_und_schreiben() {
        let gelesen = json(&read(DATEI, r#"{"expect":"Ergebnisliste"}"#));
        assert_eq!(gelesen["ok"]["version"], 8);
        assert_eq!(gelesen["ok"]["complete"], true);
        let liste = gelesen["ok"]["liste"].to_string();
        let geschrieben = json(&write(&liste, r#"{"version":8}"#));
        assert_eq!(geschrieben["ok"]["name"], "2026-03-16-Musterst-SVMusterstadt-Pr.DSV8");
        let wieder = json(&read(geschrieben["ok"]["text"].as_str().unwrap().as_bytes(), "{}"));
        assert_eq!(wieder["ok"]["liste"], gelesen["ok"]["liste"]);
    }

    #[test]
    fn fehler_nennen_die_stelle() {
        let mut gelesen = json(&read(DATEI, "{}"));
        gelesen["ok"]["liste"]["personen"][1]["jahrgang"] = "2012".into();
        let antwort = json(&write(&gelesen["ok"]["liste"].to_string(), r#"{"version":8}"#));
        assert_eq!(antwort["error"]["code"], "invalid-input");
        assert_eq!(antwort["error"]["diagnostics"][0]["path"], "personen[1].jahrgang");

        let mut gelesen = json(&read(DATEI, "{}"));
        gelesen["ok"]["liste"]["erzeuger"] = serde_json::json!(["a", "b", "c"]);
        let antwort = json(&write(&gelesen["ok"]["liste"].to_string(), r#"{"version":8}"#));
        assert_eq!(antwort["error"]["diagnostics"][0]["path"], "erzeuger");

        let antwort = json(&read(b"", r#"{"language":"de"}"#));
        assert_eq!(antwort["error"]["message"], "Die Datei ist leer.");
        assert_eq!(json(&write("{}", r#"{"version":6}"#))["error"]["code"], "invalid-input");
        let error = &json(&read(b"FORMAT:Vereinsmeldeliste;6;", "{}"))["error"];
        assert_eq!((&error["value"], &error["expected"]), (&"6".into(), &"7, 8".into()));
        assert_eq!(json(&read(b"a\n\xff", "{}"))["error"]["line"], 2);
    }

    /// Die Pfade der Befunde, mit denen `write` ablehnt.
    fn stellen(liste: &serde_json::Value, options: &str) -> Vec<String> {
        let antwort = json(&write(&liste.to_string(), options));
        let befunde = antwort["error"]["diagnostics"].as_array().cloned().unwrap_or_default();
        befunde.iter().map(|d| d["path"].as_str().unwrap_or("-").to_owned()).collect()
    }

    #[test]
    fn nennt_alle_formfehler_auf_einmal() {
        const MELDUNG: &[u8] = include_bytes!("../../../test/fixtures/synth/vereinsmeldung.dsv8");
        let mut liste = json(&read(MELDUNG, "{}"))["ok"]["liste"].clone();
        liste["verein"]["kennzahl"] = "12".into();
        liste["erzeuger"] = serde_json::json!(["a"]);
        liste["veranstaltung"].as_object_mut().unwrap().remove("ort");
        liste["abschnitte"][0]["datum"] = "10.01.2027".into();
        liste["wettkaempfe"][0]["technik"] = "rueken".into();
        liste["wettkaempfe"][0]["a.b"] = 1.into();
        liste["personen"][0]["id"] = "1".into();
        liste["personen"][0]["dsvId"] = 12.into();
        liste["personen"][1]["jahrgang"] = 1850.into();
        liste["staffeln"][0]["klasse"] = serde_json::json!({ "typ": "jahrgang", "von": "2010" });
        let erwartet = [
            "erzeuger",
            "veranstaltung",
            "abschnitte[0].datum",
            "wettkaempfe[0].technik",
            "wettkaempfe[0].a.b",
            "verein.kennzahl",
            "personen[0].id",
            "staffeln[0].klasse",
            // Fachliche Fehler der übrigen Angaben.
            "personen[0].dsvId",
            "personen[1].jahrgang",
        ];
        let mut gefunden = stellen(&liste, r#"{"version":8}"#);
        gefunden.sort();
        let mut erwartet = erwartet.map(str::to_owned);
        erwartet.sort();
        assert_eq!(gefunden, erwartet);

        // Was die andere Seite schon beanstandet hat, steht dort als `null` und zählt nicht noch
        // einmal.
        let mut liste = json(&read(MELDUNG, "{}"))["ok"]["liste"].clone();
        liste["personen"][0]["id"] = serde_json::Value::Null;
        liste["personen"][1]["jahrgang"] = 1850.into();
        let options = r#"{"version":8,"broken":["personen[0].id"]}"#;
        assert_eq!(stellen(&liste, options), ["personen[1].jahrgang"]);
    }

    #[test]
    fn nennt_hoechstens_fuenfzig() {
        let mut liste = json(&read(DATEI, "{}"))["ok"]["liste"].clone();
        let person = liste["personen"][0].clone();
        let mut kaputt = person;
        kaputt["name"] = 5.into();
        liste["personen"] = vec![kaputt; 80].into();
        let stellen = stellen(&liste, r#"{"version":8}"#);
        assert_eq!(stellen.len(), repair::LIMIT + 1);
        assert_eq!(stellen.last().unwrap(), "-");
    }

    /// Setzt an jede Stelle eines Modells jede Art von Wert. Ein zweiter Fehler am Ende bleibt immer
    /// zu sehen, was auch davor steht.
    #[test]
    fn kein_kaputtes_feld_verdeckt_ein_anderes() {
        fn pfade(value: &serde_json::Value, pfad: &str, alle: &mut Vec<String>) {
            alle.push(pfad.to_owned());
            match value {
                serde_json::Value::Object(fields) => {
                    for (name, value) in fields {
                        pfade(value, &format!("{pfad}/{name}"), alle);
                    }
                }
                serde_json::Value::Array(items) => {
                    for (index, value) in items.iter().enumerate() {
                        pfade(value, &format!("{pfad}/{index}"), alle);
                    }
                }
                _ => {}
            }
        }
        const MELDUNG: &[u8] = include_bytes!("../../../test/fixtures/synth/vereinsmeldung.dsv8");
        for (datei, zuletzt) in [(MELDUNG, "verein"), (DATEI, "vereine[0]")] {
            let gut = json(&read(datei, "{}"))["ok"]["liste"].clone();
            let mut alle = Vec::new();
            pfade(&gut, "", &mut alle);
            assert!(alle.len() > 100, "{}", alle.len());
            for pfad in alle.iter().filter(|p| !p.is_empty() && *p != "/listenart") {
                for wert in ["{}", "[]", "[[]]", "-1", "1.5", "true", "null", "\"\"", "{\"x\":1}"] {
                    let mut liste = gut.clone();
                    let verein = if zuletzt == "verein" { "/verein" } else { "/vereine/0" };
                    if pfad.starts_with(&verein[..7]) {
                        continue;
                    }
                    *liste.pointer_mut(pfad).unwrap() = json(wert);
                    liste.pointer_mut(verein).unwrap()["name"] = 5.into();
                    let gefunden = stellen(&liste, r#"{"version":8}"#);
                    let name = format!("{zuletzt}.name");
                    assert!(gefunden.contains(&name), "{pfad} {wert}: {gefunden:?}");
                }
            }
        }
    }

    #[test]
    fn packen_und_wieder_lesen() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"M", "TQ=="),
            (b"Ma", "TWE="),
            (b"Man", "TWFu"),
            (b"\xff\xfe", "//4="),
        ] {
            assert_eq!(base64(bytes), text);
        }
        let text = std::str::from_utf8(DATEI).unwrap();
        let antwort = json(&pack("a.DSV8", text));
        assert_eq!(antwort["ok"]["name"], "a.DSV8z");
        assert_eq!(json(&pack("a.DSV7", text))["error"]["code"], "not-packable");
        let gepackt = PackedFile::new("a.DSV8", text).unwrap().bytes;
        let mut gelesen = json(&read(&gepackt, "{}"));
        let ohne_namen = gelesen["ok"].as_object_mut().unwrap();
        assert_eq!(ohne_namen.remove("name"), Some("a.DSV8".into()));
        assert_eq!(gelesen, json(&read(DATEI, "{}")));
        let entpackt = serde_json::json!({ "ok": { "name": "a.DSV8", "text": text } });
        assert_eq!(json(&unpack(&gepackt, "{}")), entpackt);
        assert_eq!(json(&unpack(DATEI, "{}")), serde_json::json!({ "ok": { "text": text } }));
        let dokument = json(&document(&gepackt, "{}"));
        assert_eq!(
            (&dokument["ok"]["name"], &dokument["ok"]["text"]),
            (&"a.DSV8".into(), &text.into())
        );
        let antwort = json(&read(&gepackt, r#"{"maxUnpackedBytes":10}"#));
        assert_eq!(antwort["error"]["code"], "too-large");
    }

    #[test]
    fn meldung_an_ihrer_listenart_erkannt() {
        let datei = include_bytes!("../../../test/fixtures/synth/vereinsmeldung.dsv8");
        let gelesen = json(&read(datei, r#"{"expect":"Vereinsmeldeliste"}"#));
        let mut liste = gelesen["ok"]["liste"].clone();
        assert_eq!(liste["listenart"], "Vereinsmeldeliste");
        let geschrieben = json(&write(&liste.to_string(), r#"{"version":8}"#));
        assert!(geschrieben["ok"]["name"].is_string(), "{geschrieben}");
        liste["listenart"] = "Meldung".into();
        let antwort = json(&write(&liste.to_string(), r#"{"version":8}"#));
        assert_eq!(antwort["error"]["diagnostics"][0]["path"], "listenart");
    }

    #[test]
    fn dokument_aendern() {
        let edits = r#"[{"line":2,"field":"software","value":"x"}]"#;
        let antwort = json(&document_set_fields(DATEI, edits));
        assert_eq!(antwort["ok"]["elements"][1]["fields"][0], "x");
        assert_eq!(antwort["ok"]["listenart"], "Vereinsergebnisliste");
        assert_eq!(antwort["ok"]["fieldNames"]["ERZEUGER"][0], "software");
        assert!(antwort["ok"]["text"].as_str().unwrap().contains("ERZEUGER:x;"));

        let antwort = json(&document("\n\n(* x *)\n(* y".as_bytes(), "{}"));
        assert_eq!(
            antwort["ok"],
            json(r#"{"fieldNames":{},"elements":[],"comments":[3],"malformedComments":[4]}"#)
        );
    }
}
