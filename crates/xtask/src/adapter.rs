//! Bedient ein Prüfprogramm, das von außen Regeln der Norm auf die Bibliothek anwendet.
//!
//! Je Zeile eine Anfrage `{"id": 1, "methode": "lesen", "daten": {…}}` und eine Antwort
//! `{"id": 1, "ergebnis": {…}}` oder `{"id": 1, "fehler": "…"}`. Ein Satz ist
//! `{"element": "…", "felder": ["…"]}`. Was die Bibliothek noch nicht kann, beantwortet der
//! Adapter mit `nichtDarstellbar`; das Prüfprogramm zählt es dann nicht als bestanden.

// Der Index in ein JSON-Objekt liefert bei einem fehlenden Schlüssel `null`.
#![allow(clippy::indexing_slicing)]

use std::error::Error;
use std::fmt::Write as _;
use std::io::{BufRead, Write};

use dsv::tooling::{self, NameParts, check_rows, field_position};
use dsv::{Diagnostic, Document, Language, Listenart, PackedFile, ReadError, Severity, Version};
use serde_json::{Value, json};

/// Beantwortet Anfragen, bis die Eingabe endet.
pub fn run(input: impl BufRead, mut output: impl Write) -> Result<(), Box<dyn Error>> {
    for line in input.lines() {
        let request: Value = serde_json::from_str(&line?)?;
        let id = &request["id"];
        let response = match answer(&request) {
            Ok(result) => json!({ "id": id, "ergebnis": result }),
            Err(error) => json!({ "id": id, "fehler": error }),
        };
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(())
}

fn answer(request: &Value) -> Result<Value, String> {
    let data = &request["daten"];
    match request["methode"].as_str().unwrap_or_default() {
        "info" => Ok(json!({ "name": "dsv-schwimmen", "version": env!("CARGO_PKG_VERSION") })),
        "lesen" => Ok(read(text(data, "text")?)),
        // `bauen` meint die Eingabe als Objekt. Das ist hier dasselbe Modell wie beim Lesen.
        "schreiben" | "bauen" => write(data),
        "rundlauf" => {
            let document = Document::parse(text(data, "text")?).map_err(|e| e.to_string())?;
            Ok(json!({ "text": document.as_str() }))
        }
        "dateiname" => file_name(data),
        "packen" => Ok(pack(text(data, "name")?, text(data, "text")?)),
        "entpacken" => unpack(text(data, "hex")?),
        other => {
            Ok(json!({ "nichtDarstellbar": format!("{other} kommt in einem späteren Paket") }))
        }
    }
}

fn text<'a>(data: &'a Value, name: &str) -> Result<&'a str, String> {
    data[name].as_str().ok_or_else(|| format!("{name} fehlt"))
}

fn file_name(data: &Value) -> Result<Value, String> {
    let listenart = match text(data, "liste")? {
        "WDL" => Listenart::Wettkampfdefinitionsliste,
        "VML" => Listenart::Vereinsmeldeliste,
        "VEL" => Listenart::Vereinsergebnisliste,
        "WEL" => Listenart::Wettkampfergebnisliste,
        other => return Err(format!("{other} ist keine Liste")),
    };
    let number = data["version"].as_u64().and_then(|number| number.try_into().ok());
    let version = number.and_then(Version::from_number).ok_or("version fehlt")?;
    // Aus TT.MM.JJJJ wird JJJJ-MM-TT.
    let mut day: Vec<_> = text(data, "letzterAbschnitt")?.split('.').collect();
    day.reverse();
    let name = tooling::file_name(NameParts {
        listenart,
        version,
        datum: day.join("-").parse().ok(),
        ort: data["ort"].as_str().unwrap_or_default(),
        verein: data["verein"].as_str(),
        sequence_number: data["laufendeNummer"].as_u64().and_then(|n| n.try_into().ok()),
    });
    let rejected = |why: &str| json!({ "abgelehnt": [{ "stufe": "fehler", "code": why }] });
    let Some(name) = name else { return Ok(rejected("invalid-value")) };
    Ok(match data["gepackt"].as_bool() {
        Some(true) if version == Version::Dsv8 => json!({ "name": format!("{name}z") }),
        Some(true) => rejected("not-packable"),
        _ => json!({ "name": name }),
    })
}

