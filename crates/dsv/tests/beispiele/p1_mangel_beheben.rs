use dsv::{Document, FieldEdit};

use crate::Test;

/// 8.6: Einen Mangel in einer fremden Datei beheben, ohne ein anderes Byte zu ändern.
#[test]
fn kampfrichter_ohne_verein() -> Test {
    let original = include_str!("../../../../test/fixtures/synth/vereinsergebnis.dsv8");
    let bytes = original.replace("Richter, R1;SV Musterstadt;", "Richter, R1; ; (* fehlt *)");

    let mut document = Document::parse(&bytes)?;
    assert_eq!(document.as_bytes(), bytes.as_bytes());

    let edits: Vec<FieldEdit> = document
        .elements()
        .filter(|e| e.name() == "KAMPFGERICHT" && e.field("vereinDesKampfrichters") == Some(""))
        .map(|e| FieldEdit::new(e.line(), "vereinDesKampfrichters", "SV Musterstadt"))
        .collect();
    assert_eq!(edits.len(), 1);

    document.set_fields(edits)?;
    let expected =
        original.replace("Richter, R1;SV Musterstadt;", "Richter, R1;SV Musterstadt; (* fehlt *)");
    assert_eq!(document.as_str(), expected);

    // Alle Änderungen oder keine.
    let edits = [FieldEdit::new(9, "position", "STA"), FieldEdit::new(9, "gibtEsNicht", "x")];
    assert_eq!(document.set_fields(edits).unwrap_err().code(), "unknown-field");
    assert_eq!(document.set_field(9, "position", "a;b").unwrap_err().code(), "forbidden-character");
    assert_eq!(document.set_field(4711, "position", "STA").unwrap_err().code(), "no-element");
    assert_eq!(document.as_str(), expected);
    Ok(())
}
