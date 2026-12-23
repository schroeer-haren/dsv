//! Ergebnislisten: Rundreise über alle Fixtures, Verluste und der Wechsel der Listenart.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used, clippy::panic)]

mod gemeinsam;

use std::path::{Path, PathBuf};

use dsv::ergebnisliste::{Disqualifiziert, Ergebnisart, Vereinsbezug};
use dsv::{
    DiagnosticCode, Document, Ergebnisliste, Kennzahl, Language, Listenart, ReadError, Reading,
    Severity, Version, Wertungsklasse, Zeit,
};

use gemeinsam::Geordnet;

const VEREIN: &str = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
const STAFFEL: &str = include_str!("../../../test/fixtures/synth/ergebnis-dsv8.dsv8");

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
            Err(ReadError::WrongListenart { .. }) => continue,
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
        let erwartet = gelesen.liste.clone().geordnet();
        if wieder.liste != erwartet {
            panic!("{name}: {}", first_difference(&erwartet, &wieder.liste));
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
    let paths = |liste: &Ergebnisliste| -> Vec<(DiagnosticCode, String)> {
        dsv::check(liste, Version::Dsv8)
            .into_iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| (d.code, d.path.unwrap_or_default()))
            .collect()
    };
    assert_eq!(
        paths(&liste),
        [
            (DiagnosticCode::NotInListenart, "personen[1]".to_owned()),
            (DiagnosticCode::NotInListenart, "staffeln[0].klasse.typ".to_owned()),
            (DiagnosticCode::NotInListenart, "staffeln[1].klasse.typ".to_owned()),
            (DiagnosticCode::NotInListenart, "staffeln[2].klasse.typ".to_owned()),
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
        *code == DiagnosticCode::MissingRequiredField && path == "staffeln[0].klasse.typ"
    }));
    let mut fremd = read(VEREIN).liste;
    fremd.personen[0].verein.kennzahl = dsv::Kennzahl::new(99);
    assert_eq!(paths(&fremd), [(DiagnosticCode::NotInListenart, "personen[0].verein".to_owned())]);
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
                    // Aus „§§§“ als Ort entsteht kein Dateiname; das merkt erst das Schreiben.
                    Err(error) => assert!(
                        !gelesen.diagnostics.is_empty()
                            || error
                                .diagnostics()
                                .iter()
                                .any(|d| d.element.as_deref() == Some(name)),
                        "{changed}"
                    ),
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
    assert_eq!(befund.code, DiagnosticCode::MissingRequiredField);
    assert!(befund.data_lost);

    // Eine ausdrückliche 0 heißt „nicht bekannt“ und ist in Ordnung.
    let gelesen = read(&VEREIN.replace("PERSON:Muster, Mia;100010;", "PERSON:Muster, Mia;0;"));
    assert_eq!(gelesen.liste.personen[0].dsv_id, None);
    assert!(gelesen.is_complete());
}

/// Ein leerer unbekannter Grund stünde als leeres Feld da, und das heißt „gewertet“.
#[test]
fn leerer_code_wird_nicht_zu_keiner_angabe() {
    let mut liste = read(VEREIN).liste;
    let start = &mut liste.personen[0].starts[0];
    start.nichtwertung = Some(dsv::Nichtwertung::from_code("", Version::Dsv8));
    let errors = write_errors(&liste);
    let path = "personen[0].starts[0].nichtwertung".to_owned();
    assert!(errors.contains(&(DiagnosticCode::UnknownCode, path)), "{errors:?}");
}

/// Eine Klasse, die in der Datei etwas anderes hieße, wird abgelehnt statt umgedeutet.
#[test]
fn klasse_mit_eigener_bedeutung_in_der_datei() {
    let mut liste = read(VEREIN).liste;
    liste.wettkaempfe[0].wertungen[0].klasse =
        Wertungsklasse::Jahrgang { von: Some(0), bis: Some(2012) };
    let fehler = dsv::write(&liste, Version::Dsv8).unwrap_err();
    let befund = fehler.diagnostics().iter().find(|d| d.severity == Severity::Error).unwrap();
    assert_eq!(befund.code, DiagnosticCode::InvalidValue);
    assert_eq!(befund.path.as_deref(), Some("wettkaempfe[0].wertungen[0].klasse.von"));
    assert_eq!((befund.value.as_deref(), befund.expected.as_deref()), (Some("0"), Some("1..9999")));

    liste.wettkaempfe[0].wertungen[0].klasse =
        Wertungsklasse::Jahrgang { von: Some(2012), bis: Some(9999) };
    let path = "wettkaempfe[0].wertungen[0].klasse.bis".to_owned();
    assert_eq!(write_errors(&liste), [(DiagnosticCode::InvalidValue, path)]);
}

/// Vertippt hinter einem Vermerk ist so schlimm wie vertippt am Zeilenanfang.
#[test]
fn vertipptes_element_steht_immer_unter_losses() {
    for vermerk in ["", "(* neu *) "] {
        let row = format!("{vermerk}PERSOM:Neu, Pia;0;9;W;2012;;;;;");
        let gelesen = read(&VEREIN.replace("DATEIENDE", &format!("{row}\r\nDATEIENDE")));
        assert_eq!(gelesen.liste.losses.len(), 1, "{row}");
        let befund = gelesen.diagnostics.iter().find(|d| d.severity == Severity::Error).unwrap();
        assert_eq!(befund.code, DiagnosticCode::UnknownElement);
        assert!(befund.message(Language::De).contains("„PERSOM“ ist kein bekanntes Element"));
    }
}

/// Echte Protokolle enthalten zu kurze DSV-IDs. Aufgefüllt sähen sie richtig aus und könnten
/// jemand anderem gehören; deshalb bleiben sie, wie sie sind, mit einer Warnung.
#[test]
fn zu_kurze_dsv_id_bleibt_unveraendert() {
    for id in ["12345", "012345"] {
        let person = format!("PERSON:Muster, Mia;{id};");
        let gelesen = read(&VEREIN.replace("PERSON:Muster, Mia;100010;", &person));
        assert_eq!(gelesen.liste.personen[0].dsv_id, Some(12_345));
        let datei = dsv::write(&gelesen.liste, gelesen.version).unwrap();
        assert!(datei.text().contains("PERSON:Muster, Mia;12345;"));
        for diagnostics in [&gelesen.diagnostics[..], datei.diagnostics()] {
            let befund = diagnostics.iter().find(|d| d.field.as_deref() == Some("dsvId")).unwrap();
            assert_eq!(
                (befund.code, befund.severity),
                (DiagnosticCode::ImplausibleValue, Severity::Warning)
            );
        }
    }
}

