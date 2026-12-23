//! Jedes Feld aller vier Listen, einmal verfälscht und einmal geleert.
//!
//! Die Dateien stammen aus `test/fixtures/synth`. Geprüft wird ohne Modell, damit es für alle
//! Listen gilt; für Listen mit Modell prüft `crates/dsv/tests` dasselbe noch einmal darüber.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "ein Test darf abbrechen")]

use std::collections::BTreeSet;

use dsv::tooling::{FieldInfo, LISTENARTEN, RowCheck, check_rows, elements};
use dsv::{Listenart, Severity};

/// Kommt in keinem Code, keiner Zahl und keiner Form vor.
const GARBLED: &str = "§§§";

fn synth(name: &str) -> String {
    let path = format!("{}/../../test/fixtures/synth/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

/// Je Liste Dateien, die zusammen jedes Element enthalten.
fn files(listenart: Listenart) -> Vec<String> {
    let besonderes = |text: &str| text.replace("DATEIENDE", "BESONDERES:Hinweis;\r\nDATEIENDE");
    match listenart {
        Listenart::Wettkampfdefinitionsliste => vec![
            besonderes(&synth("bankverbindung-dsv8.dsv8")),
            synth("lastschrift-dsv8.dsv8"),
            synth("nachweis.dsv7"),
            synth("pflichtzeit.dsv7"),
        ],
        Listenart::Vereinsmeldeliste => vec![synth("vereinsmeldung.dsv8")],
        Listenart::Vereinsergebnisliste => vec![synth("vereinsergebnis.dsv8")],
        _ => {
            vec![synth("ergebnis-dsv8.dsv8"), synth("ergebnis-kampfgericht.dsv7")]
        }
    }
}

/// Die Datei mit einem anderen Wert an einer Stelle.
fn changed(lines: &[&str], line: usize, position: usize, value: &str) -> String {
    let mut lines: Vec<_> = lines.iter().map(|&line| line.to_owned()).collect();
    let (name, fields) = lines[line].split_once(':').unwrap();
    let mut fields: Vec<_> = fields.split(';').collect();
    fields[position] = value;
    lines[line] = format!("{name}:{}", fields.join(";"));
    lines.join("\r\n")
}

fn has_error_at(check: &RowCheck, line: usize, field: &str) -> bool {
    check.diagnostics.iter().any(|d| {
        d.severity == Severity::Error
            && d.line == u32::try_from(line + 1).ok()
            && d.field.as_deref() == Some(field)
    })
}

#[test]
fn kein_feld_geht_still_verloren() {
    for listenart in LISTENARTEN {
        let elements = elements(listenart);
        let mut covered = BTreeSet::new();
        for text in files(listenart) {
            let original = check_rows(&text).unwrap();
            assert_eq!(original.listenart, listenart);
            assert!(original.written.is_ok(), "{listenart}: {:?}", original.written);

            let lines: Vec<_> = text.lines().collect();
            for (number, line) in lines.iter().enumerate() {
                let Some((name, _)) = line.split_once(':') else { continue };
                let Some(element) = elements.iter().find(|e| e.name == name) else { continue };
                let fields = element
                    .fields
                    .iter()
                    .filter(|f| f.since.is_none_or(|since| since <= original.version));
                for (position, field) in fields.enumerate() {
                    garble(&lines, number, position, field);
                    empty(&lines, number, position, field);
                    covered.insert((element.name, field.name));
                }
            }
        }
        let all: BTreeSet<_> = elements
            .iter()
            .flat_map(|element| element.fields.iter().map(|field| (element.name, field.name)))
            .collect();
        let missing: Vec<_> = all.difference(&covered).collect();
        assert!(missing.is_empty(), "{listenart} ohne Beispiel: {missing:?}");
        println!("{listenart}: {} Felder verfälscht und geleert", covered.len());
    }
}

/// Unlesbares ist ein Fehler und verhindert das Schreiben; Text bleibt, wie er ist.
fn garble(lines: &[&str], line: usize, position: usize, field: &FieldInfo) {
    let text = changed(lines, line, position, GARBLED);
    let check = check_rows(&text).unwrap();
    let place = format!("{}: {}", field.name, text.lines().nth(line).unwrap());
    let kept = check.written.as_ref().is_ok_and(|text| text.contains(GARBLED));
    if field.kind.starts_with("Text") {
        // Auch Text kann eine Form haben. Dann sagt es mindestens eine Warnung.
        let named = check.diagnostics.iter().any(|d| d.field.as_deref() == Some(field.name));
        assert!(kept || check.written.is_err(), "{place}");
        assert_eq!(named, field.format.is_some(), "{place}");
    } else {
        assert!(has_error_at(&check, line, field.name), "{place}");
        assert!(check.written.is_err(), "{place}");
    }
}

/// Ein leeres Pflichtfeld ist ein Fehler. Ein anderes bleibt leer oder bekommt seinen
/// Unterlassungswert, aber nie etwas Drittes.
fn empty(lines: &[&str], line: usize, position: usize, field: &FieldInfo) {
    let text = changed(lines, line, position, "");
    let check = check_rows(&text).unwrap();
    let place = format!("{}: {}", field.name, text.lines().nth(line).unwrap());
    if field.required {
        assert!(has_error_at(&check, line, field.name), "{place}");
        assert!(check.written.is_err(), "{place}");
    } else if let Ok(written) = &check.written {
        let again = check_rows(written).unwrap();
        assert_eq!(again.written.as_ref(), Ok(written), "{place}");
        let default = changed(lines, line, position, field.default.or(field.none).unwrap_or(""));
        assert_eq!(check_rows(&default).unwrap().written.as_ref(), Ok(written), "{place}");
    }
}
