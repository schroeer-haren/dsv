use dsv::{Geschlecht, Wettkampfdefinitionsliste};

use crate::Test;

/// 8.1: Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
#[test]
fn ausschreibung_lesen() -> Test {
    let bytes = include_bytes!("../../../../test/fixtures/synth/ausschreibung.dsv8");
    let ausschreibung = dsv::read_as::<Wettkampfdefinitionsliste>(bytes)?.liste;

    let schluss = ausschreibung.meldeschluss.as_ref().ok_or("kein Meldeschluss")?;
    assert_eq!(format!("{} um {} Uhr", schluss.datum, schluss.uhrzeit), "2027-01-03 um 18:00 Uhr");

    for wettkampf in &ausschreibung.wettkaempfe {
        let klassen: Vec<Option<bool>> = wettkampf
            .wertungen
            .iter()
            .filter(|w| matches!(w.geschlecht, Geschlecht::Weiblich | Geschlecht::Gemischt))
            .map(|w| w.klasse.umfasst(2012))
            .collect();

        let hinweis = if klassen.contains(&Some(true)) {
            "passt"
        } else if klassen.contains(&None) {
            "Altersklasse bitte prüfen"
        } else {
            continue;
        };
        println!(
            "{}: {} {}, {hinweis}",
            wettkampf.nummer,
            wettkampf.strecke,
            wettkampf.technik.label(),
        );
    }
    Ok(())
}