#[test]
fn widerspruechliche_zeilen() {
    let text = VEREIN.replace(
        "STAFFELERGEBNIS:9001;4;E;8;1;00:04:30,84",
        "STAFFELERGEBNIS:9001;4;E;8;1;00:04:30,85",
    );
    let gelesen = read(&text);
    assert!(
        gelesen
            .diagnostics
            .iter()
            .any(|d| d.code == DiagnosticCode::ConflictingRows && d.data_lost)
    );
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
    assert!(codes.contains(&(DiagnosticCode::NotInVersion, "wettkaempfe[6].ausuebung")));
    assert!(codes.iter().all(|(code, _)| *code == DiagnosticCode::NotInVersion), "{codes:?}");
}

#[test]
fn viele_befunde_bleiben_begrenzt() {
    let mut text = String::from("FORMAT:Vereinsergebnisliste;8;\n");
    text.push_str(&"QUATSCH:1;\n".repeat(5000));
    let gelesen = read(&text);
    assert!(gelesen.diagnostics.len() < 2100);
    // Tausend einzelne und ein Sammeleintrag für den Rest.
    assert_eq!(gelesen.liste.losses.len(), 1001);
    assert!(gelesen.has_errors() && !gelesen.is_complete());
    assert_eq!(
        gelesen.diagnostics.last().map(|d| d.code),
        Some(DiagnosticCode::TooManyDiagnostics)
    );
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

/// Wer die aufgeführten Verluste abarbeitet, stößt noch auf den Rest.
#[test]
fn abgeschnittene_verluste_verhindern_das_schreiben() {
    let mut text = VEREIN.to_owned();
    text.push_str(&"QUATSCH:1;\r\n".repeat(1500));
    let mut liste = read(&text).liste;
    let rest = liste.losses.last().unwrap();
    assert_eq!((rest.further, rest.value.as_str()), (Some(500), ""));

    liste.losses.retain(|loss| loss.further.is_some());
    let fehler = dsv::write(&liste, Version::Dsv8).unwrap_err();
    let befund = &fehler.diagnostics()[0];
    assert_eq!(befund.code, DiagnosticCode::DataLost);
    assert!(befund.message(Language::De).contains("500 weitere Angaben"));

    liste.losses.clear();
    assert!(dsv::write(&liste, Version::Dsv8).is_ok());
}

/// Was in FORMAT und DATEIENDE zu viel steht, hat im Modell keinen Platz.
#[test]
fn inhalt_im_rahmen_geht_nicht_verloren() {
    let format = "FORMAT:Vereinsergebnisliste;8;";
    for (from, to, lost) in [
        (format, "FORMAT:Vereinsergebnisliste;8;rest;", "rest"),
        ("DATEIENDE", "DATEIENDE:rest;", "rest"),
        ("DATEIENDE", "FORMAT:Vereinsergebnisliste;7;\r\nDATEIENDE", "Vereinsergebnisliste;7"),
    ] {
        let gelesen = read(&VEREIN.replace(from, to));
        assert_eq!(gelesen.liste.losses.len(), 1, "{to}");
        assert_eq!(gelesen.liste.losses[0].value, lost);
        assert!(gelesen.diagnostics.iter().any(|d| d.severity != Severity::Info), "{to}");
    }
    // Ohne Inhalt sagt der Doppelpunkt nichts.
    assert!(read(&VEREIN.replace("DATEIENDE", "DATEIENDE:")).is_complete());
}

/// Die Norm empfiehlt, Ziele zuerst zu nennen. Umgekehrt entsteht dasselbe Modell, mit einem
/// Hinweis je Paar von Elementen.
#[test]
fn verweis_vor_dem_ziel_ist_ein_hinweis() {
    let early = |text: &str, element: &str| {
        let prefix = format!("{element}:");
        let (moved, rest): (Vec<_>, Vec<_>) =
            text.lines().partition(|line| line.starts_with(&prefix));
        let end = rest.len() - 1;
        let text = [&rest[..end], &moved, &rest[end..]].concat().join("\n");
        let gelesen = read(&text);
        let mut found: Vec<_> = gelesen
            .diagnostics
            .iter()
            .filter(|d| d.code == DiagnosticCode::ReferenceBeforeTarget)
            .map(|d| {
                assert_eq!((d.severity, d.expected.as_deref()), (Severity::Info, Some(element)));
                d.element.clone().unwrap()
            })
            .collect();
        found.sort();
        found
    };
    let times = ["PERSONENERGEBNIS", "PNREAKTION", "PNZWISCHENZEIT"];
    assert_eq!(early(VEREIN, "PERSON"), times);
    let times = ["STABLOESE", "STAFFELERGEBNIS", "STAFFELPERSON", "STZWISCHENZEIT"];
    assert_eq!(early(VEREIN, "STAFFEL"), times);
    // Zeiten und Besetzung verweisen hier auf die Person oder Staffel, nicht auf das Ergebnis.
    assert_eq!(early(VEREIN, "PERSONENERGEBNIS"), [""; 0]);
    assert_eq!(
        read(VEREIN)
            .diagnostics
            .iter()
            .filter(|d| d.code == DiagnosticCode::ReferenceBeforeTarget)
            .count(),
        0
    );
    // Die Staffel kommt von einem Verein ohne Kennzahl; sein Name ist kein eindeutiges Ziel.
    assert_eq!(early(STAFFEL, "VEREIN"), ["PNERGEBNIS"]);
    assert_eq!(early(STAFFEL, "WERTUNG"), ["PNERGEBNIS", "STERGEBNIS"]);
    let all = [
        "PNERGEBNIS",
        "PNREAKTION",
        "PNZWISCHENZEIT",
        "STABLOESE",
        "STAFFELPERSON",
        "STERGEBNIS",
        "STZWISCHENZEIT",
        "WERTUNG",
    ];
    assert_eq!(early(STAFFEL, "WETTKAMPF"), all);
    let times = ["STABLOESE", "STAFFELPERSON", "STZWISCHENZEIT"];
    assert_eq!(early(STAFFEL, "STERGEBNIS"), times);
}

/// Hinter einem Kommentar zählt die Schreibweise des Namens nicht. Was dort unklar bleibt, steht
/// in `losses`; was ganz gestrichen ist, nicht.
#[test]
fn element_hinter_einem_kommentar_verschwindet_nicht() {
    let with = |row: &str| read(&VEREIN.replace("DATEIENDE", &format!("{row}\r\nDATEIENDE")));
    let original = read(VEREIN);
    let gelesen = with("(* neu *) Person:Neu, Pia;0;9;W;2012;;;;;");
    assert!(gelesen.is_complete());
    assert_eq!(gelesen.liste.personen.len(), original.liste.personen.len() + 1);

    let gelesen = with("(* weg *) PERSON:Neu, Pia;0;9;W;2012;;;;; *)");
    assert_eq!(gelesen.liste.losses.len(), 1);
    assert_eq!(gelesen.liste.losses[0].element, "PERSON");
    let befund = gelesen.diagnostics.iter().find(|d| d.code == DiagnosticCode::MalformedComment);
    assert!(befund.is_some_and(|befund| befund.data_lost));
    assert!(dsv::write(&gelesen.liste, gelesen.version).is_err());

    let gelesen = with("(* (* weg *) PERSON:Neu, Pia;0;9;W;2012;;;;; *)");
    assert_eq!(gelesen.liste, original.liste);
}

/// Am Rand verschwindet nur Leerraum, den auch der Leser entfernt.
#[test]
fn verbotene_zeichen_am_rand_fallen_auf() {
    let mut liste = read(VEREIN).liste;
    let name = liste.personen[0].name.clone();
    for (rand, code_point) in [("\n", "U+000A"), ("\u{85}", "U+0085"), ("\t", "U+0009")] {
        liste.personen[0].name = format!("{name}{rand}");
        let fehler = dsv::write(&liste, Version::Dsv8).unwrap_err();
        let befund = fehler
            .diagnostics()
            .iter()
            .find(|d| d.code == DiagnosticCode::ForbiddenCharacter)
            .unwrap();
        assert_eq!(befund.value.as_deref(), Some(code_point));
        assert_eq!(befund.path.as_deref(), Some("personen[0].name"));
    }
    liste.personen[0].name = format!("\u{feff} {name}\u{a0}");
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert_eq!(read(datei.text()).liste.personen[0].name, name);
}

/// Die Norm verlangt alle Mitglieder einer Staffel oder keins; keine echte Datei weicht ab.
#[test]
fn unvollstaendige_staffel_wird_nicht_geschrieben() {
    let mut liste = read(VEREIN).liste;
    liste.staffeln[0].starts[0].besetzung.pop();
    liste.staffeln[0].starts[0].zwischenzeiten.clear();
    liste.staffeln[0].starts[0].abloesen.clear();
    let [(code, _)] = write_errors(&liste).try_into().unwrap();
    assert_eq!(code, DiagnosticCode::IncompleteRelay);
    liste.staffeln[0].starts[0].besetzung.clear();
    assert_eq!(write_errors(&liste), []);
}

/// Zeilenenden vom alten Mac ergeben dasselbe Modell, mit einem einzigen Befund.
#[test]
fn liest_einzelne_cr_als_zeilenende() {
    let endings = |gelesen: &Reading<Ergebnisliste>| {
        let code = DiagnosticCode::UnexpectedLineEnding;
        gelesen.diagnostics.iter().filter(|d| d.code == code).map(|d| d.line).collect::<Vec<_>>()
    };
    let original = read(VEREIN);
    let gelesen = read(&VEREIN.replace("\r\n", "\r"));
    assert_eq!(endings(&gelesen), [Some(1)]);
    assert_eq!(gelesen.liste, original.liste);

    // Auch hinter einem Kommentar verschwindet nichts.
    let person = "(* x *)\rPERSON:Neu, Pia;0;9;W;2012;;;;;\r\nDATEIENDE";
    let gelesen = read(&VEREIN.replace("DATEIENDE", person));
    assert_eq!(endings(&gelesen).len(), 1);
    assert_eq!(gelesen.liste.personen.len(), original.liste.personen.len() + 1);
    // Ein überzähliges CR am Zeilenende schadet nicht, gehört aber nicht dahin.
    let gelesen = read(&VEREIN.replace("\r\n", "\r\r\n"));
    assert_eq!(endings(&gelesen), [Some(1)]);
    assert_eq!(gelesen.liste, original.liste);
}

/// Die Fehler, die `write` meldet, als Code und Pfad.
fn write_errors(liste: &Ergebnisliste) -> Vec<(DiagnosticCode, String)> {
    dsv::check(liste, Version::Dsv8)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| (d.code, d.path.unwrap_or_default()))
        .collect()
}