fn pack(name: &str, text: &str) -> Value {
    match PackedFile::new(name, text) {
        Ok(file) => {
            let hex: String = file.bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            json!({ "hex": hex })
        }
        Err(error) => json!({
            "abgelehnt": [{
                "stufe": "fehler",
                "code": error.code(),
                "text": error.message(Language::De),
            }],
        }),
    }
}

fn unpack(hex: &str) -> Result<Value, String> {
    let digits: Vec<u8> = hex
        .chars()
        .map(|digit| digit.to_digit(16).and_then(|digit| digit.try_into().ok()))
        .collect::<Option<_>>()
        .ok_or("hex ist ungültig")?;
    let bytes: Vec<u8> = digits.chunks(2).map(|pair| pair[0] << 4 | pair[1]).collect();
    Ok(match tooling::unpack(&bytes) {
        Ok((name, content)) => match String::from_utf8(content) {
            Ok(text) => json!({ "name": name, "text": text }),
            Err(_) => json!({ "abgelehnt": [failure(&ReadError::InvalidEncoding { line: 1 })] }),
        },
        Err(error) => json!({ "abgelehnt": [failure(&error)] }),
    })
}

fn read(text: &str) -> Value {
    let (findings, meaning) = match dsv::read(text) {
        Ok(reading) => {
            let list = reading.liste.listenart();
            let findings = reading
                .diagnostics
                .iter()
                .map(|d| finding(d, list, reading.version, "read"))
                .collect();
            (findings, json!(reading.liste))
        }
        // Ohne Modell bleiben die Prüfungen der Zeilen. Was die Datei bedeutet, sagt dann ihre
        // kanonische Fassung, in der auch die Unterlassungswerte stehen.
        Err(ReadError::NotYetSupported { .. }) => match check_rows(text) {
            Ok(rows) => {
                let findings = rows
                    .diagnostics
                    .iter()
                    .map(|d| finding(d, rows.listenart, rows.version, "read"))
                    .collect();
                (findings, json!(rows.written.ok()))
            }
            Err(error) => (vec![failure(&error)], Value::Null),
        },
        Err(error) => (vec![failure(&error)], Value::Null),
    };
    let rows: Vec<Value> = Document::parse(text)
        .iter()
        .flat_map(Document::elements)
        .map(|e| json!({ "element": e.name(), "felder": e.fields().collect::<Vec<_>>() }))
        .collect();
    json!({ "befunde": findings, "saetze": rows, "deutung": meaning })
}

/// Baut aus den Sätzen eine Datei, liest sie und schreibt das Modell. Was nicht ins Modell
/// passt, steht unter `losses`; `write` lehnt es dann ab.
fn write(data: &Value) -> Result<Value, String> {
    let mut source = String::new();
    for row in data["saetze"].as_array().ok_or("saetze fehlt")? {
        source.push_str(text(row, "element")?);
        let fields = row["felder"].as_array().ok_or("felder fehlt")?;
        if !fields.is_empty() {
            source.push(':');
        }
        for field in fields {
            let _ = write!(source, "{};", field.as_str().unwrap_or_default());
        }
        source.push_str("\r\n");
    }
    let reading = match dsv::read(&source) {
        Ok(reading) => reading,
        Err(ReadError::NotYetSupported { .. }) => return write_rows(&source),
        Err(error) => return Ok(json!({ "abgelehnt": [failure(&error)] })),
    };
    let list = reading.liste.listenart();
    Ok(match dsv::write(&reading.liste, reading.version) {
        Ok(file) => json!({ "text": file.text() }),
        Err(error) => {
            let findings: Vec<_> = error
                .diagnostics()
                .iter()
                .map(|d| finding(d, list, reading.version, "write"))
                .collect();
            json!({ "abgelehnt": findings })
        }
    })
}

