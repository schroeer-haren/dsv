//! Ergebnislisten: Rundreise über alle Fixtures, Verluste und der Wechsel der Listenart.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};

use dsv::ergebnisliste::{Disqualifiziert, Ergebnisart};
use dsv::{
    Code, Document, Ergebnisliste, Listenart, ReadError, Reading, Severity, Version, Wertungsklasse,
};

const VEREIN: &str = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
const STAFFEL: &str = include_str!("../../../test/fixtures/synth/ergebnis-staffel.dsv7");

fn read(text: &str) -> Reading<Ergebnisliste> {
    dsv::read_as(text).unwrap_or_else(|error| panic!("{error}"))
}

/// Die ersten abweichenden Zeilen, denn ein ganzes Protokoll liest niemand.
fn first_difference(expected: &Ergebnisliste, found: &Ergebnisliste) -> String {
    let (expected, found) = (format!("{expected:#?}"), format!("{found:#?}"));
    let position = expected.lines().zip(found.lines()).take_while(|(a, b)| a == b).count();
    let excerpt = |text: &str| {
        let lines: Vec<_> = text.lines().skip(position.saturating_sub(25)).take(35).collect();
        lines.join("\n")
    };
    format!("erwartet\n{}\ngefunden\n{}", excerpt(&expected), excerpt(&found))
}

fn fixtures() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    let mut files: Vec<_> = ["real", "synth"]
        .into_iter()
        .flat_map(|folder| std::fs::read_dir(root.join(folder)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e != "md"))
        .collect();
    files.sort();
    files
}

/// Lesen, Schreiben, Lesen ergibt dasselbe Modell, je Listenart.
#[test]
fn rundreise_ueber_alle_fixtures() {
    let (mut protokolle, mut vereinslisten, mut mangelhaft) = (0, 0, Vec::new());
    for path in fixtures() {
        let bytes = std::fs::read(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let gelesen = match dsv::read_as::<Ergebnisliste>(&bytes) {
            Ok(gelesen) => gelesen,
            Err(ReadError::UnsupportedVersion { found }) => {
                assert_eq!(found, "6", "{name}");
                continue;
            }
            Err(ReadError::NotYetSupported { .. }) => continue,
            Err(error) => panic!("{name}: {error}"),
        };

        let geschrieben = match dsv::write(&gelesen.liste, gelesen.version) {
            Ok(file) => file,
            Err(error) => {
                mangelhaft.push(format!("{name}: {error}"));
                continue;
            }
        };
        let wieder = read(geschrieben.text());
        if wieder.liste != gelesen.liste {
            panic!("{name}: {}", first_difference(&gelesen.liste, &wieder.liste));
        }
        assert!(!wieder.has_errors(), "{name}: {:?}", wieder.diagnostics);
        match gelesen.liste.listenart {
            Ergebnisart::Wettkampfergebnisliste => protokolle += 1,
            Ergebnisart::Vereinsergebnisliste => vereinslisten += 1,
        }
    }
    println!("{protokolle} Protokolle, {vereinslisten} Vereinslisten");
    println!("{} nicht schreibbar:\n{}", mangelhaft.len(), mangelhaft.join("\n"));
    assert!(protokolle >= 40);
    assert!(vereinslisten >= 3);
}

/// Was `write` ablehnt, hat beim Lesen schon einen Befund.
#[test]
fn keine_ueberraschung_beim_schreiben() {
    for path in fixtures() {
        let bytes = std::fs::read(&path).unwrap();
        let Ok(gelesen) = dsv::read_as::<Ergebnisliste>(&bytes) else {
            continue;
        };
        if dsv::write(&gelesen.liste, gelesen.version).is_err() {
            assert!(!gelesen.diagnostics.is_empty(), "{}", path.display());
        }
    }
}

#[test]
fn dokumente_bleiben_bytegleich() {
    for path in fixtures() {
        let bytes = std::fs::read(&path).unwrap();
        let document = Document::parse(&bytes).unwrap();
        let joined: String = document.lines().flat_map(|line| [line.text, line.ending]).collect();
        assert_eq!(joined.as_bytes(), bytes, "{}", path.display());
        assert_eq!(document.as_bytes(), bytes, "{}", path.display());
    }
}

/// Beide Dateien füllen dasselbe Modell.
#[test]
fn ein_modell_fuer_beide_dateien() {
    let verein = read(VEREIN).liste;
    assert_eq!(verein.listenart.listenart(), Listenart::Vereinsergebnisliste);
    assert_eq!(verein.personen.len(), 3);
    assert_eq!(verein.personen[0].verein.name, "SV Musterstadt");
    assert_eq!(verein.personen[0].nationen, ["GER", "POL", "UKR"]);
    assert_eq!(verein.staffeln[0].klasse, Some(Wertungsklasse::jahrgang(2008, 2010)));
    assert_eq!(verein.staffeln[0].starts[0].platzierungen.len(), 2);
    assert_eq!(verein.staffeln[0].starts[0].besetzung.len(), 4);
    assert_eq!(verein.staffeln[2].starts[0].disqualifiziert, Some(Disqualifiziert::Position(3)));
    assert_eq!(verein.staffeln[1].starts[0].disqualifiziert, Some(Disqualifiziert::Staffel));

    let protokoll = read(STAFFEL).liste;
    assert_eq!(protokoll.listenart.listenart(), Listenart::Wettkampfergebnisliste);
    assert!(protokoll.staffeln.iter().all(|staffel| staffel.klasse.is_none()));
    assert!(protokoll.staffeln.iter().any(|staffel| !staffel.starts[0].abloesen.is_empty()));
}

/// Beim Wechsel der Listenart meldet `write` jede Angabe ohne Platz.
#[test]
fn wechsel_der_listenart_meldet_verluste() {
    let mut liste = read(VEREIN).liste;
    liste.personen[1].starts.clear();
    assert!(dsv::write(&liste, Version::Dsv8).is_ok());

    liste.listenart = Ergebnisart::Wettkampfergebnisliste;
    let paths = |liste: &Ergebnisliste| -> Vec<(Code, String)> {
        dsv::check(liste, Version::Dsv8)
            .into_iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| (d.code, d.path.unwrap_or_default()))
            .collect()
    };
    assert_eq!(
        paths(&liste),
        [
            (Code::NotInListenart, "personen[1]".to_owned()),
            (Code::NotInListenart, "staffeln[0].klasse.typ".to_owned()),
            (Code::NotInListenart, "staffeln[1].klasse.typ".to_owned()),
            (Code::NotInListenart, "staffeln[2].klasse.typ".to_owned()),
        ]
    );

    // Zurück bleibt eine Datei, die sich als Protokoll schreiben lässt.
    liste.personen.remove(1);
    for staffel in &mut liste.staffeln {
        staffel.klasse = None;
    }
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert_eq!(read(datei.text()).liste, liste);

    // Andersherum fehlen die Klassen, und fremde Vereine haben keinen Platz.
    let mut liste = read(STAFFEL).liste;
    liste.listenart = Ergebnisart::Vereinsergebnisliste;
    let codes = paths(&liste);
    assert!(codes.iter().any(|(code, path)| {
        *code == Code::MissingRequiredField && path == "staffeln[0].klasse.typ"
    }));
    let mut fremd = read(VEREIN).liste;
    fremd.personen[0].verein.kennzahl = Some(99);
    assert_eq!(paths(&fremd), [(Code::NotInListenart, "personen[0].verein".to_owned())]);
}

