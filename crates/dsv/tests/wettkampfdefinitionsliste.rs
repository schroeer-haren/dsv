//! Ausschreibungen: Rundreise über alle Fixtures, Verluste, Regeln und der Wechsel der Version.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

mod gemeinsam;

use std::path::Path;

use dsv::vereinsmeldeliste::Verein;
use dsv::wettkampfdefinitionsliste::{Meldegeld, Pflichtzeit};
use dsv::{
    Altersklasse, Betrag, ChangeKind, Datum, DiagnosticCode, Erzeuger, Geschlecht, Kontakt,
    Listenart, Meldegeldtyp, Reading, Severity, Technik, Version, Wertungsklasse, WettkampfKey,
    Wettkampfart, Wettkampfdefinitionsliste, Zeit,
};
use gemeinsam::Geordnet;
use proptest::prelude::*;

const VOLL: &str = include_str!("../../../test/fixtures/synth/ausschreibung.dsv8");
const LASTSCHRIFT: &str = include_str!("../../../test/fixtures/synth/lastschrift-dsv8.dsv8");
const DSV7: &str = include_str!("../../../test/fixtures/synth/bankverbindung-dsv7.dsv7");
const DELTA: &str =
    include_str!("../../../test/fixtures/synth/delta-wettkampfdefinitionsliste-dsv8.dsv8");

fn read(text: &str) -> Reading<Wettkampfdefinitionsliste> {
    dsv::read_as(text).unwrap()
}

/// Die Befunde einer Schwere beim Schreiben, als Code und Pfad.
fn written(
    liste: &Wettkampfdefinitionsliste,
    version: Version,
    severity: Severity,
) -> Vec<(DiagnosticCode, String)> {
    dsv::check(liste, version)
        .into_iter()
        .filter(|d| d.severity == severity)
        .map(|d| (d.code, d.path.unwrap_or_default()))
        .collect()
}

/// Lesen, Schreiben, Lesen ergibt dasselbe Modell, für jede echte und jede synthetische Datei.
/// Wer sich nicht schreiben lässt, verstößt gegen die Norm; die Gründe stehen in der Ausgabe.
#[test]
fn rundreise_ueber_alle_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    let mut geschrieben = [0, 0];
    let mut abgelehnt = Vec::new();
    for (index, folder) in ["real", "synth"].into_iter().enumerate() {
        let mut files: Vec<_> =
            std::fs::read_dir(root.join(folder)).unwrap().map(|e| e.unwrap().path()).collect();
        files.sort();
        for path in files.iter().filter(|p| p.extension().is_some_and(|e| e != "md")) {
            let bytes = std::fs::read(path).unwrap();
            let Ok(gelesen) = dsv::read_as::<Wettkampfdefinitionsliste>(&bytes) else { continue };
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            match dsv::write(&gelesen.liste, gelesen.version) {
                Ok(file) => {
                    let wieder = read(file.text());
                    assert_eq!(wieder.liste, gelesen.liste.geordnet(), "{name}");
                    assert!(!wieder.has_errors(), "{name}: {:?}", wieder.diagnostics);
                    geschrieben[index] += 1;
                }
                Err(error) => {
                    let mut gruende: Vec<_> = error
                        .diagnostics()
                        .iter()
                        .filter(|d| d.severity == Severity::Error)
                        .map(|d| {
                            let place = [d.element.as_deref(), d.field.as_deref()];
                            let place: Vec<_> = place.into_iter().flatten().collect();
                            format!("{} {}", d.code, place.join("."))
                        })
                        .collect();
                    gruende.sort();
                    gruende.dedup();
                    abgelehnt.push(format!("{folder}/{name}: {}", gruende.join(", ")));
                }
            }
        }
    }
    println!("{geschrieben:?} geschrieben, abgelehnt:\n{}", abgelehnt.join("\n"));
    let echte: Vec<_> = abgelehnt.iter().filter(|line| line.starts_with("real/")).collect();
    assert_eq!(geschrieben[0] + echte.len(), 31);
    // Ein Finale, das auf einen Lauf verweist, den es nicht gibt; eine Wertung zu einem
    // Wettkampf, den es nicht gibt; zwei Wertungen mit derselben Kennung.
    assert_eq!(
        echte,
        [
            "real/b-shsv-2026-09-19_FSK_Foerdepokal-Wk.dsv7: \
             dangling-reference WETTKAMPF.qualifikationswettkampfnr",
            "real/gh-dsvparser-definition.dsv7: data-lost WERTUNG",
            "real/user-emsland-25mehrde.dsv7: ambiguous-reference WERTUNG.wertungsId",
        ]
    );
    // Von den synthetischen nur die absichtlich ungültigen.
    assert!(
        abgelehnt.iter().filter(|line| line.starts_with("synth/")).all(|l| l.contains("verstoss")),
        "{abgelehnt:?}"
    );
}