#[test]
fn platz_ohne_zeit_ist_eine_vergessene_zeit() {
    let mut liste = read(VEREIN).liste;
    let start = &mut liste.personen[0].starts[0];
    assert_eq!((start.platzierungen[0].platz, &start.nichtwertung), (Some(1), &None));
    start.endzeit = None;
    let path = "personen[0].starts[0].endzeit".to_owned();
    assert_eq!(write_errors(&liste), [(DiagnosticCode::ConditionalFieldRequired, path.clone())]);
    liste.personen[0].starts[0].endzeit = Zeit::from_hundredths(0);
    assert_eq!(write_errors(&liste), [(DiagnosticCode::ConditionalFieldRequired, path.clone())]);

    // In einer fremden Datei ist es ein Hinweis auf ihren Mangel, kein Verlust.
    let gelesen = read(&VEREIN.replace("1;1;V;1;1;00:01:02,11", "1;1;V;1;1;00:00:00,00"));
    let befund = gelesen.diagnostics.iter().find(|d| d.path.as_ref() == Some(&path)).unwrap();
    assert_eq!(
        (befund.severity, befund.line, befund.data_lost),
        (Severity::Warning, Some(49), false)
    );
}

#[test]
fn fehlender_platz_ohne_grund_ist_eine_warnung() {
    let mut liste = read(VEREIN).liste;
    for platz in [None, Some(0)] {
        liste.personen[0].starts[0].platzierungen[0].platz = platz;
        let datei = dsv::write(&liste, Version::Dsv8).unwrap();
        let befund = datei
            .diagnostics()
            .iter()
            .find(|d| d.path.as_deref() == Some("personen[0].starts[0].platzierungen[0].platz"));
        assert_eq!(befund.map(|d| d.severity), Some(Severity::Warning));
    }
    // Mit Grund ist die 0 genau richtig.
    liste.personen[0].starts[1].platzierungen[0].platz = Some(0);
    assert!(dsv::write(&liste, Version::Dsv8).is_ok());
}

