//! JSON hinein, JSON heraus: die gemeinsame Grundlage beider Hüllen.
//!
//! Jede Funktion gibt einen JSON-Text zurück, entweder `{"ok": …}` oder
//! `{"error": {"code", "message", "diagnostics"}}`. Fachlogik gibt es hier keine. Aus den
//! Antworten macht der gemeinsame TypeScript-Code in `npm/shared` Objekte und Ausnahmen.

#![forbid(unsafe_code)]

mod explain;
mod json_path;

use std::collections::BTreeMap;

use dsv::{
    Change, Diagnostic, Document, EditError, Ergebnisliste, FieldEdit, Language, LineKind, Liste,
    Model, PackError, PackedFile, ReadError, ReadOptions, Reading, Severity, Vereinsmeldeliste,
    Version, Wettkampfdefinitionsliste, WriteError, WriteOptions,
};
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
            Some(Expect::Wettkampfdefinitionsliste) => {
                reading(options.read_as::<Wettkampfdefinitionsliste>(data), language)
            }
            Some(Expect::Vereinsmeldeliste) => {
                reading(options.read_as::<Vereinsmeldeliste>(data), language)
            }
            Some(Expect::Ergebnisliste) => {
                reading(options.read_as::<Ergebnisliste>(data), language)
            }
        }
    })
}

/// Prüft ein Modell. `options`: `{ version, language? }`.
#[must_use]
pub fn check(liste: &str, options: &str) -> String {
    respond(|| {
        let options: WriteInput = parse("options", options, Language::En)?;
        let language = options.language.into();
        let liste = model(liste, language)?;
        let diagnostics = dsv::check(&liste, options.version()?);
        Ok(ok(&Entry::list(&diagnostics, language)))
    })
}

/// Prüft ein Modell und schreibt es. `options`: `{ version, language?, sequenceNumber? }`.
#[must_use]
pub fn write(liste: &str, options: &str) -> String {
    respond(|| {
        let input: WriteInput = parse("options", options, Language::En)?;
        let language = input.language.into();
        let mut options = WriteOptions::new(input.version()?);
        if let Some(number) = input.sequence_number {
            options = options.sequence_number(number);
        }
        let liste = model(liste, language)?;
        let file = options.write(&liste).map_err(|error| Failure::write(&error, language))?;
        Ok(ok(&FileOutput {
            name: file.name(),
            text: file.text(),
            diagnostics: Entry::list(file.diagnostics(), language),
        }))
    })
}