#[test]
fn vollstaendige_ausschreibung() {
    let gelesen = read(VOLL);
    assert_eq!(gelesen.diagnostics, []);
    let liste = &gelesen.liste;

    // Zahlen sind Zahlen; was mit einer Null beginnen kann, bleibt Text.
    let halle = liste.schwimmhalle.as_ref().unwrap();
    assert_eq!((halle.plz.as_deref(), halle.telefon.as_deref()), (Some("01067"), Some("0351 1")));
    let staffel = &liste.wettkaempfe[1];
    assert_eq!((staffel.strecke.starter, staffel.strecke.meter), (Some(4), 50));

    let nachweis = liste.nachweis.as_ref().unwrap();
    assert_eq!((nachweis.von, nachweis.bis), (Datum::new(2026, 1, 1), Datum::new(2026, 12, 31)));
    assert!(liste.abschnitte[1].relativ);
    assert_eq!(liste.abschnitte[1].kampfrichtersitzung.unwrap().to_string(), "00:15");
    assert_eq!(liste.lastschrift, None);
    assert_eq!(read(LASTSCHRIFT).liste.lastschrift, Some(true));

    let mut pflichtzeit =
        Pflichtzeit::new(Wertungsklasse::jahrgang(2010, 2011), "1:20,50".parse().unwrap());
    pflichtzeit.geschlecht = Some(Geschlecht::Weiblich);
    assert_eq!(liste.wettkaempfe[0].pflichtzeiten[1], pflichtzeit);
    assert_eq!(liste.wettkaempfe[0].pflichtzeiten[0].geschlecht, None);
    assert_eq!(liste.meldegelder[3], Meldegeld::fuer_wettkampf(101, Betrag::from_cents(700)));

    let datei = dsv::write(liste, Version::Dsv8).unwrap();
    assert_eq!(datei.name(), "2027-01-10-Haren-Wk.DSV8");
    let (_, ohne_kommentar) = VOLL.split_once("\r\n").unwrap();
    // Die offene Klasse steht in der Datei wie in den Beispielen der Norm.
    assert_eq!(datei.text(), ohne_kommentar.replace(";JG;0;9999;", ";JG;0;0;"));
}

#[test]
fn nachschlagen() {
    let liste = read(VOLL).liste;
    let index = liste.index();
    let finale = index.wettkampf(&WettkampfKey::new(101, Wettkampfart::Finale)).unwrap();
    assert_eq!((finale.nummer, finale.abschnitt), (101, 2));
    assert!(index.wettkampf(&WettkampfKey::new(101, Wettkampfart::Vorlauf)).is_none());
    let (wettkampf, wertung) = index.wertung(4).unwrap();
    assert_eq!((wettkampf.nummer, wertung.name.as_str()), (12, "Masters-Staffel 100+"));
    let nummern: Vec<_> = index.wettkaempfe(1).iter().map(|w| w.nummer).collect();
    assert_eq!(nummern, [1, 12, 3]);
    assert!(index.wettkaempfe(3).is_empty());
    assert!(index.abschnitt(2).unwrap().relativ);
    assert!(index.abschnitt(3).is_none());
}

/// Jedes Feld einmal verfälscht und einmal geleert: Entweder verweigert `write`, oder der Text
/// steht wieder da, oder das Feld darf leer sein.
#[test]
fn kein_feld_geht_still_verloren() {
    for original in [VOLL, LASTSCHRIFT, DSV7] {
        let lines: Vec<&str> = original.lines().collect();
        for (number, line) in lines.iter().enumerate().skip(2) {
            let Some((name, fields)) = line.split_once(':') else { continue };
            let fields: Vec<&str> = fields.strip_suffix(';').unwrap().split(';').collect();
            for position in 0..fields.len() {
                for value in ["§§§", ""] {
                    let mut fields = fields.clone();
                    fields[position] = value;
                    let changed = format!("{name}:{};", fields.join(";"));
                    let mut lines = lines.clone();
                    lines[number] = &changed;
                    let gelesen = read(&lines.join("\r\n"));
                    let geschrieben = dsv::write(&gelesen.liste, gelesen.version);
                    let Ok(datei) = geschrieben else {
                        // „§§§“ als Ort ergibt erst beim Schreiben keinen Dateinamen.
                        let befund = !gelesen.diagnostics.is_empty();
                        assert!(name == "VERANSTALTUNG" || befund, "{changed}");
                        continue;
                    };
                    if value.is_empty() {
                        // Eine leere Bemerkung ist ein Mangel der Datei, aber kein Verlust.
                        let mangel = name == "BESONDERES";
                        assert_eq!(gelesen.has_errors(), mangel, "{changed}");
                        assert!(gelesen.is_complete(), "{changed}");
                        assert_eq!(read(datei.text()).liste, gelesen.liste.geordnet(), "{changed}");
                    } else {
                        assert!(datei.text().contains(value), "{changed}");
                    }
                }
            }
        }
    }
}

/// Dieselbe Bedeutung in jeder Zeilenfolge: Eine Datei nennt Wertungen auch vor Wettkämpfen.
#[test]
fn reihenfolge_der_zeilen_ist_ohne_belang() {
    let mut lines: Vec<&str> = VOLL.lines().collect();
    let end = lines.len() - 1;
    let start = lines.iter().position(|line| line.starts_with("WETTKAMPF")).unwrap();
    let wertungen = lines.iter().position(|line| line.starts_with("WERTUNG")).unwrap();
    lines[start..end].rotate_left(wertungen - start);
    let gelesen = read(&lines.join("\r\n"));
    assert!(gelesen.is_complete() && !gelesen.has_errors());
    assert_eq!(gelesen.liste, read(VOLL).liste);
}

