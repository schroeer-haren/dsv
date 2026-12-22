use dsv::{Language, ReadError, Severity, Version};

use crate::Test;

const DATEI: &str = include_str!("../../../../test/fixtures/synth/vereinsergebnis.dsv8");

/// 8.5: Eine fehlerhafte Datei bleibt brauchbar und nennt ihre Mängel.
#[test]
fn befunde_neben_dem_ergebnis() -> Test {
    let gelesen = dsv::read(DATEI.replace("00:01:02,11", "00:01:O2,11"))?;

    assert!(gelesen.has_errors());
    assert!(!gelesen.is_complete());
    let fehler: Vec<_> =
        gelesen.diagnostics.iter().filter(|d| d.severity == Severity::Error).collect();
    assert_eq!(fehler.len(), 1);
    assert_eq!(fehler[0].path.as_deref(), Some("personen[0].starts[0].endzeit"));
    assert!(fehler[0].message(Language::De).starts_with("Zeile 49: PERSONENERGEBNIS, Endzeit"));

    // Aus dem Tippfehler wird keine gültige Falschangabe.
    let fehler = dsv::write(&gelesen.liste, Version::Dsv8).unwrap_err();
    assert_eq!(fehler.diagnostics()[0].code.as_str(), "data-lost");
    assert_eq!(fehler.diagnostics()[0].value.as_deref(), Some("00:01:O2,11"));
    Ok(())
}

#[test]
fn unbrauchbare_dateien() {
    let fehler = dsv::read("FORMAT:Wettkampfergebnisliste;6;\n").unwrap_err();
    assert_eq!(fehler, ReadError::UnsupportedVersion { found: "6".into() });
    assert_eq!(fehler.code(), "unsupported-version");
    assert_eq!(dsv::read(""), Err(ReadError::Empty));
    assert_eq!(dsv::read("kein DSV"), Err(ReadError::NotDsv));
    assert_eq!(dsv::read(b"FORMAT:\n\xff"), Err(ReadError::InvalidEncoding { line: 2 }));
}