/// Jedes Feld einmal verfälscht: Entweder steht der Rohtext unter `losses`, oder `write`
/// verweigert aus einem anderen Grund. Still verloren geht nichts.
#[test]
fn verfaelschte_felder_gehen_nicht_still_verloren() {
    for original in [VEREIN, STAFFEL] {
        let lines: Vec<&str> = original.lines().collect();
        for (number, line) in lines.iter().enumerate().skip(1) {
            let Some((name, fields)) = line.split_once(':') else {
                continue;
            };
            if name == "FORMAT" {
                continue;
            }
            let fields: Vec<&str> = fields.strip_suffix(';').unwrap().split(';').collect();
            for position in 0..fields.len() {
                let mut fields = fields.clone();
                fields[position] = "§§§";
                let changed = format!("{name}:{};", fields.join(";"));
                let mut lines = lines.clone();
                lines[number] = &changed;

                let gelesen = read(&lines.join("\n"));
                match dsv::write(&gelesen.liste, gelesen.version) {
                    Err(_) => assert!(!gelesen.diagnostics.is_empty(), "{changed}"),
                    // Freier Text darf alles enthalten, muss dann aber wieder dastehen.
                    Ok(file) => assert!(file.text().contains("§§§"), "{changed}"),
                }
            }
        }
    }
}

#[test]
fn leeres_pflichtfeld_wird_kein_unterlassungswert() {
    let text = VEREIN.replace("PERSON:Muster, Mia;100010;", "PERSON:Muster, Mia;;");
    let gelesen = read(&text);
    assert_eq!(gelesen.liste.personen[0].dsv_id, None);
    assert_eq!(gelesen.liste.losses.len(), 1);
    assert_eq!(gelesen.liste.losses[0].path.as_deref(), Some("personen[0].dsvId"));
    let befund = gelesen.diagnostics.iter().find(|d| d.severity == Severity::Error).unwrap();
    assert_eq!(befund.code, Code::MissingRequiredField);
    assert!(befund.data_lost);

    // Eine ausdrückliche 0 heißt „nicht bekannt“ und ist in Ordnung.
    let gelesen = read(&VEREIN.replace("PERSON:Muster, Mia;100010;", "PERSON:Muster, Mia;0;"));
    assert_eq!(gelesen.liste.personen[0].dsv_id, None);
    assert!(gelesen.is_complete());
}