#[test]
fn verluste_nennen_ihre_stelle() {
    let text = VOLL
        .replace("MELDEGELD:Einzelmeldegeld;5,00;", "MELDEGELD:Einzelmeldegeld;1.234;")
        .replace("NACHWEIS:01.01.2026;", "NACHWEIS:1.1.26;")
        .replace("WERTUNG:3;E;5;", "WERTUNG:9;E;5;");
    let gelesen = read(&text);
    let losses: Vec<_> = gelesen
        .liste
        .losses
        .iter()
        .map(|loss| (loss.element.as_str(), loss.field.as_deref(), loss.path.as_deref()))
        .collect();
    assert_eq!(losses.len(), 3, "{losses:?}");
    assert!(losses.contains(&("NACHWEIS", Some("nachweisVon"), Some("nachweis.von"))));
    assert!(losses.contains(&("MELDEGELD", None, None)));
    assert!(losses.contains(&("WERTUNG", None, None)));
    assert_eq!(gelesen.liste.meldegelder.len(), read(VOLL).liste.meldegelder.len() - 1);
    assert!(dsv::write(&gelesen.liste, Version::Dsv8).is_err());
}

#[test]
fn regeln_des_modells() {
    let original = read(VOLL).liste;
    assert_eq!(written(&original, Version::Dsv8, Severity::Error), []);
    let errors = |change: &dyn Fn(&mut Wettkampfdefinitionsliste)| {
        let mut liste = original.clone();
        change(&mut liste);
        written(&liste, Version::Dsv8, Severity::Error)
    };
    let invalid = |path: &str| [(DiagnosticCode::InvalidValue, path.to_owned())];

    let nachweis = errors(&|l| l.nachweis.as_mut().unwrap().bis = Datum::new(2025, 12, 31));
    assert_eq!(nachweis, invalid("nachweis.bis"));

    // Masters stehen bei Staffeln mit Pluszeichen, einzeln ohne.
    let einzeln = Wertungsklasse::Altersklasse {
        von: Some(Altersklasse::Masters(100)),
        bis: Some(Altersklasse::Masters(119)),
    };
    let found = errors(&|l| l.wettkaempfe[1].wertungen[0].klasse = einzeln.clone());
    let path = |field| format!("wettkaempfe[1].wertungen[0].klasse.{field}");
    let code = DiagnosticCode::InvalidValue;
    assert_eq!(found, [(code, path("von")), (code, path("bis"))]);
    let staffel = Wertungsklasse::Altersklasse {
        von: Some(Altersklasse::MastersStaffel(80)),
        bis: Some(Altersklasse::MastersStaffel(80)),
    };
    let found = errors(&|l| l.wettkaempfe[0].pflichtzeiten[0].klasse = staffel.clone());
    assert_eq!(found, invalid("wettkaempfe[0].pflichtzeiten[0].klasse.von"));

    // Ein Jahrgang ist keine Altersklasse.
    let jahrgang =
        Wertungsklasse::Altersklasse { von: Some(Altersklasse::Masters(2010)), bis: None };
    let found = errors(&|l| l.wettkaempfe[0].wertungen[0].klasse = jahrgang.clone());
    assert_eq!(found, invalid("wettkaempfe[0].wertungen[0].klasse.von"));

    // Ein zweistelliger Jahrgang: lesen mit Warnung, schreiben nicht.
    let kurz = Wertungsklasse::Jahrgang { von: Some(12), bis: None };
    let found = errors(&|l| l.wettkaempfe[0].wertungen[0].klasse = kurz.clone());
    let path = "wettkaempfe[0].wertungen[0].klasse.von".to_owned();
    assert_eq!(found, [(DiagnosticCode::ImplausibleValue, path)]);

    let found = errors(&|l| l.schwimmhalle.as_mut().unwrap().land = "DE".into());
    assert_eq!(found, [(DiagnosticCode::ImplausibleValue, "schwimmhalle.land".to_owned())]);

    // Beim Lesen sind es Warnungen, und nichts geht verloren.
    let gelesen = read(&VOLL.replace("NACHWEIS:01.01.2026;", "NACHWEIS:01.01.2027;"));
    assert!(gelesen.is_complete() && !gelesen.has_errors());
    assert_eq!(gelesen.diagnostics[0].severity, Severity::Warning);
    assert_eq!(gelesen.diagnostics[0].path.as_deref(), Some("nachweis.bis"));

    // Vertauschte Jahrgänge sind in echten Dateien häufig: ein Hinweis für alle zusammen.
    let mut liste = original.clone();
    for wettkampf in &mut liste.wettkaempfe {
        for wertung in &mut wettkampf.wertungen {
            wertung.klasse = Wertungsklasse::jahrgang(2013, 2012);
        }
    }
    // `write` ordnet sie und sagt das; je Datei ein Hinweis für alle zusammen.
    let path = "wettkaempfe[0].wertungen[0].klasse.von".to_owned();
    let hinweise = written(&liste, Version::Dsv8, Severity::Info);
    assert_eq!(hinweise, [(DiagnosticCode::SwappedBounds, path)]);
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert!(!datei.text().contains(";JG;2013;2012;"));
    let gelesen = read(&datei.text().replace(";JG;2012;2013;", ";JG;2013;2012;"));
    let hinweise: Vec<_> =
        gelesen.diagnostics.iter().map(|d| (d.code, d.path.as_deref())).collect();
    let path = "wettkaempfe[0].wertungen[0].klasse.von";
    assert_eq!(hinweise, [(DiagnosticCode::SwappedBounds, Some(path))]);
    assert_eq!(gelesen.liste.geordnet(), liste.geordnet());

    let mut liste = original;
    liste.wettkaempfe[1].strecke.starter = None;
    liste.wettkaempfe[1].geschlecht = Geschlecht::Gemischt;
    liste.wettkaempfe[1].wertungen.clear();
    let fehler = written(&liste, Version::Dsv8, Severity::Error);
    let path = "wettkaempfe[1].strecke.starter".to_owned();
    assert_eq!(fehler, [(DiagnosticCode::ConditionalFieldRequired, path)]);
}

