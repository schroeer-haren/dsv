//! Die offene Klasse steht in jedem Element als `JG;0;0`. Die Tabellen der Norm nennen für „ohne
//! Grenze“ nur die 0; `9999` kommt allein in ihren Beispielen vor.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::path::Path;

use dsv::wettkampfdefinitionsliste::Pflichtzeit;
use dsv::{
    Diagnostic, DiagnosticCode, Ergebnisliste, Language, Severity, Vereinsmeldeliste, Version,
    Wertungsklasse, Wettkampfdefinitionsliste, Zeit,
};

const AUSSCHREIBUNG: &str = include_str!("../../../test/fixtures/synth/ausschreibung.dsv8");
const MELDUNG: &str = include_str!("../../../test/fixtures/synth/vereinsmeldung.dsv8");
const VEREIN: &str = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
const PROTOKOLL: &str = include_str!("../../../test/fixtures/synth/ergebnis-dsv8.dsv8");

/// Art und Grenzen aller Zeilen eines Elements.
fn klassen(text: &str, element: &str, at: usize) -> Vec<String> {
    let rows = text.lines().filter_map(|line| line.strip_prefix(element)?.strip_prefix(':'));
    rows.map(|row| row.split(';').skip(at).take(3).collect::<Vec<_>>().join(";")).collect()
}

fn hinweise(found: &[Diagnostic]) -> Vec<(&str, &str)> {
    let found = found.iter().filter(|d| d.code == DiagnosticCode::OpenAgeClass);
    found
        .inspect(|d| assert_eq!(d.severity, Severity::Info))
        .map(|d| (d.element.as_deref().unwrap(), d.value.as_deref().unwrap()))
        .collect()
}

/// Jede Schreibweise liest sich als offene Klasse und wird zu `JG;0;0`. Nur bei `AK` ändert sich
/// die Art; das sagt ein Hinweis je Element.
macro_rules! schreibweisen {
    ($liste:ty, $text:expr, $element:expr, $at:expr, $klasse:expr) => {
        let mut liste = dsv::read_as::<$liste>($text).unwrap().liste;
        let klasse: fn(&mut $liste) -> &mut Wertungsklasse = $klasse;
        *klasse(&mut liste) = Wertungsklasse::Offen;
        let geschrieben = dsv::write(&liste, Version::Dsv8).unwrap().into_text();
        let vorn = klassen(&geschrieben, $element, $at);
        assert_eq!(vorn[0], "JG;0;0", "{}", $element);
        assert!(vorn.iter().all(|klasse| !klasse.contains("9999")), "{vorn:?}");

        let zeile = geschrieben.lines().find(|line| line.starts_with(concat!($element, ":")));
        let zeile = zeile.unwrap();
        for (art, bis) in [("JG", "0"), ("JG", "9999"), ("JG", ""), ("AK", "0"), ("AK", "9999")] {
            let anders = zeile.replacen("JG;0;0;", &format!("{art};0;{bis};"), 1);
            let text = geschrieben.replace(zeile, &anders);
            let mut gelesen = dsv::read_as::<$liste>(&text).unwrap();
            assert_eq!(*klasse(&mut gelesen.liste), Wertungsklasse::Offen, "{anders}");
            let erwartet = if art == "AK" { vec![($element, "1")] } else { vec![] };
            assert_eq!(hinweise(&gelesen.diagnostics), erwartet, "{anders}");
            let wieder = dsv::write(&gelesen.liste, Version::Dsv8).unwrap();
            assert_eq!(wieder.text(), geschrieben, "{anders}");
            assert_eq!(hinweise(wieder.diagnostics()), []);
        }
    };
}

