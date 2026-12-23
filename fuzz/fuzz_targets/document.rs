//! Jede Datei kommt bytegleich heraus, und eine Änderung trifft nur ihr Feld.
#![no_main]

use dsv::{Document, FieldEdit, LineKind};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(before) = Document::parse(data) else {
        return;
    };
    // In einer gepackten Datei geht es um die Datei darin.
    if before.name().is_some() {
        return;
    }
    assert_eq!(before.as_bytes(), data);
    let joined: String = before.lines().flat_map(|line| [line.text, line.ending]).collect();
    assert_eq!(joined.as_bytes(), data);

    // Der neue Inhalt stammt vom Ende der Eingabe, damit libFuzzer ihn formen kann.
    let value: String = before.as_str().chars().rev().take(12).collect();
    let value: String = value.chars().rev().filter(|c| *c != ';' && !c.is_control()).collect();
    let edits: Vec<FieldEdit> = before
        .elements()
        .filter_map(|e| {
            let count = e.field_names().count();
            let name = e.field_names().nth(value.len() % count.max(1))?;
            Some(FieldEdit::new(e.line(), name, value.as_str()))
        })
        .collect();

    // Einzeln, weil sonst eine nicht darstellbare Änderung alle anderen verhindert.
    for edit in edits.iter().take(4) {
        let mut after = before.clone();
        if after.set_fields([edit.clone()]).is_err() {
            assert_eq!(after, before);
            continue;
        }
        assert_eq!(before.lines().count(), after.lines().count());
        for (old, new) in before.lines().zip(after.lines()) {
            assert_eq!(old.ending, new.ending);
            if old.number != edit.line {
                assert_eq!(old.text, new.text);
                continue;
            }
            let (LineKind::Element(a), LineKind::Element(b)) = (old.kind, new.kind) else {
                panic!("{old:?} {new:?}");
            };
            assert_eq!((a.name(), a.comment()), (b.name(), b.comment()));
            assert_eq!(a.leading_comment(), b.leading_comment());
            let position = a.field_names().position(|name| name == edit.field).unwrap();
            let mut expected: Vec<&str> = a.fields().collect();
            expected.resize(expected.len().max(position + 1), "");
            let found: Vec<&str> = b.fields().collect();
            // Umgebender Leerraum gehört nicht zum Wert.
            assert!(edit.value.contains(found[position]));
            expected[position] = found[position];
            assert_eq!(found, expected);
        }
    }
    let mut after = before;
    let _ = after.set_fields(edits);
});
