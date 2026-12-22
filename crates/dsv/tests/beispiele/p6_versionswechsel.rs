use dsv::{ChangeKind, Version, Wettkampfdefinitionsliste};

use crate::Test;

/// 8.7: Eine Ausschreibung von DSV7 nach DSV8 bringen.
#[test]
fn von_dsv7_zu_dsv8() -> Test {
    let bytes = include_bytes!("../../../../test/fixtures/synth/bankverbindung-dsv7.dsv7");
    let alt = dsv::read_as::<Wettkampfdefinitionsliste>(bytes)?.liste;
    let mut neu = dsv::convert(alt, Version::Dsv8);

    let fehlt: Vec<_> = neu
        .changes
        .iter()
        .filter(|change| change.kind == ChangeKind::InputNeeded)
        .map(|change| change.path.as_str())
        .collect();
    assert_eq!(fehlt, ["bankverbindung.kontoinhaber"]);
    assert!(dsv::write(&neu.liste, Version::Dsv8).is_err());

    if let Some(bank) = &mut neu.liste.bankverbindung {
        bank.kontoinhaber = Some("SV Musterstadt".into());
    }
    dsv::write(&neu.liste, Version::Dsv8)?;
    Ok(())
}