/// Was der eigene Leser als Widerspruch verwürfe, schreibt `write` nicht.
#[test]
fn doppelte_und_unmoegliche_angaben() {
    let original = read(VEREIN).liste;
    let errors = |change: &dyn Fn(&mut Ergebnisliste)| {
        let mut liste = original.clone();
        change(&mut liste);
        write_errors(&liste)
    };
    let staffel = |list: &str, field: &str| format!("staffeln[0].starts[0].{list}[1].{field}");
    let duplicate = |path: String| vec![(DiagnosticCode::DuplicateEntry, path)];
    let invalid = |path: String| vec![(DiagnosticCode::InvalidValue, path)];

    assert_eq!(
        errors(&|l| l.staffeln[0].starts[0].besetzung[1].position = 1),
        duplicate(staffel("besetzung", "position"))
    );
    assert_eq!(
        errors(&|l| l.staffeln[0].starts[0].abloesen[1].position = 2),
        duplicate(staffel("abloesen", "position"))
    );
    assert_eq!(
        errors(&|l| {
            let zeiten = &mut l.staffeln[0].starts[0].zwischenzeiten;
            zeiten[1] = zeiten[0].clone();
        }),
        duplicate(staffel("zwischenzeiten", "meter"))
    );
    assert_eq!(
        errors(&|l| {
            let zeiten = &mut l.personen[0].starts[0].zwischenzeiten;
            zeiten.push(zeiten[0].clone());
        }),
        duplicate("personen[0].starts[0].zwischenzeiten[1].meter".to_owned())
    );

    for position in [0, 5, 99] {
        assert_eq!(
            errors(&|l| l.staffeln[0].starts[0].besetzung[1].position = position),
            invalid(staffel("besetzung", "position"))
        );
        assert_eq!(
            errors(&|l| {
                let start = &mut l.staffeln[2].starts[0];
                start.disqualifiziert = Some(Disqualifiziert::Position(position));
            }),
            invalid("staffeln[2].starts[0].disqualifiziert".to_owned())
        );
    }
}

/// In der Vereinsergebnisliste steht der Verein nur einmal; schon ein anderer Name ginge
/// verloren.
#[test]
fn abweichender_vereinsname_in_der_vereinsliste() {
    let mut liste = read(VEREIN).liste;
    liste.personen[1].verein.name = "SV Anders".to_owned();
    assert_eq!(
        write_errors(&liste),
        [(DiagnosticCode::NotInListenart, "personen[1].verein".to_owned())]
    );
}

/// Ein überzähliges Feld macht aus den übrigen Befunden der Zeile keine Verluste.
#[test]
fn nur_die_verlorene_angabe_gilt_als_verloren() {
    let gelesen = read(&VEREIN.replace(
        "KAMPFGERICHT:1;SCH;Richter, R1;SV Musterstadt;",
        "KAMPFGERICHT:1;XYZ;Richter, R1;SV Musterstadt;rest;",
    ));
    let lost = |code| gelesen.diagnostics.iter().find(|d| d.code == code).unwrap().data_lost;
    assert!(lost(DiagnosticCode::UnexpectedFieldCount));
    assert!(!lost(DiagnosticCode::UnknownCode));
}

/// Viermal so viele Zeilen dürfen nicht sechzehnmal so lange dauern.
#[test]
fn laufzeit_waechst_mit_der_groesse_nicht_mit_ihrem_quadrat() {
    type Rows = fn(usize) -> String;
    // Unbekannte Wettkampfarten umgehen die Grenze von 999 Nummern.
    let cases: [(&str, Rows); 5] = [
        ("Starts einer Person", |i| {
            format!(
                "PNERGEBNIS:{};X{};1;1;;A, B;1;1;W;2000;;V;1;00:01:00,00;;;;;;",
                i % 999,
                i / 999
            )
        }),
        ("Personen mit gleicher Kennung", |i| {
            format!("PNERGEBNIS:1;V;1;1;;Person {i};1;1;W;2000;;V;1;00:01:00,00;;;;;;")
        }),
        ("Zwischenzeiten eines Starts", |i| format!("PNZWISCHENZEIT:1;1;V;{i};00:00:30,00;")),
        ("Wertungen eines Starts", |i| {
            format!("PNERGEBNIS:1;V;{i};1;;A, B;1;1;W;2000;;V;1;00:01:00,00;;;;;;")
        }),
        ("Verweise ohne Art", |i| format!("WETTKAMPF:1;X{i};1;1;50;F;GL;W;SW;{};;", 2 + i % 900)),
    ];
    let seconds = |rows: Rows, count: usize| {
        let mut text =
            String::from("FORMAT:Wettkampfergebnisliste;8;\nWETTKAMPF:1;V;1;1;50;F;GL;W;SW;;;\n");
        text.push_str("PNERGEBNIS:1;V;0;1;;A, B;1;1;W;2000;;V;1;00:01:00,00;;;;;;\n");
        for i in 1..=count {
            text.push_str(&rows(i));
            text.push('\n');
        }
        // Der schnellste von mehreren Läufen ist am wenigsten gestört.
        let run = || {
            let start = std::time::Instant::now();
            assert!(dsv::read(&text).is_ok());
            start.elapsed().as_secs_f64()
        };
        (0..5).map(|_| run()).fold(f64::INFINITY, f64::min)
    };
    for (name, rows) in cases {
        let (small, large) = (seconds(rows, 2_000), seconds(rows, 8_000));
        let factor = large / small;
        println!("{name}: {:.0} ms, Faktor {factor:.1}", large * 1000.0);
        assert!(factor < 9.0, "{name}: viermal so viele Zeilen dauern {factor:.1}-mal so lange");
    }
}