/// Was die Norm verlangt, verlangt auch `write`, mit einem Befund je Angabe.
#[test]
fn pflichtangaben() {
    let voll = read(VOLL).liste;
    let mut liste = Wettkampfdefinitionsliste::new(
        voll.erzeuger.clone(),
        voll.veranstaltung.clone(),
        voll.veranstalter.clone(),
    );
    let fehlt = |liste: &Wettkampfdefinitionsliste| -> Vec<String> {
        let error = dsv::write(liste, Version::Dsv8).unwrap_err();
        let missing =
            error.diagnostics().iter().filter(|d| d.code == DiagnosticCode::MissingElement);
        missing.filter_map(|d| d.element.clone()).collect()
    };
    let mut expected = vec![
        "VERANSTALTUNGSORT",
        "AUSRICHTER",
        "MELDEADRESSE",
        "MELDESCHLUSS",
        "ABSCHNITT",
        "WETTKAMPF",
        "WERTUNG",
        "MELDEGELD",
    ];
    assert_eq!(fehlt(&liste), expected);
    liste.schwimmhalle = voll.schwimmhalle;
    expected.remove(0);
    assert_eq!(fehlt(&liste), expected);
}

#[test]
fn nach_dsv8() {
    let alt = read(DSV7).liste;
    // Ohne Umwandlung ginge die Pauschale nie still mit anderer Bedeutung hinaus.
    assert!(
        written(&alt, Version::Dsv8, Severity::Error)
            .contains(&(DiagnosticCode::NotInVersion, "meldegelder[0].art".to_owned()))
    );

    let mut neu = dsv::convert(alt.clone(), Version::Dsv8);
    let changes: Vec<_> = neu.changes.iter().map(|c| (c.kind, c.path.as_str())).collect();
    assert_eq!(
        changes,
        [
            (ChangeKind::MeaningChanged, "meldegelder[0].art"),
            (ChangeKind::InputNeeded, "bankverbindung.kontoinhaber"),
        ]
    );
    assert_eq!(neu.changes[0].before.as_deref(), Some("pauschale-je-meldung"));
    assert_eq!(neu.changes[0].after.as_deref(), Some("pauschale-je-verein"));
    assert_eq!(neu.liste.meldegelder[0].betrag, alt.meldegelder[0].betrag);

    neu.liste.bankverbindung.as_mut().unwrap().kontoinhaber = Some("SV Musterstadt".into());
    let datei = dsv::write(&neu.liste, Version::Dsv8).unwrap();
    assert_eq!(read(datei.text()).liste, neu.liste);
    // Ein zweites Mal gibt es nichts mehr zu tun.
    let wieder = dsv::convert(neu.liste.clone(), Version::Dsv8);
    assert_eq!((wieder.liste, wieder.changes), (neu.liste, vec![]));
}

#[test]
fn nach_dsv7() {
    let neu = dsv::convert(read(VOLL).liste, Version::Dsv7);
    let changes: Vec<_> =
        neu.changes.iter().map(|c| (c.kind, c.path.as_str(), c.before.as_deref())).collect();
    assert_eq!(
        changes,
        [
            (ChangeKind::MeaningChanged, "meldegelder[0].art", Some("pauschale-je-verein")),
            (ChangeKind::Dropped, "bankverbindung.kontoinhaber", Some("SV Musterstadt")),
            (ChangeKind::InputNeeded, "wettkaempfe[2].ausuebung", None),
            (ChangeKind::InputNeeded, "wettkaempfe[2].geschlecht", None),
            (ChangeKind::InputNeeded, "meldegelder[5].art", None),
            (ChangeKind::InputNeeded, "meldegelder[6].art", None),
        ]
    );
    assert_eq!(neu.liste.meldegelder[0].art, Meldegeldtyp::PauschaleJeMeldung);

    let neu = dsv::convert(read(LASTSCHRIFT).liste, Version::Dsv7);
    let lastschrift = neu.changes.iter().find(|c| c.path == "lastschrift").unwrap();
    assert_eq!(
        (lastschrift.kind, lastschrift.before.as_deref()),
        (ChangeKind::Dropped, Some("true"))
    );
    assert_eq!(neu.liste.lastschrift, None);
    assert!(dsv::write(&neu.liste, Version::Dsv7).is_ok());

    // Auch ein „nein“ nennt der Bericht: Die Zeile entfällt.
    let nein = read(&LASTSCHRIFT.replace("LASTSCHRIFT:J;", "LASTSCHRIFT:N;")).liste;
    assert_eq!(nein.lastschrift, Some(false));
    let neu = dsv::convert(nein, Version::Dsv7);
    let lastschrift = neu.changes.iter().find(|c| c.path == "lastschrift").unwrap();
    assert_eq!(
        (lastschrift.kind, lastschrift.before.as_deref()),
        (ChangeKind::Dropped, Some("false"))
    );
    assert_eq!(neu.liste.lastschrift, None);
    assert!(dsv::write(&neu.liste, Version::Dsv7).is_ok());
}

