//! Vereinsmeldeliste lesen, bauen, prüfen und schreiben.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use dsv::vereinsmeldeliste::{
    Abschnitt, Handicap, Kampfrichter, Person, Staffel, Staffelschwimmer, Staffelstart, Start,
    Trainer, Verein, Wettkampf,
};
use dsv::{
    Altersklasse, Ausuebung, Bahnlaenge, ChangeKind, DiagnosticCode, Erzeuger, Geschlecht,
    Kampfrichtergruppe, Kampfrichterposition, Kennzahl, Kontakt, Language, Reading, Severity,
    Startklasse, StartklasseBrust, StartklasseLagen, Strecke, Technik, Veranstaltung,
    Vereinsmeldeliste, Version, Wertungsklasse, Wettkampfart, Zeitmessung,
};

const MELDUNG: &str = include_str!("../../../test/fixtures/synth/vereinsmeldung.dsv8");

fn read(text: &str) -> Reading<Vereinsmeldeliste> {
    dsv::read_as(text).unwrap()
}

fn real_files() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/real");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            dsv::Document::parse(&text)
                .is_ok_and(|document| document.listenart() == Some("Vereinsmeldeliste"))
        })
        .collect();
    files.sort();
    files
}

/// Eine kleine, vollständige Meldung.
fn meldung() -> Vereinsmeldeliste {
    let mut liste = Vereinsmeldeliste::new(
        Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
        Veranstaltung::new(
            "Neujahrsschwimmen",
            "Haren",
            Bahnlaenge::Meter25,
            Zeitmessung::Handzeit,
        ),
        Verein::new("SV Musterstadt", "GER").kennzahl("0123".parse().unwrap()).landesverband(9),
        Kontakt::new("Meier, Anna", "anna@example.org"),
    );
    let tag = "2027-01-10".parse().unwrap();
    liste.abschnitte = vec![Abschnitt::new(1, tag, "09:00".parse().unwrap())];
    let wettkampf = |nummer, strecke, geschlecht| {
        let art = Wettkampfart::Entscheidung;
        Wettkampf::new(nummer, art, 1, strecke, Technik::Freistil, geschlecht)
    };
    liste.wettkaempfe = vec![
        wettkampf(1, Strecke::einzel(100), Geschlecht::Weiblich),
        wettkampf(2, Strecke::staffel(4, 50), Geschlecht::Weiblich),
    ];
    let person = |id, name: &str| Person::new(id, name, Geschlecht::Weiblich, 2012);
    liste.personen = vec![
        person(1, "Schmidt, Lea")
            .dsv_id(123_456)
            .start(Start::new(1).meldezeit("1:02,45".parse().unwrap())),
        person(2, "Berg, Mia"),
        person(3, "Lang, Ida"),
        person(4, "Kurz, Eva"),
    ];
    liste.staffeln = vec![
        Staffel::new(1, 1, Wertungsklasse::jahrgang(2012, 2013))
            .start(Staffelstart::new(2).besetzung([1, 2, 3, 4])),
    ];
    liste
}