/// Verändert gültige Dateien und prüft: Was `write` annimmt, liest sich fehlerfrei und mit
/// demselben Modell wieder. Der Zufall ist fest, damit ein Fund wiederkommt.
#[test]
fn veraenderte_dateien_ueberstehen_die_rundreise() {
    // Ohne `0000` als Grenze einer Wertungsklasse: Das ist ein bekannter Fehler (P3).
    const VALUES: [&str; 25] = [
        "",
        "0",
        "0000",
        "1",
        "2",
        "3",
        "4",
        "10",
        "25",
        "100+",
        "2008",
        "9999",
        "A",
        "J",
        "JG",
        "AK",
        "V",
        "E",
        "F",
        "N",
        "DS",
        "GER",
        "00:00:00,00",
        "00:01:00,50",
        "SV Änders & Co. (*",
    ];
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state >> 33).unwrap() % limit
    };

    let (mut written, runs) = (0, 6000);
    for run in 0..runs {
        let original = if run % 2 == 0 { VEREIN } else { STAFFEL };
        let mut lines: Vec<String> = original.lines().map(str::to_owned).collect();
        for _ in 0..=random(3) {
            let (at, other) = (random(lines.len()), random(lines.len()));
            match random(8) {
                0 => drop(lines.remove(at)),
                1 => lines.insert(other, lines[at].clone()),
                2 => lines.swap(at, other),
                _ => {
                    let mut fields: Vec<&str> = lines[at].split(';').collect();
                    let field = random(fields.len());
                    if field > 0 {
                        fields[field] = VALUES[random(VALUES.len())];
                        lines[at] = fields.join(";");
                    }
                }
            }
        }
        let text = lines.join("\r\n");
        let Ok(gelesen) = dsv::read_as::<Ergebnisliste>(&text) else { continue };
        let Ok(datei) = dsv::write(&gelesen.liste, gelesen.version) else { continue };
        written += 1;
        let wieder = read(datei.text());
        assert!(!wieder.has_errors() && wieder.is_complete(), "{:?}\n{text}", wieder.diagnostics);
        let erwartet = gelesen.liste.geordnet();
        if wieder.liste != erwartet {
            panic!("{}\n{text}", first_difference(&erwartet, &wieder.liste));
        }
    }
    println!("{written} von {runs} veränderten Dateien geschrieben");
    assert!(written > runs / 5, "nur {written} von {runs} geschrieben");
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

        /// Zeilen, die nach DSV aussehen, auch nicht.
        #[test]
        fn zeilen(rows in proptest::collection::vec("[A-Z]{0,3}(PERSON|WERTUNG|WETTKAMPF|STAFFEL|PNREAKTION|PERSONENERGEBNIS|ABSCHNITT)?:([0-9A-Z:,.;()* ü-]{0,40});?", 0..30)) {
            let text = format!("FORMAT:Vereinsergebnisliste;8;\n{}\nDATEIENDE", rows.join("\n"));
            let gelesen = dsv::read(&text).unwrap();
            let _ = dsv::write(&gelesen.liste, gelesen.version);
        }
    }
}

/// Jedes Ergebnis eines Protokolls steht danach bei genau einem Verein, und jede Liste lässt sich
/// schreiben, soweit das Protokoll selbst es zulässt.
#[test]
fn fuer_verein_ueber_alle_protokolle() {
    let (mut listen, mut ohne_klasse, mut neue_kennung, mut geteilt) = (0, 0, 0, 0);
    for path in fixtures() {
        let Ok(gelesen) = dsv::read_as::<Ergebnisliste>(std::fs::read(&path).unwrap()) else {
            continue;
        };
        let Reading { version, liste, .. } = gelesen;
        let name = path.display();
        let mut kennzahlen: Vec<_> = liste.vereine.iter().filter_map(|v| v.kennzahl).collect();
        kennzahlen.sort_unstable();
        kennzahlen.dedup();
        let (mut personen, mut staffeln) = (0, 0);
        for &kennzahl in &kennzahlen {
            let auszug = liste.fuer_verein(kennzahl, None).unwrap();
            geteilt += auszug.diagnostics.len();
            let eigene = auszug.liste;
            listen += 1;
            personen += eigene.personen.len();
            staffeln += eigene.staffeln.len();
            assert_eq!(eigene.listenart, Ergebnisart::Vereinsergebnisliste);
            assert_eq!(eigene.wettkaempfe, liste.wettkaempfe);
            assert!(eigene.losses.len() <= liste.losses.len(), "{name}");
            ohne_klasse += eigene.staffeln.iter().filter(|s| s.klasse.is_none()).count();
            neue_kennung += eigene
                .staffeln
                .iter()
                .filter(|s| liste.staffeln.iter().all(|alt| alt.id != s.id))
                .count();

            // Noch einmal ändert sich nichts.
            let noch_einmal = eigene.fuer_verein(kennzahl, None).unwrap();
            assert_eq!(noch_einmal.liste, eigene, "{name}");
            assert_eq!(noch_einmal.diagnostics, []);
            let befunde = dsv::check(&eigene, version);
            for code in [DiagnosticCode::NotInListenart, DiagnosticCode::AmbiguousReference] {
                let found = befunde.iter().find(|d| d.code == code);
                assert_eq!(found, None, "{name} {kennzahl}");
            }
        }
        let known = |v: &Vereinsbezug| {
            v.kennzahl.map_or_else(
                || liste.vereine.iter().any(|w| w.name == v.name && w.kennzahl.is_some()),
                |kennzahl| kennzahlen.contains(&kennzahl),
            )
        };
        assert_eq!(personen, liste.personen.iter().filter(|p| known(&p.verein)).count(), "{name}");
        assert_eq!(staffeln, liste.staffeln.iter().filter(|s| known(&s.verein)).count(), "{name}");
    }
    println!("{listen} Listen, {ohne_klasse} Staffeln ohne Klasse, {neue_kennung} neu nummeriert");
    assert!(listen > 100);
    // In einem Protokoll teilen sich zwei Vereine eine Kennzahl.
    assert_eq!(geteilt, 1);
}