/// Was `convert` als offen nennt, sind genau die Stellen, an denen `write` die Version
/// beanstandet, in jeder Liste.
#[test]
fn umwandlung_nennt_alles_was_nicht_passt() {
    let ergebnisse = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
    let meldung = include_str!("../../../test/fixtures/synth/vereinsmeldung.dsv8");
    for text in [VOLL, LASTSCHRIFT, DELTA, DSV7, ergebnisse, meldung] {
        for version in [Version::Dsv7, Version::Dsv8] {
            let gelesen = dsv::read(text).unwrap();
            let listenart = gelesen.liste.listenart();
            let neu = dsv::convert(gelesen.liste, version);
            assert_eq!(neu.liste.listenart(), listenart);
            let offen: Vec<_> = neu
                .changes
                .iter()
                .filter(|c| c.kind == ChangeKind::InputNeeded)
                .map(|c| c.path.clone())
                .collect();
            let mut beanstandet: Vec<_> = dsv::check(&neu.liste, version)
                .into_iter()
                .filter(|d| {
                    d.code == DiagnosticCode::NotInVersion
                        || d.field.as_deref() == Some("kontoinhaber")
                })
                .filter_map(|d| d.path)
                .collect();
            beanstandet.dedup();
            assert_eq!(offen, beanstandet, "{listenart} {version}");
        }
    }
}

#[test]
fn neue_meldung_uebernimmt_den_rahmen() {
    let neu = |liste: &Wettkampfdefinitionsliste| {
        liste.neue_meldung(
            Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
            Verein::new("SV Musterstadt", "GER").kennzahl("1234".parse().unwrap()).landesverband(9),
            Kontakt::new("Meier, Anna", "anna@example.org"),
        )
    };
    let liste = read(VOLL).liste;
    let meldung = neu(&liste);
    assert_eq!(meldung.veranstaltung, liste.veranstaltung);
    assert_eq!(meldung.abschnitte.len(), liste.abschnitte.len());
    // Zu einem Finale meldet niemand.
    assert!(liste.wettkaempfe.iter().any(|w| w.art == Wettkampfart::Finale));
    let gemeldet = |art: &Wettkampfart| *art != Wettkampfart::Finale;
    let nummern: Vec<_> =
        liste.wettkaempfe.iter().filter(|w| gemeldet(&w.art)).map(|w| w.nummer).collect();
    assert!(!nummern.is_empty());
    assert_eq!(meldung.wettkaempfe.iter().map(|w| w.nummer).collect::<Vec<_>>(), nummern);
    assert_eq!(meldung.losses, []);

    // Was der Meldung fehlt, darf niemand aus Versehen verschicken; der Rest geht sie nichts an.
    let fehlt = read(&DSV7.replace("ABSCHNITT:1;15.03.2026;", "ABSCHNITT:1;15.3.26;")).liste;
    assert_eq!(neu(&fehlt).losses, fehlt.losses);
    let mut liste = liste;
    let mut loss = fehlt.losses[0].clone();
    loss.element = "MELDEGELD".into();
    liste.losses.push(loss);
    assert_eq!(neu(&liste).losses, []);
}

/// Der Schreiber lässt still weg, was in DSV7 dasselbe sagt wie keine Angabe, und nur das.
#[test]
fn angaben_ab_dsv8_in_dsv7() {
    let mut liste = dsv::convert(read(VOLL).liste, Version::Dsv7).liste;
    let mut found = |kontoinhaber: Option<&str>, lastschrift| {
        let bank = liste.bankverbindung.as_mut().unwrap();
        bank.kontoinhaber = kontoinhaber.map(Into::into);
        liste.lastschrift = lastschrift;
        let befunde = dsv::check(&liste, Version::Dsv7).into_iter();
        let elements = ["BANKVERBINDUNG", "LASTSCHRIFT"];
        let elemente = befunde
            .filter(|d| d.code == DiagnosticCode::NotInVersion)
            .filter_map(|d| elements.into_iter().find(|e| d.element.as_deref() == Some(e)));
        elemente.collect::<Vec<_>>()
    };
    let nichts: [&str; 0] = [];
    assert_eq!(found(None, None), nichts);
    assert_eq!(found(None, Some(false)), nichts);
    assert_eq!(found(Some("SV Musterstadt"), None), ["BANKVERBINDUNG"]);
    assert_eq!(found(Some("N"), None), ["BANKVERBINDUNG"]);
    assert_eq!(found(None, Some(true)), ["LASTSCHRIFT"]);
}

/// Ein angeblich unbekannter Code, den der Leser doch kennt, käme mit anderer Bedeutung zurück.
#[test]
fn bekannte_codes_sind_nicht_unbekannt() {
    let mut liste = read(VOLL).liste;
    for code in ["R", " R", "R\u{a0}"] {
        liste.wettkaempfe[0].technik = Technik::Unbekannt(code.into());
        let found = written(&liste, Version::Dsv8, Severity::Error);
        let path = "wettkaempfe[0].technik".to_owned();
        assert_eq!(found, [(DiagnosticCode::InvalidValue, path)], "{code:?}");
    }
}

/// Verluste wandern mit, sonst ließe sich das Verlorene nach der Umwandlung schreiben.
#[test]
fn umwandlung_behaelt_verluste() {
    let gelesen = read(&DSV7.replace("ABSCHNITT:1;15.03.2026;", "ABSCHNITT:1;15.3.26;"));
    assert_eq!(gelesen.liste.losses.len(), 1);
    let neu = dsv::convert(gelesen.liste.clone(), Version::Dsv8);
    assert_eq!(neu.liste.losses, gelesen.liste.losses);
}

