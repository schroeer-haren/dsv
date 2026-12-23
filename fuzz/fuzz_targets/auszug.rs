//! Teilmodelle: die Ergebnisse eines Vereins und die Meldung zu einer Ausschreibung. Nichts
//! verschwindet ohne Warnung, und ein zweites Mal ändert sich nichts mehr.
#![no_main]

use dsv::vereinsmeldeliste::Verein;
use dsv::{DiagnosticCode, Ergebnisliste, Erzeuger, Kontakt, Liste};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(reading) = dsv::read(data) else {
        return;
    };
    match &reading.liste {
        Liste::Ergebnisliste(liste) => vereine(liste),
        Liste::Wettkampfdefinitionsliste(liste) => {
            let erzeuger = Erzeuger::new("a", "1", "a@example.org");
            let kontakt = Kontakt::new("a", "a@example.org");
            let meldung = liste.neue_meldung(erzeuger, Verein::new("a", "GER"), kontakt);
            assert!(meldung.losses.len() <= liste.losses.len());
            let _ = dsv::check(&meldung, reading.version);
        }
        _ => {}
    }
});

fn vereine(liste: &Ergebnisliste) {
    for verein in liste.vereine.iter().take(20) {
        let Some(kennzahl) = verein.kennzahl else { continue };
        let Some(alle) = liste.fuer_verein(kennzahl, None) else {
            assert_eq!(kennzahl.to_string(), "0");
            continue;
        };
        let wieder = alle.liste.fuer_verein(kennzahl, None).unwrap();
        assert_eq!(wieder.liste, alle.liste);
        assert!(wieder.diagnostics.is_empty());
        assert!(alle.liste.losses.len() <= liste.losses.len());

        let geteilt = liste
            .vereine
            .iter()
            .any(|other| other.kennzahl == verein.kennzahl && other.name != verein.name);
        assert_eq!(alle.diagnostics.is_empty(), !geteilt);
        let einer = liste.fuer_verein(kennzahl, Some(&verein.name)).unwrap();
        if !geteilt {
            assert_eq!(einer, alle);
            continue;
        }
        // Wer unter keinem der Namen steht, wird genannt.
        let bekannt = |name: &str| {
            liste.vereine.iter().any(|v| v.kennzahl == verein.kennzahl && v.name == name)
        };
        let fremd = liste
            .personen
            .iter()
            .map(|p| &p.verein)
            .chain(liste.staffeln.iter().map(|s| &s.verein))
            .any(|v| v.kennzahl == verein.kennzahl && !bekannt(&v.name));
        let gewarnt = einer.diagnostics.iter().any(|d| d.code == DiagnosticCode::UnknownVerein);
        assert_eq!(gewarnt, fremd);
    }
}