/// Eine Klasse, die in der Datei etwas anderes hieße, wird abgelehnt statt umgedeutet.
#[test]
fn klasse_mit_eigener_bedeutung_in_der_datei() {
    let mut liste = read(VEREIN).liste;
    liste.wettkaempfe[0].wertungen[0].klasse =
        Wertungsklasse::Jahrgang { von: Some(0), bis: Some(2012) };
    let fehler = dsv::write(&liste, Version::Dsv8).unwrap_err();
    let befund = fehler.diagnostics().iter().find(|d| d.severity == Severity::Error).unwrap();
    assert_eq!(befund.code, Code::InvalidValue);
    assert_eq!(befund.path.as_deref(), Some("wettkaempfe[0].wertungen[0].klasse.von"));
}

#[test]
fn widerspruechliche_zeilen() {
    let text = VEREIN.replace(
        "STAFFELERGEBNIS:9001;4;E;8;1;00:04:30,84",
        "STAFFELERGEBNIS:9001;4;E;8;1;00:04:30,85",
    );
    let gelesen = read(&text);
    assert!(gelesen.diagnostics.iter().any(|d| d.code == Code::ConflictingRows && d.data_lost));
    assert_eq!(gelesen.liste.staffeln[0].starts[0].platzierungen.len(), 1);
    assert_eq!(gelesen.liste.losses[0].field, None);
}

/// Codes ab DSV8 lassen sich nicht als DSV7 schreiben.
#[test]
fn dsv8_codes_in_dsv7() {
    let liste = read(VEREIN).liste;
    let fehler = dsv::write(&liste, Version::Dsv7).unwrap_err();
    let codes: Vec<_> = fehler
        .diagnostics()
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| (d.code, d.path.as_deref().unwrap_or_default()))
        .collect();
    assert!(codes.contains(&(Code::NotInVersion, "wettkaempfe[6].ausuebung")));
    assert!(codes.iter().all(|(code, _)| *code == Code::NotInVersion), "{codes:?}");
}

#[test]
fn viele_befunde_bleiben_begrenzt() {
    let mut text = String::from("FORMAT:Vereinsergebnisliste;8;\n");
    text.push_str(&"QUATSCH:1;\n".repeat(5000));
    let gelesen = read(&text);
    assert!(gelesen.diagnostics.len() < 2100);
    assert_eq!(gelesen.liste.losses.len(), 1000);
    assert!(gelesen.has_errors() && !gelesen.is_complete());
    assert_eq!(gelesen.diagnostics.last().map(|d| d.code), Some(Code::TooManyDiagnostics));
}

#[cfg(feature = "serde")]
#[test]
fn json_ergibt_dasselbe_modell() {
    for text in [VEREIN, STAFFEL] {
        let liste = read(text).liste;
        let json = serde_json::to_string(&liste).unwrap();
        assert!(!json.contains("null"));
        assert_eq!(serde_json::from_str::<Ergebnisliste>(&json).unwrap(), liste);
    }
    // Ein inzwischen bekannter Code bekommt seinen Namen.
    let technik: dsv::Technik = serde_json::from_str("\"unbekannt:R\"").unwrap();
    assert_eq!(technik, dsv::Technik::Ruecken);
    assert!(serde_json::from_str::<dsv::Technik>("\"rueken\"").is_err());
}

mod beliebige_eingabe {
    use proptest::prelude::*;

    proptest! {
        /// Beliebige Bytes führen nie zu einem Absturz.
        #[test]
        fn bytes(data in proptest::collection::vec(any::<u8>(), 0..2000)) {
            let _ = dsv::read(&data);
            let _ = dsv::Document::parse(&data);
        }

        /// Fast gültige Dateien auch nicht, und was sich schreiben lässt, liest sich wieder.
        #[test]
        fn zeilen(rows in proptest::collection::vec("[A-Z]{0,3}(PERSON|WERTUNG|WETTKAMPF|STAFFEL|PNREAKTION|PERSONENERGEBNIS|ABSCHNITT)?:([0-9A-Z:,.;()* ü-]{0,40});?", 0..30)) {
            let text = format!("FORMAT:Vereinsergebnisliste;8;\n{}\nDATEIENDE", rows.join("\n"));
            let gelesen = dsv::read(&text).unwrap();
            if let Ok(file) = dsv::write(&gelesen.liste, gelesen.version) {
                prop_assert_eq!(dsv::read(file.text()).unwrap().liste, gelesen.liste);
            }
        }
    }
}