#[cfg(feature = "serde")]
#[test]
fn json_ergibt_dasselbe_modell() {
    for text in [VOLL, LASTSCHRIFT, DSV7] {
        let liste = read(text).liste;
        let json = serde_json::to_value(&liste).unwrap();
        assert_eq!(json["listenart"], "Wettkampfdefinitionsliste");
        assert_eq!(serde_json::from_value::<Wettkampfdefinitionsliste>(json).unwrap(), liste);
    }
    // Beide Pauschalen schreiben sich gleich; in JSON bleiben sie zwei.
    let mut liste = read(DSV7).liste;
    for (art, name) in [
        (Meldegeldtyp::PauschaleJeMeldung, "pauschale-je-meldung"),
        (Meldegeldtyp::PauschaleJeVerein, "pauschale-je-verein"),
    ] {
        liste.meldegelder[0].art = art;
        let json = serde_json::to_value(&liste).unwrap();
        assert_eq!(json["meldegelder"][0]["art"], name);
        assert_eq!(serde_json::from_value::<Wettkampfdefinitionsliste>(json).unwrap(), liste);
    }
}

/// Werte, die an anderer Stelle gültig wären, und solche, die nirgends passen.
const WERTE: [&str; 26] = [
    "",
    "0",
    "1",
    "2",
    "9999",
    "X",
    "E",
    "V",
    "Z",
    "AK",
    "JG",
    "25",
    "100+",
    "J",
    "N",
    "2010",
    "24:00",
    "00:00:00,00",
    "0,00",
    "31.12.2026",
    "GER",
    "a:b",
    "(* x *)",
    "Wkmeldegeld",
    "MELDEGELDPAUSCHALE",
    " ",
];

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4000,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// Zufällig veränderte Dateien: Was sich schreiben lässt, liest sich ohne Fehler und
    /// vollständig zurück, mit demselben Modell.
    #[test]
    fn veraenderte_dateien_verlieren_nichts_still(
        edits in prop::collection::vec(
            (
                any::<prop::sample::Index>(),
                any::<prop::sample::Index>(),
                prop::sample::select(WERTE.to_vec()),
            ),
            1..4,
        ),
        weg in prop::option::weighted(0.3, any::<prop::sample::Index>()),
        doppelt in prop::option::weighted(0.3, any::<prop::sample::Index>()),
        version in prop::sample::select(vec!["7", "8"]),
    ) {
        let text = VOLL.replace("liste;8;", &format!("liste;{version};"));
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        for (line, field, value) in edits {
            let line = 2 + line.index(lines.len() - 3);
            let (name, fields) = lines[line].split_once(':').unwrap();
            let mut fields: Vec<_> = fields.split(';').collect();
            let field = field.index(fields.len() - 1);
            fields[field] = value;
            lines[line] = format!("{name}:{}", fields.join(";"));
        }
        if let Some(line) = doppelt {
            let line = 2 + line.index(lines.len() - 3);
            lines.insert(line, lines[line].clone());
        }
        if let Some(line) = weg {
            lines.remove(2 + line.index(lines.len() - 3));
        }
        let gelesen = read(&lines.join("\r\n"));
        // Ein Verlust steht immer auch als Befund da.
        prop_assert!(gelesen.is_complete() || !gelesen.diagnostics.is_empty());
        if let Ok(datei) = dsv::write(&gelesen.liste, gelesen.version) {
            prop_assert!(gelesen.is_complete());
            let wieder = read(datei.text());
            prop_assert!(!wieder.has_errors(), "{:?}", wieder.diagnostics);
            prop_assert_eq!(wieder.liste, gelesen.liste.geordnet());
        }
    }
}

/// Eine Zeit von null Sekunden ist eine Angabe und kein Fehlen.
#[test]
fn null_als_pflichtzeit_bleibt_stehen() {
    let mut liste = read(VOLL).liste;
    liste.wettkaempfe[0].pflichtzeiten[0].zeit = Zeit::from_hundredths(0).unwrap();
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    let wieder = dsv::read(datei.text()).unwrap().liste;
    assert_eq!(wieder.listenart(), Listenart::Wettkampfdefinitionsliste);
    assert_eq!(read(datei.text()).liste, liste);
}

/// Eine Meldung aus einer gelesenen Ausschreibung.
fn neue_meldung(text: &str) -> dsv::Vereinsmeldeliste {
    read(text).liste.neue_meldung(
        Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
        Verein::new("SV Musterstadt", "GER").kennzahl("1234".parse().unwrap()).landesverband(9),
        Kontakt::new("Meier, Anna", "anna@example.org"),
    )
}

#[test]
fn neue_meldung_behaelt_wettkaempfe_mit_unbekannter_art() {
    let text =
        VOLL.replace("WETTKAMPF:3;E;", "WETTKAMPF:3;Q;").replace("WERTUNG:3;E;", "WERTUNG:3;Q;");
    let meldung = neue_meldung(&text);
    let index = meldung.wettkaempfe.iter().position(|w| w.nummer == 3).unwrap();
    assert_eq!(meldung.wettkaempfe[index].art, Wettkampfart::Unbekannt("Q".into()));
    let path = format!("wettkaempfe[{index}].art");
    assert!(
        dsv::check(&meldung, Version::Dsv8)
            .iter()
            .any(|d| d.code == DiagnosticCode::UnknownCode && d.path.as_deref() == Some(&path))
    );
}

