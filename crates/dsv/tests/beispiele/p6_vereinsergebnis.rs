use dsv::{Ergebnisliste, Version};

use crate::Test;

/// 8.8: Aus dem Protokoll die Ergebnisse eines Vereins.
#[test]
fn ergebnisse_eines_vereins() -> Test {
    let bytes = include_bytes!("../../../../test/fixtures/synth/ergebnis-dsv8.dsv8");
    let protokoll = dsv::read_as::<Ergebnisliste>(bytes)?.liste;

    let Some(auszug) = protokoll.fuer_verein("1234".parse()?, None) else {
        return Err("Der Verein hat nicht teilgenommen".into());
    };
    // Warnt, wenn sich mehrere Vereine die Kennzahl teilen; dann hilft der Name.
    assert!(auszug.diagnostics.is_empty());
    let ergebnisse = auszug.liste;
    assert!(ergebnisse.personen.iter().all(|person| person.verein.name == "SV Musterstadt"));

    let datei = dsv::write(&ergebnisse, Version::Dsv8)?;
    assert!(datei.text().starts_with("FORMAT:Vereinsergebnisliste;8;\r\n"));
    Ok(())
}
