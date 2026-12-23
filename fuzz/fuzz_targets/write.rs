//! Was sich schreiben lässt, liest sich ohne Fehler und mit gleichem Modell. Vertauschte Jahrgänge
//! schreibt die Bibliothek geordnet; sie meinen dasselbe.
#![no_main]

use dsv::{Liste, Wertungsklasse};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(mut reading) = dsv::read(data) else {
        return;
    };
    let Ok(file) = dsv::write(&reading.liste, reading.version) else {
        return;
    };
    let again = dsv::read(file.text()).unwrap();
    assert!(!again.has_errors(), "{:?}\n{}", again.diagnostics, file.text());
    assert!(again.is_complete());
    ordnen(&mut reading.liste);
    assert_eq!(again.liste, reading.liste, "{}", file.text());
});

/// Bringt jede Klasse in die Form, in der sie geschrieben wird.
fn ordnen(liste: &mut Liste) {
    let ordnen = |klasse: &mut Wertungsklasse| {
        let [typ, von, bis] = klasse.to_fields();
        *klasse = Wertungsklasse::from_fields(&typ, &von, &bis);
    };
    match liste {
        Liste::Wettkampfdefinitionsliste(liste) => {
            for wettkampf in &mut liste.wettkaempfe {
                wettkampf.wertungen.iter_mut().for_each(|w| ordnen(&mut w.klasse));
                wettkampf.pflichtzeiten.iter_mut().for_each(|p| ordnen(&mut p.klasse));
            }
        }
        Liste::Ergebnisliste(liste) => {
            let wertungen = liste.wettkaempfe.iter_mut().flat_map(|w| &mut w.wertungen);
            wertungen.for_each(|w| ordnen(&mut w.klasse));
            liste.staffeln.iter_mut().filter_map(|s| s.klasse.as_mut()).for_each(ordnen);
        }
        _ => {}
    }
}