/// Was ein Finale betrifft, geht die Meldung nichts an; alles andere behält seinen Pfad.
#[test]
fn neue_meldung_sperrt_nur_was_sie_uebernimmt() {
    let finale = read(VOLL).liste.wettkaempfe.iter().position(|w| w.nummer == 101).unwrap();
    let line = |start: &str| VOLL.lines().find(|line| line.starts_with(start)).unwrap();
    let broken = |start: &str| {
        // Die Strecke ist das fünfte Feld.
        let fields: Vec<_> = line(start).split(';').collect();
        let mut changed = fields.clone();
        changed[4] = "x";
        VOLL.replace(line(start), &changed.join(";"))
    };
    let text = broken("WETTKAMPF:101;F;");
    let path = format!("wettkaempfe[{finale}].strecke.meter");
    assert_eq!(read(&text).liste.losses[0].path.as_deref(), Some(path.as_str()));
    assert_eq!(neue_meldung(&text).losses, []);
    // Auch, wenn die ganze Zeile unlesbar ist.
    let text = VOLL.replace("WETTKAMPF:101;F;", "WETTKAMPF:x;F;");
    assert!(read(&text).liste.losses.iter().any(|loss| loss.element == "WETTKAMPF"));
    assert_eq!(neue_meldung(&text).losses, []);
    assert_eq!(neue_meldung(&VOLL.replace("WETTKAMPF:1;", "WETTKAMPF:x;")).losses.len(), 1);

    // Steht das Finale davor, zählt die Meldung anders.
    let text = broken("WETTKAMPF:3;E;");
    let text = text.replace(line("WETTKAMPF:101;"), "").replace(
        line("WETTKAMPF:1;"),
        &format!("{}\r\n{}", line("WETTKAMPF:101;"), line("WETTKAMPF:1;")),
    );
    let vorher = read(&text).liste;
    let meldung = neue_meldung(&text);
    let index = meldung.wettkaempfe.iter().position(|w| w.nummer == 3).unwrap();
    assert_eq!(vorher.wettkaempfe[index + 1].nummer, 3);
    let paths: Vec<_> = meldung.losses.iter().filter_map(|loss| loss.path.clone()).collect();
    assert_eq!(paths, [format!("wettkaempfe[{index}].strecke.meter")]);
}

#[test]
fn meldeschluss_behaelt_was_lesbar_ist() {
    let zeile = VOLL.lines().find(|line| line.starts_with("MELDESCHLUSS:")).unwrap();
    let gelesen = read(&VOLL.replace(zeile, "MELDESCHLUSS:03.01.2027;24:00;"));
    let schluss = gelesen.liste.meldeschluss.as_ref().unwrap();
    assert_eq!((schluss.datum, schluss.uhrzeit), (Datum::new(2027, 1, 3), None));
    assert_eq!(gelesen.liste.losses[0].path.as_deref(), Some("meldeschluss.uhrzeit"));
    assert!(gelesen.diagnostics.iter().any(|d| d.path.as_deref() == Some("meldeschluss.uhrzeit")));

    let mut liste = gelesen.liste;
    liste.losses.clear();
    let error = (DiagnosticCode::MissingRequiredField, "meldeschluss.uhrzeit".to_owned());
    assert_eq!(written(&liste, Version::Dsv8, Severity::Error), [error]);
}

#[test]
fn betraege_in_anderer_schreibweise() {
    let mit = |betrag: &str| {
        let line = |betrag| format!("MELDEGELD:Meldegeldpauschale;{betrag};");
        read(&DSV7.replace(&line("10,00"), &line(betrag)))
    };
    for betrag in ["5", "5,0", "5.0", "5.00"] {
        let gelesen = mit(betrag);
        assert_eq!(gelesen.liste.meldegelder[0].betrag, Betrag::from_cents(500), "{betrag}");
        assert_eq!(gelesen.liste.losses, []);
        let found = gelesen.diagnostics.iter().find(|d| d.element.as_deref() == Some("MELDEGELD"));
        let found = found.unwrap();
        assert_eq!(
            (found.code, found.severity),
            (DiagnosticCode::ImplausibleValue, Severity::Warning)
        );
        let datei = dsv::write(&gelesen.liste, Version::Dsv7).unwrap();
        assert!(datei.text().contains("MELDEGELD:Meldegeldpauschale;5,00;"), "{betrag}");
    }
    assert_eq!(mit("1.234").liste.losses.len(), 1);
}