#[test]
fn fuer_verein_trennt_startgemeinschaften() {
    let text = "FORMAT:Wettkampfergebnisliste;7;\r\n\
        ERZEUGER:Test;1;test@example.org;\r\n\
        VERANSTALTUNG:Test;Haren;25;HANDZEIT;\r\n\
        VERANSTALTER:SV Eins;\r\n\
        AUSRICHTER:SV Eins;Muster, Mia;;;;;;;mia@example.org;\r\n\
        ABSCHNITT:1;10.01.2027;09:00;N;\r\n\
        WETTKAMPF:1;E;1;1;50;F;GL;W;SW;;;\r\n\
        WETTKAMPF:2;E;1;4;50;F;GL;W;SW;;;\r\n\
        WETTKAMPF:3;E;1;4;50;R;GL;W;SW;;;\r\n\
        WERTUNG:1;E;1;JG;0;9999;W;Offen;\r\n\
        WERTUNG:2;E;2;JG;2012;2013;W;Jugend;\r\n\
        WERTUNG:2;E;3;JG;0;9999;W;Offen;\r\n\
        WERTUNG:3;E;4;JG;2012;2013;W;Jugend;\r\n\
        VEREIN:SV Eins;1001;9;GER;\r\n\
        VEREIN:SG Eins und Zwei;1002;9;GER;\r\n\
        PNERGEBNIS:1;E;1;1;;Eins, Eva;100001;1;W;2012;;SV Eins e.V.;1001;00:00:40,00;;;GER;;;\r\n\
        PNERGEBNIS:1;E;1;2;;Zwei, Zoe;100002;2;W;2012;;SG Eins und Zwei;1002;00:00:41,00;;;GER;;;\r\n\
        STERGEBNIS:2;E;2;1;;1;7;SG Eins und Zwei;1002;00:02:40,00;;;;\r\n\
        STERGEBNIS:2;E;3;1;;1;7;SG Eins und Zwei;1002;00:02:40,00;;;;\r\n\
        STERGEBNIS:3;E;4;1;;2;7;SG Eins und Zwei;1002;00:03:00,00;;;;\r\n\
        DATEIENDE\r\n";
    let nummer = |nummer| Kennzahl::new(nummer).unwrap();
    let protokoll = read(text).liste;
    assert_eq!(protokoll.losses, []);
    assert_eq!(protokoll.fuer_verein(nummer(0), None), None);
    assert_eq!(protokoll.fuer_verein(nummer(4711), None), None);

    // Der Verein bekommt nur, was unter seinem Namen gestartet ist.
    let verein = protokoll.fuer_verein(nummer(1001), None).unwrap().liste;
    assert_eq!(verein.personen.iter().map(|p| p.id).collect::<Vec<_>>(), [1]);
    assert_eq!(verein.staffeln, []);
    // Die Schreibweise am Ergebnis hätte in der Vereinsliste keinen Platz.
    assert_eq!(verein.personen[0].verein.name, "SV Eins");
    let datei = dsv::write(&verein, Version::Dsv7).unwrap();
    assert_eq!(read(datei.text()).liste, verein);

    // Verluste kommen mit, außer sie betreffen erkennbar nur einen anderen Verein.
    let mut mit_verlusten = protokoll.clone();
    let loss = read(&text.replacen("ABSCHNITT:1;", "ABSCHNITT:x;", 1)).liste.losses[0].clone();
    let paths = [None, Some("personen[1].dsvId"), Some("personen[1].verein.kennzahl")];
    mit_verlusten.losses = paths
        .into_iter()
        .chain([Some("veranstaltung.ort")])
        .map(|path| {
            let mut loss = loss.clone();
            loss.path = path.map(str::to_owned);
            loss
        })
        .collect();
    let paths = |kennzahl| -> Vec<_> {
        let losses = mit_verlusten.fuer_verein(nummer(kennzahl), None).unwrap().liste.losses;
        losses.into_iter().map(|loss| loss.path.unwrap_or_default()).collect()
    };
    assert_eq!(paths(1001), ["", "", "veranstaltung.ort"]);
    let eigene = ["", "personen[0].dsvId", "personen[0].verein.kennzahl", "veranstaltung.ort"];
    assert_eq!(paths(1002), eigene);

    let mut sg = protokoll.fuer_verein(nummer(1002), None).unwrap().liste;
    assert_eq!(sg.personen.iter().map(|p| p.id).collect::<Vec<_>>(), [2]);
    // Zwei Mannschaften mit derselben Kennung; die Vereinsliste braucht zwei.
    assert_eq!(
        sg.staffeln.iter().map(|s| (s.id, s.mannschaft)).collect::<Vec<_>>(),
        [(7, 1), (1, 2)]
    );
    // Die erste steht in zwei Klassen; welche gilt, sagt niemand.
    assert_eq!(sg.staffeln[0].klasse, None);
    let jugend = protokoll.wettkaempfe[1].wertungen[0].klasse.clone();
    assert_eq!(sg.staffeln[1].klasse.as_ref(), Some(&jugend));
    assert!(dsv::write(&sg, Version::Dsv7).is_err());
    sg.staffeln[0].klasse = Some(jugend);
    let datei = dsv::write(&sg, Version::Dsv7).unwrap();
    assert_eq!(read(datei.text()).liste, sg);
}

