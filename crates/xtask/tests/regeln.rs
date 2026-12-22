//! Regeln innerhalb einer Zeile und zwischen Elementen, in allen Listen und beiden Richtungen.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "ein Test darf abbrechen")]

use dsv::Severity::{self, Error, Info, Warning};
use dsv::tooling::{RowCheck, check_rows};

const DEFINITION: &str = "bankverbindung-dsv8.dsv8";
const MELDUNG: &str = "vereinsmeldung.dsv8";
const VEREIN: &str = "vereinsergebnis.dsv8";
const PROTOKOLL: &str = "ergebnis-dsv8.dsv8";

fn synth(name: &str) -> String {
    let path = format!("{}/../../test/fixtures/synth/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

type Found = Vec<(Severity, String)>;

/// Was `change` an Befunden hinzufügt, beim Lesen und beim Schreiben.
fn added(name: &str, change: impl Fn(&str) -> String) -> (Found, Found) {
    let original = synth(name);
    let text = change(&original);
    assert_ne!(text, original, "{name}: nichts geändert");
    let list = |check: &RowCheck| {
        let written = check.written.as_ref().err().cloned().unwrap_or_default();
        [&check.diagnostics, &written].map(|found| -> Found {
            found
                .iter()
                .map(|d| {
                    let place = [d.element.as_deref(), d.field.as_deref()];
                    let place: Vec<_> = place.into_iter().flatten().collect();
                    (d.severity, format!("{} {}", d.code, place.join(".")))
                })
                .collect()
        })
    };
    let [read_before, write_before] = list(&check_rows(&original).unwrap());
    let [mut read, mut write] = list(&check_rows(&text).unwrap());
    for known in read_before {
        if let Some(index) = read.iter().position(|found| *found == known) {
            read.remove(index);
        }
    }
    for known in write_before {
        if let Some(index) = write.iter().position(|found| *found == known) {
            write.remove(index);
        }
    }
    (read, write)
}

/// Ersetzt in der ersten Zeile dieses Elements ein Feld, ab 0.
fn set(text: &str, element: &str, position: usize, value: &str) -> String {
    let prefix = format!("{element}:");
    let mut done = false;
    let lines: Vec<_> = text
        .lines()
        .map(|line| match line.strip_prefix(&prefix) {
            Some(fields) if !done => {
                done = true;
                let mut fields: Vec<_> = fields.split(';').collect();
                fields[position] = value;
                format!("{prefix}{}", fields.join(";"))
            }
            _ => line.to_owned(),
        })
        .collect();
    lines.join("\r\n") + "\r\n"
}

fn append(text: &str, rows: &str) -> String {
    text.replace("DATEIENDE", &format!("{rows}\r\nDATEIENDE"))
}

#[track_caller]
fn expect(name: &str, change: impl Fn(&str) -> String, read: &[(Severity, &str)], write: &[&str]) {
    let (found, rejected) = added(name, change);
    let found: Vec<_> = found.iter().map(|(severity, text)| (*severity, text.as_str())).collect();
    assert_eq!(found, read, "beim Lesen");
    let rejected: Vec<_> =
        rejected.iter().filter(|(s, _)| *s == Error).map(|(_, text)| text.as_str()).collect();
    assert_eq!(rejected, write, "beim Schreiben");
}

#[test]
fn bankverbindung_und_lastschrift_schliessen_sich_aus() {
    let code = "mutually-exclusive-elements LASTSCHRIFT.hinweis";
    for hinweis in ["J", "N"] {
        let row = format!("LASTSCHRIFT:{hinweis};");
        expect(DEFINITION, |t| append(t, &row), &[(Error, code)], &[code]);
    }
}

#[test]
fn wettkampfmeldegeld_nennt_seinen_wettkampf() {
    let code = "conditional-field-required MELDEGELD.wettkampfnr";
    let row = "MELDEGELD:Wkmeldegeld;5,00;;";
    expect(DEFINITION, |t| append(t, row), &[(Error, code)], &[code]);
    let code = "dangling-reference MELDEGELD.wettkampfnr";
    let row = "MELDEGELD:Wkmeldegeld;5,00;999;";
    expect(DEFINITION, |t| append(t, row), &[(Warning, code)], &[code]);
}

#[test]
fn kicks_nur_mit_schmetterling() {
    let code = "invalid-value WETTKAMPF.ausuebung";
    for name in [DEFINITION, MELDUNG, VEREIN, PROTOKOLL] {
        let change = |t: &str| set(&set(t, "WETTKAMPF", 5, "F"), "WETTKAMPF", 6, "KB");
        expect(name, change, &[(Error, code)], &[code]);
        let (read, _) = added(name, |t| set(&set(t, "WETTKAMPF", 5, "S"), "WETTKAMPF", 6, "KB"));
        assert_eq!(read, [], "{name}");
    }
}

#[test]
fn formen_warnen_und_sperren_nur_die_meldeliste() {
    for (value, valid) in [("0", true), ("18", true), ("99", true), ("19", false), ("98", false)] {
        let code = "implausible-value VEREIN.landesschwimmverband";
        let read: &[_] = if valid { &[] } else { &[(Warning, code)] };
        let write: &[_] = if valid { &[] } else { &[code] };
        // Nur geändert, wo der Wert nicht schon dasteht.
        for (name, write) in [(MELDUNG, write), (PROTOKOLL, &[][..])] {
            if set(&synth(name), "VEREIN", 2, value) != synth(name) {
                expect(name, |t| set(t, "VEREIN", 2, value), read, write);
            }
        }
    }
    let code = "implausible-value VEREIN.nationenkuerzel";
    for value in ["DE", "ger", "GERM"] {
        let change = |t: &str| set(t, "VEREIN", 3, value);
        expect(PROTOKOLL, change, &[(Warning, code)], &[]);
        expect(MELDUNG, change, &[(Warning, code)], &[code]);
    }
    let code = "implausible-value PNMELDUNG.dsvId";
    // Geschrieben wird die Zahl sechsstellig und damit in der richtigen Form.
    expect(MELDUNG, |t| set(t, "PNMELDUNG", 1, "12345"), &[(Warning, code)], &[]);
    expect(MELDUNG, |t| set(t, "PNMELDUNG", 1, "012345"), &[], &[]);
    expect(MELDUNG, |t| set(t, "PNMELDUNG", 1, "1234567"), &[(Warning, code)], &[code]);
    let code = "implausible-value PERSON.dsvId";
    expect(VEREIN, |t| set(t, "PERSON", 1, "12345"), &[(Warning, code)], &[]);
}

#[test]
fn finale_ohne_qualifikation() {
    let code = "conditional-field-required WETTKAMPF.qualifikationswettkampfnr";
    let row = "WETTKAMPF:77;F;1;1;100;F;GL;M;SW;;;";
    expect(DEFINITION, |t| append(t, row), &[(Warning, code)], &[]);
    // In der Meldeliste sagt es schon der Hinweis zur Wettkampfart.
    let row = "WETTKAMPF:77;F;1;1;100;F;GL;M;;;";
    let code = "unlisted-code WETTKAMPF.wettkampfart";
    expect(MELDUNG, |t| append(t, row), &[(Info, code)], &[]);
}

#[test]
fn zu_grosse_zahlen_nennen_die_grenze() {
    for (betrag, expected) in [
        ("42949672,96", "0,00..42949672,95"),
        ("99999999999999999999,00", "0,00..42949672,95"),
        ("5.00", "Betrag 0,00"),
    ] {
        let text = append(&synth(DEFINITION), &format!("MELDEGELD:Mannschaftmeldegeld;{betrag};;"));
        let check = check_rows(&text).unwrap();
        let found: Vec<_> = check
            .diagnostics
            .iter()
            .filter(|d| d.severity == Error)
            .map(|d| (d.field.as_deref(), d.expected.as_deref()))
            .collect();
        assert_eq!(found, [(Some("betrag"), Some(expected))], "{betrag}");
    }
    let text = set(&synth(VEREIN), "PERSON", 1, "99999999999");
    let check = check_rows(&text).unwrap();
    let found = check.diagnostics.iter().find(|d| d.field.as_deref() == Some("dsvId")).unwrap();
    assert_eq!(found.expected.as_deref(), Some("0..4294967295"));
}

#[test]
fn klasse_nennt_die_falsche_grenze() {
    let row = |von, bis| format!("WERTUNG:1;V;99;JG;{von};{bis};;Probe;");
    for (von, bis, field) in
        [("A", "2012", "WERTUNG.mindestJgAk"), ("2012", "A", "WERTUNG.maximalJgAk")]
    {
        let code = format!("invalid-value {field}");
        let (read, write) = added(VEREIN, |t| append(t, &row(von, bis)));
        assert!(read.contains(&(Error, code.clone())), "{read:?}");
        assert!(read.iter().filter(|(severity, _)| *severity == Error).count() == 1, "{read:?}");
        assert!(write.contains(&(Error, code)), "{write:?}");
    }
}

/// Die Norm empfiehlt, Ziele zuerst zu nennen. Eindeutig ist die Datei auch so.
#[test]
fn bezug_vor_ziel_ist_ein_hinweis() {
    let early = |t: &str| {
        let row = t.lines().find(|line| line.starts_with("ABSCHNITT:")).unwrap();
        append(&t.replacen(&format!("{row}\r\n"), "", 1), row)
    };
    for name in [DEFINITION, MELDUNG, VEREIN, PROTOKOLL] {
        let text = synth(name).replace('\n', "\r\n").replace("\r\r\n", "\r\n");
        let check = check_rows(&early(&text)).unwrap();
        let notes: Vec<_> = check
            .diagnostics
            .iter()
            .filter(|d| d.code.as_str() == "reference-before-target")
            .collect();
        assert!(!notes.is_empty(), "{name}");
        for note in notes {
            assert_eq!(note.severity, Info);
            assert_eq!(note.expected.as_deref(), Some("ABSCHNITT"));
            assert!(note.value.as_deref().is_some_and(|count| count != "0"));
        }
        assert!(check.written.is_ok(), "{name}: {:?}", check.written);
    }
}

#[test]
fn wiederholte_zeilen_ergeben_einen_hinweis_je_element() {
    let row = "PNZWISCHENZEIT:1;1;V;50;00:00:30,00;";
    let (found, _) = added(VEREIN, |t| append(t, &[row; 5].join("\r\n")));
    let repeated: Vec<_> =
        found.iter().filter(|(_, text)| text == "repeated-row PNZWISCHENZEIT").collect();
    assert_eq!(repeated.len(), 1);

    let text = append(&synth(VEREIN), &[row; 5].join("\r\n"));
    let check = check_rows(&text).unwrap();
    let note = check.diagnostics.iter().find(|d| d.code.as_str() == "repeated-row").unwrap();
    assert_eq!((note.value.as_deref(), note.severity), (Some("4"), Info));
}

#[test]
fn gleiche_kennzahl_mit_anderem_namen_ist_eine_warnung() {
    let text = synth(PROTOKOLL);
    let row = text.lines().find(|line| line.starts_with("VEREIN:")).unwrap();
    let code = "ambiguous-reference VEREIN.vereinskennzahl".to_owned();
    let other = set(row, "VEREIN", 0, "SG Musterland");
    let (read, write) = added(PROTOKOLL, |t| append(t, other.trim()));
    assert!(read.contains(&(Warning, code.clone())), "{read:?}");
    assert!(write.is_empty(), "{write:?}");
    let (_, write) = added(PROTOKOLL, |t| append(t, row));
    assert!(write.contains(&(Error, code)), "{write:?}");
}

#[test]
fn verweise_und_kennungen_der_meldeliste() {
    let cases = [
        ("STARTPN:999;1;;", "dangling-reference STARTPN.veranstaltungsId"),
        ("STARTPN:1;999;;", "dangling-reference STARTPN.wettkampfnummer"),
        ("KARIABSCHNITT:99;1;;", "dangling-reference KARIABSCHNITT.nummerKampfrichter"),
        ("STARTST:999;1;;", "dangling-reference STARTST.veranstaltungsIdStaffel"),
    ];
    for (row, code) in cases {
        expect(MELDUNG, |t| append(t, row), &[(Warning, code)], &[code]);
    }
    let text = synth(MELDUNG);
    for (element, code) in [
        ("PNMELDUNG", "ambiguous-reference PNMELDUNG.veranstaltungsId"),
        ("STARTPN", "duplicate-entry STARTPN.veranstaltungsId"),
        ("HANDICAP", "duplicate-entry HANDICAP.veranstaltungsId"),
    ] {
        let row = text.lines().find(|l| l.starts_with(&format!("{element}:"))).unwrap();
        let (read, write) = added(MELDUNG, |t| append(t, row));
        assert!(read.contains(&(Warning, code.to_owned())), "{element}: {read:?}");
        assert!(write.contains(&(Error, code.to_owned())), "{element}: {write:?}");
    }
}