/// Lesbar, aber kaum so gemeint: in beiden Richtungen eine Warnung oder ein Hinweis.
#[test]
fn unwahrscheinliche_angaben() {
    use DiagnosticCode::{ConditionalFieldRequired, ContradictoryValue, ImplausibleValue};
    let found = |change: &dyn Fn(&mut Wettkampfdefinitionsliste), severity| {
        let mut liste = read(VOLL).liste;
        let before = written(&liste, Version::Dsv8, severity);
        change(&mut liste);
        let mut after = written(&liste, Version::Dsv8, severity);
        after.retain(|entry| !before.contains(entry));
        assert_eq!(written(&liste, Version::Dsv8, Severity::Error), []);
        after
    };
    let warnings =
        |change: &dyn Fn(&mut Wettkampfdefinitionsliste)| found(change, Severity::Warning);
    let klasse = "wettkaempfe[0].wertungen[0]";

    let buchstaben = |von, bis| {
        warnings(&|l: &mut Wettkampfdefinitionsliste| {
            l.wettkaempfe[0].wertungen[0].klasse =
                Wertungsklasse::Altersklasse { von: Some(von), bis: Some(bis) };
        })
    };
    let path = format!("{klasse}.klasse.von");
    assert_eq!(buchstaben(Altersklasse::E, Altersklasse::A), [(ContradictoryValue, path)]);
    assert_eq!(buchstaben(Altersklasse::A, Altersklasse::E), []);
    let path = format!("{klasse}.klasse.von");
    let masters = Altersklasse::Masters;
    assert_eq!(buchstaben(masters(30), masters(25)), [(ContradictoryValue, path.clone())]);
    assert_eq!(buchstaben(masters(25), masters(30)), []);
    assert_eq!(buchstaben(Altersklasse::J, Altersklasse::A), [(ContradictoryValue, path)]);
    assert_eq!(buchstaben(Altersklasse::A, Altersklasse::J), []);
    assert_eq!(buchstaben(Altersklasse::A, masters(20)), []);

    let geschlecht = warnings(&|l| {
        l.wettkaempfe[0].geschlecht = Geschlecht::Weiblich;
        l.wettkaempfe[0].wertungen[0].geschlecht = Geschlecht::Maennlich;
    });
    assert_eq!(geschlecht, [(ContradictoryValue, format!("{klasse}.geschlecht"))]);
    let geschlecht = warnings(&|l| {
        l.wettkaempfe[0].geschlecht = Geschlecht::Weiblich;
        let mut zeit = Pflichtzeit::new(Wertungsklasse::Offen, Zeit::from_hundredths(1).unwrap());
        zeit.geschlecht = Some(Geschlecht::Maennlich);
        l.wettkaempfe[0].pflichtzeiten = vec![zeit];
    });
    let path = "wettkaempfe[0].pflichtzeiten[0].geschlecht".to_owned();
    assert_eq!(geschlecht, [(ContradictoryValue, path)]);

    let spaet = warnings(&|l| {
        l.meldeschluss.as_mut().unwrap().datum = Datum::new(2030, 1, 1);
    });
    assert_eq!(spaet, [(ContradictoryValue, "meldeschluss.datum".to_owned())]);

    let null = warnings(&|l| {
        let klasse = Wertungsklasse::Offen;
        l.wettkaempfe[0].pflichtzeiten =
            vec![Pflichtzeit::new(klasse, Zeit::from_hundredths(0).unwrap())];
    });
    assert_eq!(null, [(ImplausibleValue, "wettkaempfe[0].pflichtzeiten[0].zeit".to_owned())]);

    let ohne_zahl = |name: &str| {
        found(
            &|l: &mut Wettkampfdefinitionsliste| {
                l.wettkaempfe[0].strecke.starter = None;
                l.wettkaempfe[0].wertungen[0].name = name.into();
            },
            Severity::Info,
        )
    };
    let path = "wettkaempfe[0].strecke.starter".to_owned();
    assert_eq!(ohne_zahl("Jugendstaffel"), [(ConditionalFieldRequired, path)]);
    assert_eq!(ohne_zahl("Jugend"), []);
}

/// Grenzen an der offenen Klasse fielen sonst still weg.
#[cfg(feature = "serde")]
#[test]
fn offene_klasse_hat_keine_grenzen() {
    let klasse = |json: &str| serde_json::from_str::<Wertungsklasse>(json);
    assert_eq!(klasse(r#"{"typ":"offen"}"#).unwrap(), Wertungsklasse::Offen);
    for json in [r#"{"typ":"offen","von":2012,"bis":2013}"#, r#"{"bis":2013,"typ":"offen"}"#] {
        assert!(klasse(json).unwrap_err().to_string().contains("unknown field"), "{json}");
    }
}

#[test]
fn kommentar_bleibt_beim_wettkampf() {
    let zeile = VOLL.lines().find(|zeile| zeile.starts_with("WETTKAMPF:")).unwrap();
    let text = VOLL.replacen(zeile, &format!("{zeile} (* 25m Brustlage *)"), 1);
    let liste = read(&text).liste;
    assert_eq!(liste.wettkaempfe[0].kommentar.as_deref(), Some("25m Brustlage"));
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert!(datei.text().contains("; (* 25m Brustlage *)\r\n"));
    assert_eq!(read(datei.text()).liste, liste);
    // In die Meldung gehört er nicht: Den hat der Veranstalter für sich geschrieben.
    assert!(neue_meldung(&text).wettkaempfe.iter().all(|w| w.kommentar.is_none()));
}

/// Eine Meldung ohne Kennzahl, obwohl der Verein einem Landesverband angehört, kommt nicht durch.
#[test]
fn neue_meldung_ohne_kennzahl() {
    let meldung = |verein: Verein| {
        read(VOLL).liste.neue_meldung(
            Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
            verein,
            Kontakt::new("Meier, Anna", "anna@example.org"),
        )
    };
    let errors = |verein| {
        let found = dsv::check(&meldung(verein), Version::Dsv8).into_iter();
        found
            .filter(|d| d.severity == Severity::Error)
            .filter(|d| d.path.as_deref() == Some("verein.kennzahl"))
            .map(|d| d.code)
            .collect::<Vec<_>>()
    };
    let verein = || Verein::new("SV Musterstadt", "GER").landesverband(17);
    assert_eq!(errors(verein()), [DiagnosticCode::ConditionalFieldRequired]);
    assert_eq!(errors(verein().kennzahl("1234".parse().unwrap())), []);
}