/// Ein Protokoll, in dem sich zwei Vereine die Kennzahl 1001 teilen.
fn geteilte_kennzahl() -> Ergebnisliste {
    let ergebnis = |id: u32, verein: &str| {
        format!(
            "PNERGEBNIS:1;E;1;{id};;Test, T{id};0;{id};W;2012;;{verein};00:00:4{id},00;;;GER;;;\r\n"
        )
    };
    let text = format!(
        "FORMAT:Wettkampfergebnisliste;7;\r\n\
         WETTKAMPF:1;E;1;1;50;F;GL;W;SW;;;\r\n\
         WERTUNG:1;E;1;JG;0;9999;W;Offen;\r\n\
         VEREIN:SV Eins;1001;9;GER;\r\n\
         VEREIN:SV Zwei;1001;9;GER;\r\n\
         {}{}{}{}DATEIENDE\r\n",
        ergebnis(1, "SV Eins;1001"),
        ergebnis(2, "SV Zwei;1001"),
        ergebnis(3, "SV Zwo;1001"),
        ergebnis(4, "SV Zwei;0"),
    );
    read(&text).liste
}

#[test]
fn fuer_verein_bei_geteilter_kennzahl() {
    let protokoll = geteilte_kennzahl();
    let kennzahl = Kennzahl::new(1001).unwrap();
    let auszug = |name| {
        let auszug = protokoll.fuer_verein(kennzahl, name)?;
        let ids: Vec<_> = auszug.liste.personen.iter().map(|p| p.id).collect();
        let befunde: Vec<_> = auszug
            .diagnostics
            .iter()
            .map(|d| (d.code, d.path.clone().unwrap(), d.message(Language::De)))
            .collect();
        Some((ids, befunde))
    };
    // Ohne Namen alle zusammen, mit Warnung.
    let (ids, befunde) = auszug(None).unwrap();
    assert_eq!(ids, [1, 2, 3]);
    let satz = "vereine[1].kennzahl: VEREIN, Vereinskennzahl: „1001“ ist mehrfach vergeben, \
                erwartet: SV Eins | SV Zwei.";
    let pfad = "vereine[1].kennzahl".to_owned();
    assert_eq!(befunde, [(DiagnosticCode::AmbiguousReference, pfad, satz.to_owned())]);

    let satz = "personen[2].verein.name: PNERGEBNIS, Verein: Der Verein „SV Zwo“ steht nicht in der \
                Liste der Vereine.";
    let pfad = "personen[2].verein.name".to_owned();
    let unbekannt = [(DiagnosticCode::UnknownVerein, pfad, satz.to_owned())];
    assert_eq!(auszug(Some("SV Eins")), Some((vec![1], unbekannt.to_vec())));
    assert_eq!(auszug(Some("SV Zwei")), Some((vec![2, 4], unbekannt.to_vec())));
    assert_eq!(auszug(Some("SV Zwo")), None);
}

#[test]
fn befunde_kuerzen_lange_werte() {
    let name = "Mustermann, Max ".repeat(1000);
    let text =
        format!("FORMAT:Vereinsergebnisliste;8;\r\nPERSON:{name};x;1;W;2010;;;;;\r\nDATEIENDE");
    let gelesen = read(&text.replace(";x;", &format!(";{name};")));
    let befund = gelesen.diagnostics.iter().find(|d| d.field.as_deref() == Some("dsvId")).unwrap();
    assert_eq!(befund.value.as_ref().unwrap().chars().count(), 200);
    assert!(befund.message(Language::De).chars().count() < 200);
    // Im Verlust bleibt der ganze Text, damit er sich nachtragen lässt.
    assert_eq!(gelesen.liste.losses[0].value.len(), name.trim().len());
}

/// Das Protokoll und die Vereinsliste prüfen Wettkämpfe und Klassen wie die Ausschreibung: Lesen
/// mit Warnung, und was dort nicht geschrieben wird, auch hier nicht.
#[test]
fn klassen_wie_in_der_ausschreibung() {
    use DiagnosticCode::{
        ConditionalFieldRequired, ContradictoryValue, ImplausibleValue, InvalidValue,
    };
    let zeile = |text: &str, start: &str, feld: usize, wert: &str| {
        let alt = text.lines().find(|line| line.starts_with(start)).unwrap();
        let mut fields: Vec<_> = alt.split(';').collect();
        fields[feld] = wert;
        text.replace(alt, &fields.join(";"))
    };
    let klasse = |text: &str, start: &str, typ: &str, von: &str, bis: &str| {
        let at = if start.starts_with("STAFFEL") { 2 } else { 3 };
        zeile(&zeile(&zeile(text, start, at, typ), start, at + 1, von), start, at + 2, bis)
    };
    let staffel = "WERTUNG:4;E;4;";
    let cases = [
        (klasse(VEREIN, staffel, "AK", "2010", ""), InvalidValue, true),
        (klasse(VEREIN, "STAFFEL:2;9002;", "AK", "2010", ""), InvalidValue, true),
        (klasse(VEREIN, staffel, "AK", "100", ""), InvalidValue, true),
        (klasse(VEREIN, "STAFFEL:2;9002;", "AK", "100", ""), InvalidValue, true),
        (zeile(VEREIN, "WETTKAMPF:4;E;", 3, ""), ConditionalFieldRequired, true),
        (klasse(VEREIN, staffel, "JG", "10", "12"), ImplausibleValue, true),
        (zeile(VEREIN, "WERTUNG:1;V;1;", 6, "M"), ContradictoryValue, false),
    ];
    let original = read(VEREIN);
    let known = |d: &dsv::Diagnostic| {
        original.diagnostics.iter().any(|o| (o.code, &o.path) == (d.code, &d.path))
    };
    for (text, code, sperrt) in cases {
        for listenart in ["Vereinsergebnisliste", "Wettkampfergebnisliste"] {
            // Ein Protokoll kennt die Klasse einer Staffel nicht.
            let protokoll = listenart == "Wettkampfergebnisliste";
            let mut gelesen = read(&text);
            if protokoll {
                gelesen.liste.listenart = Ergebnisart::Wettkampfergebnisliste;
                gelesen.liste.staffeln.clear();
            } else {
                let found: Vec<_> = gelesen.diagnostics.iter().filter(|d| !known(d)).collect();
                assert!(
                    found.iter().any(|d| (d.code, d.severity) == (code, Severity::Warning)),
                    "{code:?} {found:?}"
                );
                assert!(!gelesen.has_errors() && gelesen.is_complete());
            }
            if protokoll && !text.contains("STAFFEL:2;9002;AK;100+;") {
                continue;
            }
            let found = dsv::check(&gelesen.liste, Version::Dsv8);
            let severity = if sperrt { Severity::Error } else { Severity::Warning };
            assert!(
                found.iter().any(|d| (d.code, d.severity) == (code, severity)),
                "{listenart} {code:?} {found:?}"
            );
        }
    }
}