/// Bereitet ein Modell für eine andere Version vor. `options`: `{ version, language? }`.
#[must_use]
pub fn convert(liste: &str, options: &str) -> String {
    respond(|| {
        let options: WriteInput = parse("options", options, Language::En)?;
        let liste = model(liste, options.language.into())?;
        let conversion = dsv::convert(liste, options.version()?);
        Ok(ok(&ConversionOutput { liste: conversion.liste, changes: conversion.changes }))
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

/// Zerlegt eine Datei, ohne sie zu deuten. Den Text selbst schickt die Antwort nicht zurück,
/// und Zeilen ohne Element zählt sie nicht auf: Beides hat die andere Seite schon.
#[must_use]
pub fn document(data: &[u8]) -> String {
    respond(|| {
        let document = Document::parse(data).map_err(|e| Failure::read(&e, Language::En))?;
        Ok(ok(&DocumentOutput::new(&document, None)))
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
enum Expect {
    Wettkampfdefinitionsliste,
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
struct ConversionOutput {
    liste: Liste,
    changes: Vec<Change>,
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
#[derive(Serialize)]
struct Failure {
    code: &'static str,
    message: String,
    diagnostics: Vec<Problem>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Problem {
    Finding(Entry),
    /// Die Eingabe hat nicht die Form des Modells.
    Input {
        code: &'static str,
        severity: Severity,
        #[serde(rename = "dataLost")]
        data_lost: bool,
        path: String,
        message: String,
    },
}

#[derive(Serialize)]
struct Failed<'a> {
    error: &'a Failure,
}

impl Failure {
    fn read(error: &ReadError, language: Language) -> Self {
        Self { code: error.code(), message: error.message(language), diagnostics: Vec::new() }
    }

    fn edit(error: &EditError) -> Self {
        Self { code: error.code(), message: error.to_string(), diagnostics: Vec::new() }
    }

    fn pack(error: PackError) -> Self {
        Self { code: error.code(), message: error.to_string(), diagnostics: Vec::new() }
    }

    fn write(error: &WriteError, language: Language) -> Self {
        let entries = Entry::list(error.diagnostics(), language);
        Self {
            code: error.code(),
            message: error.message(language),
            diagnostics: entries.into_iter().map(Problem::Finding).collect(),
        }
    }

    fn input(path: &str, message: &str) -> Self {
        Self {
            code: "invalid-input",
            message: format!("{path}: {message}"),
            diagnostics: vec![Problem::Input {
                code: "invalid-input",
                severity: Severity::Error,
                data_lost: false,
                path: path.to_owned(),
                message: message.to_owned(),
            }],
        }
    }
}

/// Liest ein Modell. Eine Liste, wo ein Objekt stehen muss, weist es ab.
fn model(json: &str, language: Language) -> Result<Liste, Failure> {
    let scan = json_path::scan(json);
    if let Some(path) = &scan.misplaced_list {
        let path = if path.is_empty() { "liste" } else { path };
        return Err(Failure::input(
            path,
            &explain("invalid type: sequence, expected struct ", path, language),
        ));
    }
    // Die Art entscheidet, welche Felder es geben darf.
    match scan.listenart {
        Some(b"Wettkampfdefinitionsliste") => {
            parse("liste", json, language).map(Liste::Wettkampfdefinitionsliste)
        }
        Some(b"Vereinsmeldeliste") => parse("liste", json, language).map(Liste::Vereinsmeldeliste),
        Some(b"Wettkampfergebnisliste" | b"Vereinsergebnisliste") => {
            parse("liste", json, language).map(Liste::Ergebnisliste)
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
        let path = json_path::path_of(json, &error);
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
    }

    /// Beide Pauschalen schreiben sich gleich. In JSON behalten sie ihre Bedeutung.
    #[test]
    fn pauschale_uebersteht_json_und_umwandlung() {
        let datei = include_bytes!("../../../test/fixtures/synth/bankverbindung-dsv7.dsv7");
        let gelesen = json(&read(datei, r#"{"expect":"Wettkampfdefinitionsliste"}"#));
        let liste = &gelesen["ok"]["liste"];
        assert_eq!(liste["listenart"], "Wettkampfdefinitionsliste");
        assert_eq!(liste["meldegelder"][0]["art"], "pauschale-je-meldung");
        let geschrieben = json(&write(&liste.to_string(), r#"{"version":7}"#));
        let text = geschrieben["ok"]["text"].as_str().unwrap();
        assert_eq!(json(&read(text.as_bytes(), "{}"))["ok"]["liste"], *liste);
        let abgelehnt = json(&write(&liste.to_string(), r#"{"version":8}"#));
        let befunde = abgelehnt["error"]["diagnostics"].as_array().unwrap();
        assert!(
            befunde
                .iter()
                .any(|b| { b["code"] == "not-in-version" && b["path"] == "meldegelder[0].art" })
        );

        let neu = json(&convert(&liste.to_string(), r#"{"version":8}"#));
        assert_eq!(neu["ok"]["liste"]["meldegelder"][0]["art"], "pauschale-je-verein");
        assert_eq!(
            neu["ok"]["changes"],
            json(
                r#"[{"kind":"meaning-changed","path":"meldegelder[0].art",
                "before":"pauschale-je-meldung","after":"pauschale-je-verein"},
                {"kind":"input-needed","path":"bankverbindung.kontoinhaber"}]"#
            )
        );
        let mut neu = neu["ok"]["liste"].clone();
        neu["bankverbindung"]["kontoinhaber"] = "SV Musterstadt".into();
        let geschrieben = json(&write(&neu.to_string(), r#"{"version":8}"#));
        let text = geschrieben["ok"]["text"].as_str().unwrap();
        assert_eq!(json(&read(text.as_bytes(), "{}"))["ok"]["liste"], neu);
    }

    #[test]
    fn unbekannte_listenart() {
        for liste in ["{}", r#"{"listenart":"Meldung"}"#] {
            let antwort = json(&write(liste, r#"{"version":8}"#));
            assert_eq!(antwort["error"]["diagnostics"][0]["path"], "listenart");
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
        assert_eq!(read(&gepackt, "{}"), read(DATEI, "{}"));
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

        let antwort = json(&document("\n\n(* x *)\n(* y".as_bytes()));
        assert_eq!(
            antwort["ok"],
            json(r#"{"fieldNames":{},"elements":[],"comments":[3],"malformedComments":[4]}"#)
        );
    }
}
