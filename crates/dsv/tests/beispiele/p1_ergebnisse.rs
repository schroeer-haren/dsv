use std::collections::BTreeMap;

use dsv::{Ergebnisliste, Kennzahl, Zeit};

use crate::Test;

/// 8.4: Ergebnisse lesen, Bestzeiten entnehmen. Derselbe Code für beide Dateien.
#[test]
fn bestzeiten_eines_vereins() -> Test {
    let bytes = include_bytes!("../../../../test/fixtures/synth/vereinsergebnis.dsv8");
    let ergebnisse = dsv::read_as::<Ergebnisliste>(bytes)?.liste;
    let bahn = &ergebnisse.veranstaltung.bahnlaenge;
    let index = ergebnisse.index();

    let mut zeilen = Vec::new();
    for person in ergebnisse.personen.iter().filter(|p| p.verein.kennzahl == Kennzahl::new(1234)) {
        let mut bestzeiten = BTreeMap::<String, Zeit>::new();

        for start in &person.starts {
            let Some(wettkampf) = index.wettkampf(&start.wettkampf) else {
                continue;
            };
            let Some(zeit) = start.gueltige_zeit() else {
                continue;
            };

            let disziplin = format!(
                "{}, {}, {}, {}",
                bahn.label(),
                wettkampf.strecke,
                wettkampf.technik.label(),
                wettkampf.ausuebung.label(),
            );
            bestzeiten
                .entry(disziplin)
                .and_modify(|beste| *beste = zeit.min(*beste))
                .or_insert(zeit);
        }
        for (disziplin, zeit) in bestzeiten {
            zeilen.push(format!("{}: {disziplin} {zeit}", person.name));
        }
    }

    assert_eq!(zeilen, ["Muster, Mia: 50 m, 100 m, Freistil, ganze Lage 1:02,11"]);
    Ok(())
}