/// Ein Verein im Ausland gehört keinem deutschen Landesverband an.
#[test]
fn landesverband_im_ausland() {
    let gelesen = read(
        &VEREIN.replace("VEREIN:SV Musterstadt;1234;10;GER;", "VEREIN:SV Musterstadt;0;10;AUT;"),
    );
    let is_landesverband = |d: &&dsv::Diagnostic| {
        d.code == DiagnosticCode::ImplausibleValue
            && d.path.as_deref() == Some("vereine[0].landesverband")
    };
    let found = gelesen.diagnostics.iter().find(is_landesverband).unwrap();
    assert_eq!(found.severity, Severity::Warning);
    // Echte Protokolle verstoßen dagegen, und oft ist die Nation falsch: Schreiben geht trotzdem.
    assert!(found.message(Language::De).contains("oder die Nation ist falsch"));
    let mut liste = gelesen.liste;
    for listenart in [Ergebnisart::Vereinsergebnisliste, Ergebnisart::Wettkampfergebnisliste] {
        liste.listenart = listenart;
        let found = dsv::check(&liste, Version::Dsv8);
        assert_eq!(found.iter().find(is_landesverband).unwrap().severity, Severity::Warning);
    }
}

/// In beiden Richtungen ein Hinweis, und geschrieben wird die Reihenfolge der Norm.
#[test]
fn vertauschte_jahrgaenge_werden_geordnet() {
    let mut liste = read(VEREIN).liste;
    liste.wettkaempfe[0].wertungen[0].klasse = Wertungsklasse::jahrgang(2013, 2012);
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    let swapped = |found: &[dsv::Diagnostic]| {
        found.iter().filter(|d| d.code == DiagnosticCode::SwappedBounds).count()
    };
    assert_eq!(swapped(datei.diagnostics()), 1);
    assert!(datei.text().contains(";JG;2012;2013;"));
    let gelesen = read(&datei.text().replace(";JG;2012;2013;", ";JG;2013;2012;"));
    assert_eq!(swapped(&gelesen.diagnostics), 1);
    assert_eq!(gelesen.liste.wettkaempfe, liste.wettkaempfe);
}

/// Eine Zwischenzeit liegt auf der geschwommenen Strecke; an ihrem Ende ist noch erlaubt.
#[test]
fn zwischenzeiten_liegen_auf_der_strecke() {
    let original = read(VEREIN).liste;
    let found = |change: &dyn Fn(&mut Ergebnisliste)| {
        let mut liste = original.clone();
        change(&mut liste);
        let found = dsv::check(&liste, Version::Dsv8).into_iter();
        found
            .filter(|d| d.code == DiagnosticCode::ContradictoryValue)
            .filter(|d| d.field.as_deref() == Some("distanz"))
            .map(|d| (d.severity, d.expected.unwrap()))
            .collect::<Vec<_>>()
    };
    let person = original.personen.iter().position(|p| !p.starts[0].zwischenzeiten.is_empty());
    let staffel = original.staffeln.iter().position(|s| !s.starts[0].zwischenzeiten.is_empty());
    let (person, staffel) = (person.unwrap(), staffel.unwrap());
    let strecke = |starter, einzel| {
        move |liste: &mut Ergebnisliste| {
            for wettkampf in &mut liste.wettkaempfe {
                wettkampf.strecke.starter = starter;
                wettkampf.strecke.meter = einzel;
            }
        }
    };
    for (starter, einzel, meter, last) in [
        (Some(1), 100, 0, Some("1..100")),
        (Some(1), 100, 100, None),
        (Some(1), 100, 101, Some("1..100")),
        (Some(4), 100, 400, None),
        (Some(4), 100, 401, Some("1..400")),
        // Offen, wie weit es geht.
        (None, 100, 500, None),
        (Some(1), 0, 500, None),
    ] {
        let expected: Vec<_> =
            last.into_iter().map(|last| (Severity::Warning, last.to_owned())).collect();
        let einzeln = found(&|liste| {
            strecke(starter, einzel)(liste);
            liste.staffeln.clear();
            liste.personen.drain(..person);
            liste.personen.truncate(1);
            liste.personen[0].starts.truncate(1);
            liste.personen[0].starts[0].zwischenzeiten.truncate(1);
            liste.personen[0].starts[0].zwischenzeiten[0].meter = meter;
        });
        assert_eq!(einzeln, expected, "{starter:?} {einzel} {meter}");
        let als_staffel = found(&|liste| {
            strecke(starter, einzel)(liste);
            liste.personen.clear();
            liste.staffeln.drain(..staffel);
            liste.staffeln.truncate(1);
            liste.staffeln[0].starts.truncate(1);
            liste.staffeln[0].starts[0].zwischenzeiten.truncate(1);
            liste.staffeln[0].starts[0].zwischenzeiten[0].meter = meter;
        });
        assert_eq!(als_staffel, expected, "{starter:?} {einzel} {meter}");
    }
}

/// Beide Ergebnislisten warnen nur. `fuer_verein` wählt nach der Kennzahl; ohne eine gibt es keine
/// Liste.
#[test]
fn fehlende_kennzahl_ist_eine_warnung() {
    let zeile = VEREIN.lines().find(|line| line.starts_with("VEREIN:")).unwrap();
    let mut liste = read(&VEREIN.replace(zeile, "VEREIN:SV Musterstadt;0;10;GER;")).liste;
    assert_eq!(liste.fuer_verein(Kennzahl::new(0).unwrap(), None), None);
    for listenart in [Ergebnisart::Vereinsergebnisliste, Ergebnisart::Wettkampfergebnisliste] {
        liste.listenart = listenart;
        let found = dsv::check(&liste, Version::Dsv8);
        let path = Some("vereine[0].kennzahl");
        let found = found.iter().find(|d| d.path.as_deref() == path).unwrap();
        let expected = (DiagnosticCode::ConditionalFieldRequired, Severity::Warning);
        assert_eq!((found.code, found.severity), expected);
    }
}