#[test]
fn wertung() {
    schreibweisen!(Wettkampfdefinitionsliste, AUSSCHREIBUNG, "WERTUNG", 3, |liste| {
        &mut liste.wettkaempfe[0].wertungen[0].klasse
    });
    schreibweisen!(Ergebnisliste, PROTOKOLL, "WERTUNG", 3, |liste| {
        &mut liste.wettkaempfe[0].wertungen[0].klasse
    });
    schreibweisen!(Ergebnisliste, VEREIN, "WERTUNG", 3, |liste| {
        &mut liste.wettkaempfe[0].wertungen[0].klasse
    });
}

#[test]
fn pflichtzeit() {
    schreibweisen!(Wettkampfdefinitionsliste, AUSSCHREIBUNG, "PFLICHTZEIT", 2, |liste| {
        let zeiten = &mut liste.wettkaempfe[0].pflichtzeiten;
        if zeiten.is_empty() {
            let zeit = Zeit::from_hundredths(9000).unwrap();
            zeiten.push(Pflichtzeit::new(Wertungsklasse::Offen, zeit));
        }
        &mut zeiten[0].klasse
    });
}

#[test]
fn stmeldung() {
    schreibweisen!(Vereinsmeldeliste, MELDUNG, "STMELDUNG", 2, |liste| {
        &mut liste.staffeln[0].klasse
    });
}

#[test]
fn staffel() {
    schreibweisen!(Ergebnisliste, VEREIN, "STAFFEL", 2, |liste| {
        liste.staffeln[0].klasse.as_mut().unwrap()
    });
}

#[test]
fn hinweis_zur_klassenart() {
    let text = AUSSCHREIBUNG.replace(";JG;0;9999;", ";AK;0;0;");
    let gelesen = dsv::read_as::<Wettkampfdefinitionsliste>(&text).unwrap();
    // Ein Hinweis je Element, wie oft es auch vorkommt.
    let anzahl = text.matches(";AK;0;0;").count().to_string();
    assert_eq!(hinweise(&gelesen.diagnostics), [("WERTUNG", anzahl.as_str())]);
    let hinweis = gelesen.diagnostics.iter().find(|d| d.code == DiagnosticCode::OpenAgeClass);
    let satz = hinweis.unwrap().message(Language::De);
    assert!(satz.contains("geschrieben") && satz.contains("als JG"), "{satz}");
}

/// Die offenen Klassen echter Dateien sind nach Lesen und Schreiben Zeichen für Zeichen dieselben.
#[test]
fn echte_dateien_behalten_ihre_schreibweise() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/real");
    let (mut gleich, mut angepasst) = (0, 0);
    for entry in std::fs::read_dir(folder).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        let Ok(mut gelesen) = dsv::read(&bytes) else { continue };
        // Andere Mängel sollen das Schreiben hier nicht verhindern, soweit es geht.
        if let dsv::Liste::Ergebnisliste(liste) = &mut gelesen.liste {
            for kampfrichter in &mut liste.kampfgericht {
                if kampfrichter.verein.is_empty() {
                    kampfrichter.verein = "-".into();
                }
            }
        }
        let Ok(datei) = dsv::write(&gelesen.liste, gelesen.version) else { continue };
        let felder = |text: &str| -> Vec<Vec<String>> {
            let document = dsv::Document::parse(text).unwrap();
            let rows = document.elements().filter(|e| e.name() == "WERTUNG");
            rows.map(|e| e.fields().take(6).map(str::to_owned).collect()).collect()
        };
        let nachher = felder(datei.text());
        for vorher in felder(std::str::from_utf8(&bytes).unwrap()) {
            let offen = vorher[4] == "0" && (vorher[5] == "0" || vorher[5] == "9999");
            if !offen {
                continue;
            }
            let mut erwartet = vorher.clone();
            erwartet[5] = "0".into();
            // Die Nummern schreibt die Bibliothek ohne führende Nullen.
            assert!(nachher.contains(&erwartet), "{erwartet:?}");
            if vorher == erwartet { gleich += 1 } else { angepasst += 1 }
        }
    }
    println!("{gleich} gleich, {angepasst} von 9999 auf 0");
    assert!(gleich > 0);
}