/// Fehler als Code und Pfad.
type Errors<'a> = &'a [(DiagnosticCode, &'a str)];

/// Die Fehler, die `write` meldet, als Code und Pfad.
fn errors(liste: &Vereinsmeldeliste, version: Version) -> Vec<(DiagnosticCode, String)> {
    dsv::check(liste, version)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| (d.code, d.path.unwrap_or_default()))
        .collect()
}

/// Was `change` an Fehlern auslöst.
#[track_caller]
fn expect(change: impl FnOnce(&mut Vereinsmeldeliste), expected: Errors<'_>) {
    let mut liste = meldung();
    change(&mut liste);
    let found = errors(&liste, Version::Dsv8);
    let found: Vec<_> = found.iter().map(|(code, path)| (*code, path.as_str())).collect();
    assert_eq!(found, expected);
}

#[test]
fn echte_meldelisten_in_beiden_versionen() {
    let files = real_files();
    assert_eq!(files.len(), 34);
    let mut ausschwimmen = 0;
    for path in files {
        let name = path.display();
        let gelesen = read(&std::fs::read_to_string(&path).unwrap());
        assert!(gelesen.is_complete(), "{name}");
        for befund in gelesen.diagnostics.iter().filter(|d| d.severity != Severity::Info) {
            // In drei Dateien haben verschiedene Personen dieselbe DSV-ID.
            let doppelt = befund.code == DiagnosticCode::DuplicateEntry
                && befund.field.as_deref() == Some("dsvId");
            let ohne_meldung = befund.code == DiagnosticCode::UnlistedCode
                && befund.field.as_deref() == Some("wettkampfart");
            ausschwimmen += usize::from(ohne_meldung);
            let known = doppelt || ohne_meldung;
            assert!(known && befund.severity == Severity::Warning, "{name}: {befund:?}");
        }
        for version in [Version::Dsv7, Version::Dsv8] {
            let datei = dsv::write(&gelesen.liste, version).unwrap();
            let mut wieder = read(datei.text());
            assert_eq!(wieder.version, version);
            // Das leere Feld heißt ab DSV8 ausdrücklich nein.
            let lastschrift = (version == Version::Dsv8).then_some(false);
            assert_eq!(wieder.liste.verein.lastschrift, lastschrift);
            wieder.liste.verein.lastschrift = None;
            assert_eq!(wieder.liste, gelesen.liste, "{name}");
        }
    }
    // Eine Datei führt ein Ausschwimmen; ein Fehler machte sie unschreibbar.
    assert_eq!(ausschwimmen, 1);
}

#[test]
fn baut_die_zeilen_der_norm() {
    let mut liste = meldung();
    liste.trainer = vec![Trainer::new(7, "Coach, Kai").geschlecht(Geschlecht::Divers)];
    liste.kampfrichter = vec![
        Kampfrichter::new("Meier, Jan", Kampfrichtergruppe::Wettkampfrichter)
            .einsatz(1)
            .einsatz_als(1, Kampfrichterposition::Starter),
        Kampfrichter::new("Meier, Ute", Kampfrichtergruppe::Schiedsrichter).nummer(1),
    ];
    let handicap = Handicap::new(Startklasse::S10, StartklasseBrust::Sb9, StartklasseLagen::Sm10)
        .exceptions("T A 3 12+");
    liste.personen.truncate(1);
    let person = liste.personen.remove(0).trainer(7).nation("GER").nation("POL");
    liste.personen.push(person.handicap(handicap));
    liste.staffeln[0].starts[0].besetzung.truncate(1);

    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert_eq!(datei.name(), "2027-01-10-Haren-SVMusterstadt-Me.DSV8");
    let expected = "\
FORMAT:Vereinsmeldeliste;8;
ERZEUGER:Vereinsverwaltung;3.2;info@example.org;
VERANSTALTUNG:Neujahrsschwimmen;Haren;25;HANDZEIT;
ABSCHNITT:1;10.01.2027;09:00;N;
WETTKAMPF:1;E;1;;100;F;GL;W;;;
WETTKAMPF:2;E;1;4;50;F;GL;W;;;
VEREIN:SV Musterstadt;0123;9;GER;;
ANSPRECHPARTNER:Meier, Anna;;;;;;;anna@example.org;
KARIMELDUNG:2;Meier, Jan;WKR;;
KARIABSCHNITT:2;1;;
KARIABSCHNITT:2;1;STA;
KARIMELDUNG:1;Meier, Ute;SCH;;
TRAINER:7;Coach, Kai;D;
PNMELDUNG:Schmidt, Lea;123456;1;W;2012;;7;GER;POL;;
HANDICAP:1;;;S10;SB9;SM10;T A 3 12+;
STARTPN:1;1;00:01:02,45;
STMELDUNG:1;1;JG;2012;2013;;
STARTST:1;2;;
STAFFELPERSON:1;2;1;1;
DATEIENDE
";
    assert_eq!(datei.text(), expected.replace('\n', "\r\n"));
    assert_eq!(datei.diagnostics(), []);
}

/// Was es erst ab DSV8 gibt, verschwindet in DSV7 nicht still.
#[test]
fn felder_ab_dsv8_in_dsv7() {
    assert!(dsv::write(&meldung(), Version::Dsv7).is_ok());
    // „Keine Erlaubnis“ gilt auch ohne das Feld; eine Erlaubnis ginge verloren.
    let mut liste = meldung();
    liste.verein.lastschrift = Some(false);
    let datei = dsv::write(&liste, Version::Dsv7).unwrap();
    assert!(datei.text().contains("VEREIN:SV Musterstadt;0123;9;GER;\r\n"));
    assert_eq!(datei.text(), dsv::write(&meldung(), Version::Dsv7).unwrap().text());
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert!(datei.text().contains("VEREIN:SV Musterstadt;0123;9;GER;N;\r\n"));

    liste.verein.lastschrift = Some(true);
    liste.trainer.push(Trainer::new(1, "Coach, Kai").geschlecht(Geschlecht::Weiblich));
    liste.wettkaempfe[0].geschlecht = Geschlecht::Divers;
    liste.wettkaempfe[0].technik = Technik::Schmetterling;
    liste.wettkaempfe[0].ausuebung = Ausuebung::KicksBauchlage;
    let code = DiagnosticCode::NotInVersion;
    let paths = [
        "wettkaempfe[0].ausuebung",
        "wettkaempfe[0].geschlecht",
        "verein.lastschrift",
        "trainer[0].geschlecht",
    ];
    assert_eq!(errors(&liste, Version::Dsv7), paths.map(|path| (code, path.to_owned())));
    assert_eq!(errors(&liste, Version::Dsv8), []);

    // Auch eine unbekannte Angabe ist eine: Ohne Text fiele sie sonst still weg.
    let mut liste = meldung();
    let unbekannt = Geschlecht::Unbekannt(String::new());
    liste.trainer.push(Trainer::new(1, "Coach, Kai").geschlecht(unbekannt));
    let path = "trainer[0].geschlecht".to_owned();
    assert_eq!(errors(&liste, Version::Dsv7), [(code, path.clone())]);
    assert_eq!(errors(&liste, Version::Dsv8), [(DiagnosticCode::UnknownCode, path)]);
}

#[test]
fn starts_passen_zum_wettkampf() {
    let mismatch = DiagnosticCode::StartTypeMismatch;
    expect(
        |l| l.personen[0].starts[0].wettkampf = 2,
        &[(mismatch, "personen[0].starts[0].wettkampf")],
    );
    expect(
        |l| {
            l.staffeln[0].starts[0].wettkampf = 1;
            l.personen[0].starts.clear();
        },
        &[(mismatch, "staffeln[0].starts[0].wettkampf")],
    );
    // Auf ein Finale wird nicht gemeldet, dastehen darf es.
    for art in [
        Wettkampfart::Zwischenlauf,
        Wettkampfart::Finale,
        Wettkampfart::Ausschwimmen,
        Wettkampfart::Nachschwimmen,
    ] {
        expect(
            |l| l.wettkaempfe[0].art = art.clone(),
            &[(mismatch, "personen[0].starts[0].wettkampf")],
        );
        // Trägt ein Finale die Nummer seines Vorlaufs, ist der Vorlauf gemeint.
        expect(
            |l| {
                let mut finale = l.wettkaempfe[0].clone();
                finale.art = art.clone();
                finale.strecke = Strecke::staffel(4, 100);
                l.wettkaempfe[0].art = Wettkampfart::Vorlauf;
                l.wettkaempfe.insert(0, finale);
            },
            &[],
        );
    }
    // Einzel und Staffel unter einer Nummer: Starts können sie nicht auseinanderhalten.
    expect(
        |l| {
            l.wettkaempfe[1].nummer = 1;
            l.wettkaempfe[1].art = Wettkampfart::Vorlauf;
            l.staffeln[0].starts[0].wettkampf = 1;
        },
        &[(mismatch, "staffeln[0].starts[0].wettkampf")],
    );
    expect(|l| l.wettkaempfe[1].geschlecht = Geschlecht::Gemischt, &[]);
    expect(
        |l| l.wettkaempfe[0].geschlecht = Geschlecht::Gemischt,
        &[(DiagnosticCode::ConditionalFieldRequired, "wettkaempfe[0].strecke.starter")],
    );
}

#[test]
fn verein_passt_zu_seiner_nation() {
    let code = DiagnosticCode::ImplausibleValue;
    let (kennzahl, verband) = ((code, "verein.kennzahl"), (code, "verein.landesverband"));
    let fehlt = (DiagnosticCode::ConditionalFieldRequired, "verein.kennzahl");
    let cases: [(&str, Option<u16>, u16, Errors<'_>); 13] = [
        ("GER", Some(1234), 18, &[]),
        ("GER", Some(100), 99, &[]),
        // Etwa eine Gliederung der DLRG.
        ("GER", None, 0, &[]),
        ("GER", Some(0), 0, &[]),
        // Eine Auswahl, deren Kennzahl nicht bekannt ist.
        ("GER", None, 99, &[]),
        ("GER", None, 1, &[fehlt]),
        ("GER", None, 18, &[fehlt]),
        ("GER", Some(0), 17, &[fehlt]),
        ("GER", Some(1234), 0, &[verband]),
        ("GER", Some(1234), 19, &[verband]),
        ("AUT", None, 0, &[]),
        ("AUT", Some(1234), 17, &[kennzahl, verband]),
        ("AUT", None, 99, &[verband]),
    ];
    for (nation, nummer, landesverband, expected) in cases {
        println!("{nation} {nummer:?} {landesverband}");
        expect(
            |l| {
                l.verein.nation = nation.to_owned();
                l.verein.kennzahl = nummer.and_then(Kennzahl::new);
                l.verein.landesverband = Some(landesverband);
            },
            expected,
        );
    }
    expect(
        |l| l.verein.landesverband = None,
        &[(DiagnosticCode::MissingRequiredField, "verein.landesverband")],
    );
}

#[test]
fn jahrgang_passt_zur_veranstaltung() {
    let path = "personen[1].jahrgang";
    for (jahrgang, fits) in [(1900, true), (2027, true), (1899, false), (2028, false)] {
        let expected = [(DiagnosticCode::ImplausibleValue, path)];
        expect(|l| l.personen[1].jahrgang = Some(jahrgang), if fits { &[] } else { &expected });
    }
    // Zu wenige Stellen meldet das Schema, und nur einmal.
    expect(|l| l.personen[1].jahrgang = Some(12), &[(DiagnosticCode::InvalidValue, path)]);
    expect(|l| l.personen[1].jahrgang = None, &[(DiagnosticCode::MissingRequiredField, path)]);
}

/// Aufgefüllt sähe eine vertippte DSV-ID richtig aus und könnte jemand anderem gehören.
#[test]
fn zu_kurze_dsv_id_wird_nicht_geschrieben() {
    let path = "personen[0].dsvId";
    for id in [1, 12_345, 99_999, 1_000_000] {
        expect(|l| l.personen[0].dsv_id = Some(id), &[(DiagnosticCode::ImplausibleValue, path)]);
    }
    for id in [None, Some(0), Some(100_000), Some(999_999)] {
        expect(|l| l.personen[0].dsv_id = id, &[]);
    }
    let mut liste = meldung();
    liste.personen[0].dsv_id = Some(12_345);
    let text = dsv::write(&liste, Version::Dsv8).unwrap_err().message(Language::De);
    assert!(text.contains("DSV-ID") && text.contains("100000..999999"), "{text}");
}

#[test]
fn klassen_von_staffeln() {
    use Altersklasse::{A, E, J, Masters, MastersStaffel};
    let jahrgang = |von, bis| Wertungsklasse::Jahrgang { von, bis };
    let alter = |von, bis| Wertungsklasse::Altersklasse { von, bis };
    let hundred = Some(MastersStaffel(100));
    let (typ, von, bis) =
        ("staffeln[0].klasse.typ", "staffeln[0].klasse.von", "staffeln[0].klasse.bis");
    let (implausible, invalid) = (DiagnosticCode::ImplausibleValue, DiagnosticCode::InvalidValue);
    let cases: [(Wertungsklasse, Errors<'_>); 16] = [
        (Wertungsklasse::Offen, &[]),
        (jahrgang(Some(2010), None), &[]),
        (jahrgang(None, Some(2010)), &[]),
        (jahrgang(Some(2012), Some(2010)), &[(implausible, bis)]),
        (jahrgang(Some(10), Some(12)), &[(implausible, von), (implausible, bis)]),
        (jahrgang(None, None), &[(invalid, typ)]),
        (jahrgang(Some(2012), Some(9999)), &[(invalid, bis)]),
        (alter(Some(A), Some(E)), &[]),
        (alter(Some(J), Some(A)), &[]),
        (alter(Some(E), Some(A)), &[(implausible, bis)]),
        (alter(hundred, hundred), &[]),
        (alter(hundred, Some(MastersStaffel(80))), &[(implausible, bis)]),
        (alter(hundred, None), &[(implausible, bis)]),
        (alter(Some(Masters(25)), Some(Masters(25))), &[(implausible, von), (implausible, bis)]),
        // Ein Jahrgang als Altersklasse.
        (alter(Some(Masters(2010)), None), &[(implausible, von)]),
        (
            Wertungsklasse::Unbekannt { code: "JG".into(), von: "A".into(), bis: "A".into() },
            &[(invalid, typ), (invalid, von)],
        ),
    ];
    for (klasse, expected) in cases {
        println!("{klasse}");
        expect(|l| l.staffeln[0].klasse = klasse.clone(), expected);
    }
}

#[test]
fn besetzung_einer_staffel() {
    let besetzung = |l: &mut Vereinsmeldeliste, positions: [u8; 2]| {
        l.staffeln[0].starts[0].besetzung =
            positions.into_iter().zip(1..).map(|(p, id)| Staffelschwimmer::new(p, id)).collect();
    };
    // „Alle oder keiner“ verlangt die Norm nur in den Ergebnislisten.
    expect(|l| besetzung(l, [1, 4]), &[]);
    expect(|l| l.staffeln[0].starts[0].besetzung.clear(), &[]);
    let path = |index| format!("staffeln[0].starts[0].besetzung[{index}].position");
    let invalid = DiagnosticCode::InvalidValue;
    expect(|l| besetzung(l, [0, 5]), &[(invalid, &path(0)), (invalid, &path(1))]);
    // Verweise und doppelte Einträge prüfen die Zeilenregeln.
    expect(
        |l| besetzung(l, [1, 1]),
        &[(DiagnosticCode::DuplicateEntry, "staffeln[0].starts[0].besetzung[1].position")],
    );
}

/// Der Pfad führt zu der Angabe, die zu ändern ist, nicht nur zur Person oder Staffel.
#[test]
fn doppelte_eintraege_nennen_ihre_stelle() {
    let duplicate = DiagnosticCode::DuplicateEntry;
    expect(
        |l| l.personen[0].starts.push(Start::new(1)),
        &[(duplicate, "personen[0].starts[1].wettkampf")],
    );
    expect(
        |l| l.staffeln[0].starts.push(Staffelstart::new(2)),
        &[(duplicate, "staffeln[0].starts[1].wettkampf")],
    );
    expect(
        |l| l.staffeln[0].starts[0].besetzung[2].person = 1,
        &[(duplicate, "staffeln[0].starts[0].besetzung[2].person")],
    );
}

/// Eindeutig, aber vermutlich ein Versehen.
#[test]
fn verdaechtiges_ist_eine_warnung() {
    let warnings = |change: &dyn Fn(&mut Vereinsmeldeliste)| -> Vec<(DiagnosticCode, String)> {
        let mut liste = meldung();
        change(&mut liste);
        let datei = dsv::write(&liste, Version::Dsv8).unwrap();
        let found = datei.diagnostics().iter();
        found.map(|d| (d.code, d.path.clone().unwrap_or_default())).collect()
    };
    let mismatch = (DiagnosticCode::StartTypeMismatch, "personen[0].starts[0].wettkampf".into());
    assert_eq!(warnings(&|l| l.personen[0].geschlecht = Geschlecht::Maennlich), [mismatch]);
    for fits in [Geschlecht::Weiblich, Geschlecht::Divers] {
        assert_eq!(warnings(&|l| l.personen[0].geschlecht = fits.clone()), []);
    }
    let gemischt = |l: &mut Vereinsmeldeliste| {
        l.wettkaempfe[0].geschlecht = Geschlecht::Gemischt;
        l.wettkaempfe[0].strecke.starter = Some(1);
        l.personen[0].geschlecht = Geschlecht::Maennlich;
    };
    assert_eq!(warnings(&gemischt), []);

    let duplicate = DiagnosticCode::DuplicateEntry;
    assert_eq!(
        warnings(&|l| l.personen[2].dsv_id = Some(123_456)),
        [(duplicate, "personen[2].dsvId".into())]
    );
    let zweite = |mannschaft| {
        move |l: &mut Vereinsmeldeliste| {
            let klasse = Wertungsklasse::jahrgang(2012, 2013);
            l.staffeln.push(Staffel::new(2, mannschaft, klasse).start(Staffelstart::new(2)));
        }
    };
    assert_eq!(warnings(&zweite(1)), [(duplicate, "staffeln[1].mannschaft".into())]);
    assert_eq!(warnings(&zweite(2)), []);
}

#[test]
fn namen_ohne_lateinische_zeichen() {
    let mut liste = meldung();
    liste.veranstaltung.ort = "東京".to_owned();
    liste.verein.name = "水泳".to_owned();
    let datei = dsv::write(&liste, Version::Dsv8).unwrap();
    assert_eq!(datei.name(), "2027-01-10-Ort-0123-Me.DSV8");
    let found: Vec<_> = datei
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.path.as_deref().unwrap(), d.value.as_deref().unwrap()))
        .collect();
    let code = DiagnosticCode::ReplacedInFileName;
    assert_eq!(found, [(code, "veranstaltung.ort", "東京"), (code, "verein.name", "水泳")]);
    let text = datei.diagnostics()[1].message(Language::De);
    assert!(text.contains("Aus „水泳“ lässt sich kein Dateiname bilden; dort steht „0123“."));
}

/// Zu viele Personen in einer Staffel verschwinden nicht, `write` lehnt sie ab.
#[test]
fn besetzung_schneidet_nicht_ab() {
    let start = Staffelstart::new(2).besetzung(1..=300);
    assert_eq!(start.besetzung.len(), 300);
    let mut liste = meldung();
    liste.staffeln[0].starts = vec![start];
    assert!(dsv::write(&liste, Version::Dsv8).is_err());
}

/// `SPR` ist die Gruppe der Sprecher; beim Einsatzwunsch heißt es `SP`.
#[test]
fn spr_als_einsatzwunsch() {
    let gelesen = read(&MELDUNG.replace("KARIABSCHNITT:4;2;SP;", "KARIABSCHNITT:4;2;SPR;"));
    assert!(gelesen.is_complete());
    let befund = gelesen.diagnostics.iter().find(|d| d.value.as_deref() == Some("SPR")).unwrap();
    assert_eq!(
        (befund.code, befund.severity, befund.expected.as_deref()),
        (DiagnosticCode::UnknownCode, Severity::Warning, Some("SP"))
    );
    let datei = dsv::write(&gelesen.liste, gelesen.version).unwrap();
    assert!(datei.text().contains("KARIABSCHNITT:4;2;SP;"));
}

/// SB10 gibt es nicht. Gelesen wird es, weil echte Dateien es enthalten.
#[test]
fn sb10_wird_nur_gelesen() {
    let gelesen = read(&MELDUNG.replace("S10;SB9;", "S10;SB10;"));
    assert!(gelesen.is_complete() && !gelesen.has_errors());
    let path = "personen[0].handicap.brust".to_owned();
    assert_eq!(errors(&gelesen.liste, gelesen.version)[..], [(DiagnosticCode::UnknownCode, path)]);
}

#[test]
fn liest_die_synthetische_meldung() {
    let gelesen = read(MELDUNG);
    assert!(gelesen.is_complete());
    let liste = gelesen.liste;
    assert_eq!(liste.kampfrichter[0].nummer, Some(1));
    assert_eq!(liste.kampfrichter[0].einsaetze.len(), 5);
    assert_eq!(liste.kampfrichter[2].einsaetze[4].wunsch, None);
    assert_eq!(liste.personen[0].nationen, ["GER", "POL", "UKR"]);
    assert_eq!(liste.personen[0].trainer, Some(1));
    assert_eq!(liste.personen[1].starts[0].meldezeit, None);
    assert_eq!(liste.staffeln[0].starts[0].besetzung[2], Staffelschwimmer::new(3, 3));

    let index = liste.index();
    assert_eq!(index.person(3).map(|p| p.name.as_str()), Some("Muster, Alex"));
    assert_eq!(index.trainer(2).map(|t| t.name.as_str()), Some("Trainer, Tom"));
    assert_eq!(index.wettkampf(4).map(|w| w.strecke), Some(Strecke::staffel(4, 25_000)));
    let ids: Vec<_> = index.starts(5).iter().map(|(person, _)| person.id).collect();
    assert_eq!(ids, [2, 3]);
    assert_eq!(index.staffeln(4).len(), 2);
    assert!(index.starts(99).is_empty() && index.wettkampf(99).is_none());
}

/// Zeilen ohne Ziel haben im Modell keinen Platz und stehen in `losses`.
#[test]
fn zeilen_ohne_ziel_gehen_nicht_still_verloren() {
    for row in [
        "KARIABSCHNITT:99;1;;",
        "HANDICAP:99;;;AB;AB;AB;;",
        "HANDICAP:1;;;AB;AB;AB;;",
        "STARTPN:99;1;;",
        "STARTST:99;4;;",
        "STAFFELPERSON:9001;5;1;4;",
        "VEREIN:SV Zwei;1234;10;GER;J;",
    ] {
        let gelesen = read(&MELDUNG.replace("DATEIENDE", &format!("{row}\r\nDATEIENDE")));
        assert_eq!(gelesen.liste.losses.len(), 1, "{row}");
        assert_eq!(gelesen.liste.losses[0].value, row);
        assert!(dsv::write(&gelesen.liste, gelesen.version).is_err(), "{row}");
    }
}

/// Jedes Feld einmal verfälscht: Entweder verweigert `write`, oder der Text steht wieder da.
#[test]
fn verfaelschte_felder_gehen_nicht_still_verloren() {
    let lines: Vec<&str> = MELDUNG.lines().collect();
    for (number, line) in lines.iter().enumerate().skip(1) {
        let Some((name, fields)) = line.split_once(':') else { continue };
        let fields: Vec<&str> = fields.strip_suffix(';').unwrap().split(';').collect();
        for position in 0..fields.len() {
            let mut fields = fields.clone();
            fields[position] = "§§§";
            let changed = format!("{name}:{};", fields.join(";"));
            let mut lines = lines.clone();
            lines[number] = &changed;
            let gelesen = read(&lines.join("\n"));
            match dsv::write(&gelesen.liste, gelesen.version) {
                Err(error) => assert!(
                    !gelesen.diagnostics.is_empty()
                        || error.diagnostics().iter().any(|d| d.element.as_deref() == Some(name)),
                    "{changed}"
                ),
                Ok(datei) => assert!(datei.text().contains("§§§"), "{changed}"),
            }
        }
    }
}

/// Zufällig veränderte Dateien: Was `write` annimmt, liest sich gleich wieder.
#[test]
fn veraenderte_dateien_ueberstehen_die_rundreise() {
    const VALUES: [&str; 22] = [
        "",
        "0",
        "0000",
        "1",
        "2",
        "3",
        "4",
        "5",
        "99",
        "2008",
        "9999",
        "A",
        "100+",
        "JG",
        "AK",
        "V",
        "E",
        "F",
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
    let (mut written, runs) = (0, 5000);
    for _ in 0..runs {
        let mut lines: Vec<String> = MELDUNG.lines().map(str::to_owned).collect();
        for _ in 0..=random(2) {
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
        let Ok(gelesen) = dsv::read_as::<Vereinsmeldeliste>(&text) else { continue };
        let Ok(datei) = dsv::write(&gelesen.liste, gelesen.version) else { continue };
        written += 1;
        let wieder = read(datei.text());
        assert!(!wieder.has_errors() && wieder.is_complete(), "{:?}\n{text}", wieder.diagnostics);
        assert_eq!(wieder.liste, gelesen.liste, "{text}");
    }
    println!("{written} von {runs} veränderten Dateien geschrieben");
    assert!(written > runs / 10, "nur {written} von {runs} geschrieben");
}

#[test]
fn gepackt_ergibt_dasselbe() {
    let datei = dsv::write(&meldung(), Version::Dsv8).unwrap();
    let gepackt = datei.pack().unwrap();
    assert_eq!(gepackt.name, "2027-01-10-Haren-SVMusterstadt-Me.DSV8z");
    let mut gelesen = dsv::read(&gepackt.bytes).unwrap();
    assert_eq!(gelesen.name.take().as_deref(), Some(datei.name()));
    assert_eq!(gelesen, dsv::read(datei.text()).unwrap());
    let entpackt = dsv::unpack(&gepackt.bytes).unwrap();
    assert_eq!((entpackt.name.as_deref(), &*entpackt.text), (Some(datei.name()), datei.text()));
    assert_eq!(dsv::unpack(datei.text()).unwrap().name, None);
    let dokument = dsv::Document::parse(&gepackt.bytes).unwrap();
    assert_eq!((dokument.name(), dokument.as_str()), (Some(datei.name()), datei.text()));
    let error = dsv::write(&meldung(), Version::Dsv7).unwrap().pack().unwrap_err();
    assert_eq!(error, dsv::PackError::NotDsv8);
}

/// Der Kommentar zum ersten Wettkampf, wenn die Zeile so endet.
fn kommentar(ende: &str) -> Option<String> {
    let zeile = MELDUNG.lines().find(|zeile| zeile.starts_with("WETTKAMPF:")).unwrap();
    let text = MELDUNG.replacen(zeile, &format!("{zeile}{ende}"), 1);
    let gelesen = dsv::read_as::<Vereinsmeldeliste>(&text).unwrap();
    assert!(gelesen.is_complete() && !gelesen.has_errors());
    let mut warnungen =
        gelesen.diagnostics.iter().filter(|d| d.code == DiagnosticCode::ForbiddenCharacter);
    let ersetzt = warnungen.next();
    assert_eq!(
        ersetzt.is_some(),
        ende.contains([';', '\t'])
            || ende.matches("*)").count() > 1
            || ende.matches("(*").count() > 1,
        "{ende:?}"
    );
    if let Some(warnung) = ersetzt {
        assert_eq!(warnung.path.as_deref(), Some("wettkaempfe[0].kommentar"));
        assert!(warnung.message(Language::De).contains("ersetzt"));
    }
    // Gelesenes lässt sich immer schreiben, und der Kommentar bleibt.
    let datei = dsv::write(&gelesen.liste, Version::Dsv8).unwrap();
    assert_eq!(read(datei.text()).liste, gelesen.liste);
    gelesen.liste.wettkaempfe.into_iter().next()?.kommentar
}

#[test]
fn kommentar_am_wettkampf() {
    let cases = [
        ("", None),
        (" (* 25m Brustlage *)", Some("25m Brustlage")),
        ("(*eng*)  ", Some("eng")),
        (" (**)", None),
        (" (* a *) (* b *)", Some("a b")),
        (" (* a (* b *)", Some("a b")),
        (" (* a; b *)", Some("a, b")),
        (" (* a\tb;*)", Some("a b,")),
        (" (*(*)*)", Some(")")),
        (" (*;*)", Some(",")),
        // Eine eigene Zeile gehört zu keinem Wettkampf.
        ("\r\n(* Mittagspause *)", None),
    ];
    for (ende, erwartet) in cases {
        assert_eq!(kommentar(ende).as_deref(), erwartet, "{ende:?}");
    }
}

#[test]
fn nach_dsv7_und_zurueck() {
    let alt = read(MELDUNG).liste;
    let neu = dsv::convert(alt.clone(), Version::Dsv7);
    let dropped: Vec<_> = neu
        .changes
        .iter()
        .filter(|c| c.kind == ChangeKind::Dropped)
        .map(|c| (c.path.as_str(), c.before.as_deref().unwrap()))
        .collect();
    assert_eq!(dropped[0], ("verein.lastschrift", "true"));
    assert!(dropped.contains(&("kampfrichter[0].geschlecht", "weiblich")), "{dropped:?}");
    assert!(dropped.iter().any(|(path, _)| path.starts_with("trainer[0]")), "{dropped:?}");
    assert_eq!(neu.liste.verein.lastschrift, None);
    assert!(neu.liste.kampfrichter.iter().all(|k| k.geschlecht.is_none()));
    assert!(neu.liste.trainer.iter().all(|t| t.geschlecht.is_none()));

    // DSV8 verlangt nichts davon.
    let wieder = dsv::convert(neu.liste.clone(), Version::Dsv8);
    assert_eq!((wieder.liste, wieder.changes), (neu.liste, vec![]));
    assert_eq!(dsv::convert(alt.clone(), Version::Dsv8).liste, alt);
}

#[test]
fn laufende_nummer_ab_eins() {
    let options = dsv::WriteOptions::new(Version::Dsv8);
    let datei = options.sequence_number(1).write(&meldung()).unwrap();
    assert_eq!(datei.name(), "2027-01-10-Haren1-SVMusterstadt-Me.DSV8");
    let error = options.sequence_number(0).write(&meldung()).unwrap_err();
    assert_eq!(error.diagnostics().len(), 1);
    assert_eq!(error.diagnostics()[0].path.as_deref(), Some("sequence_number"));
}

/// Auch der Name eines Elements kann fremder Text sein.
#[test]
fn saetze_kuerzen_lange_elementnamen() {
    let name = "Mustermann Max ".repeat(50);
    let gelesen = read(&MELDUNG.replace("DATEIENDE", &format!("{name}:1;\r\nDATEIENDE")));
    assert!(!gelesen.diagnostics.is_empty());
    for befund in &gelesen.diagnostics {
        let satz = befund.message(Language::De);
        assert!(!satz.contains(&"Mustermann Max ".repeat(3)), "{satz}");
    }
}

/// Beim Lesen ist die fehlende Kennzahl eine Warnung; die Datei bleibt benutzbar.
#[test]
fn fehlende_kennzahl_beim_lesen() {
    let zeile = MELDUNG.lines().find(|line| line.starts_with("VEREIN:")).unwrap();
    let gelesen = read(&MELDUNG.replace(zeile, "VEREIN:SV Musterstadt;0;10;GER;J;"));
    let found = gelesen.diagnostics.iter().find(|d| d.path.as_deref() == Some("verein.kennzahl"));
    let found = found.unwrap();
    let expected = (DiagnosticCode::ConditionalFieldRequired, Severity::Warning);
    assert_eq!((found.code, found.severity), expected);
    assert!(!gelesen.has_errors() && gelesen.is_complete());
}

/// Die Tabelle nennt Aus- und Nachschwimmen hier nicht. Eine echte Meldeliste führt eines; deshalb
/// eine Warnung und kein Fehler. Zwischenlauf und Finale bleiben ein Hinweis.
#[test]
fn aus_und_nachschwimmen_sind_eine_warnung() {
    let zeile = MELDUNG.lines().find(|line| line.starts_with("WETTKAMPF:5;E;")).unwrap();
    for (art, severity) in
        [("A", Severity::Warning), ("N", Severity::Warning), ("F", Severity::Info)]
    {
        let anders = zeile.replacen(";E;", &format!(";{art};"), 1);
        let gelesen = read(&MELDUNG.replace(zeile, &anders));
        let index = gelesen.liste.wettkaempfe.iter().position(|w| w.nummer == 5).unwrap();
        let path = format!("wettkaempfe[{index}].art");
        for found in [gelesen.diagnostics, dsv::check(&gelesen.liste, Version::Dsv8)] {
            let found = found.iter().find(|d| d.path.as_deref() == Some(&path)).unwrap();
            assert_eq!((found.code, found.severity), (DiagnosticCode::UnlistedCode, severity));
        }
    }
}