/// Schreibt eine Liste, die noch kein Modell hat, Zeile für Zeile.
fn write_rows(source: &str) -> Result<Value, String> {
    let rows = check_rows(source).map_err(|error| error.to_string())?;
    Ok(match rows.written {
        Ok(text) => json!({ "text": text }),
        Err(diagnostics) => {
            let findings: Vec<_> = diagnostics
                .iter()
                .map(|d| finding(d, rows.listenart, rows.version, "write"))
                .collect();
            json!({ "abgelehnt": findings })
        }
    })
}

fn finding(d: &Diagnostic, list: Listenart, version: Version, way: &str) -> Value {
    let position = d
        .element
        .as_deref()
        .zip(d.field.as_deref())
        .and_then(|(element, field)| field_position(list, version, element, field));
    let severity = match d.severity {
        Severity::Error => "fehler",
        Severity::Warning => "warnung",
        Severity::Info => "hinweis",
    };
    json!({
        "stufe": severity,
        "code": d.code,
        "text": d.message(Language::De),
        "zeile": d.line,
        "element": d.element,
        "feld": d.field,
        "wert": d.value,
        "position": position,
        "weg": way,
    })
}

fn failure(error: &ReadError) -> Value {
    json!({
        "stufe": "abbruch",
        "code": error.code(),
        "text": error.message(Language::De),
        "zeile": 1,
        "element": "FORMAT",
        "feld": null,
        "wert": null,
        "position": null,
        "weg": "read",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATEI: &str = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");

    fn ask(method: &str, data: &Value) -> Value {
        let request = json!({ "id": 7, "methode": method, "daten": data });
        let mut output = Vec::new();
        run(format!("{request}\n").as_bytes(), &mut output).unwrap();
        let response: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(response["id"], 7);
        response["ergebnis"].clone()
    }

    #[test]
    fn liest_und_schreibt() {
        let read = ask("lesen", &json!({ "text": DATEI }));
        assert_eq!(read["saetze"][0]["felder"][0], "Vereinsergebnisliste");
        assert_eq!(read["deutung"]["personen"][0]["id"], 1);

        let written = ask("schreiben", &json!({ "saetze": read["saetze"] }));
        let again = ask("lesen", &json!({ "text": written["text"] }));
        assert_eq!(again["deutung"], read["deutung"]);
        assert_eq!(ask("rundlauf", &json!({ "text": DATEI }))["text"], DATEI);
    }

    #[test]
    fn befunde_nennen_die_stelle() {
        let text = DATEI.replace(";00:01:02,11;", ";1:02,11;");
        let read = ask("lesen", &json!({ "text": text }));
        let error = read["befunde"].as_array().unwrap().iter().find(|b| b["stufe"] == "fehler");
        let error = error.unwrap();
        assert_eq!((&error["zeile"], &error["position"]), (&json!(49), &json!(6)));

        let rejected = ask("schreiben", &json!({ "saetze": read["saetze"] }));
        assert_eq!(rejected["abgelehnt"][0]["code"], "data-lost");
        assert!(ask("tanzen", &json!({}))["nichtDarstellbar"].is_string());
    }

    #[test]
    fn dateiname_und_archiv() {
        let mut data = json!({
            "liste": "VML", "version": 8, "letzterAbschnitt": "10.01.2027",
            "ort": "Haren", "verein": "SV Haren", "laufendeNummer": 2, "gepackt": true,
        });
        assert_eq!(ask("dateiname", &data)["name"], "2027-01-10-Haren2-SVHaren-Me.DSV8z");
        data["version"] = 7.into();
        assert!(ask("dateiname", &data)["abgelehnt"].is_array());

        let packed = ask("packen", &json!({ "name": "a.DSV8", "text": DATEI }));
        let unpacked = ask("entpacken", &packed);
        assert_eq!((&unpacked["name"], &unpacked["text"]), (&json!("a.DSV8"), &json!(DATEI)));
        assert!(ask("entpacken", &json!({ "hex": "504b0304" }))["abgelehnt"].is_array());
    }
}
