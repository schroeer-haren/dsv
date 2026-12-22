//! `Document`: Jede Datei bleibt, wie sie ist, und eine Änderung trifft nur ihr Feld.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::path::Path;
use std::time::{Duration, Instant};

use dsv::{Code, Document, EditError, Element, FieldEdit, Language, LineKind, Severity};
use proptest::prelude::*;

const KOPF: &str = "FORMAT:Vereinsergebnisliste;8;\n";

fn document(text: &str) -> Document {
    Document::parse(text).unwrap()
}

/// Der Text nach einer Änderung in Zeile 2.
fn edited(line: &str, field: &str, value: &str) -> Result<String, EditError> {
    let mut document = document(&format!("{KOPF}{line}"));
    let result = document.set_field(2, field, value);
    let text = document.as_str().strip_prefix(KOPF).unwrap().to_owned();
    if result.is_err() {
        assert_eq!(text, line, "ein Fehler darf nichts ändern");
    }
    result.map(|()| text)
}

fn fixtures() -> impl Iterator<Item = (String, Vec<u8>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    ["real", "synth"].into_iter().flat_map(move |folder| {
        std::fs::read_dir(root.join(folder)).unwrap().map(|entry| {
            let path = entry.unwrap().path();
            (path.display().to_string(), std::fs::read(path).unwrap())
        })
    })
}

#[test]
fn liest_auch_unbekannte_und_kaputte_dateien() {
    for (text, listenart, version) in [
        ("FORMAT: Wettkampfergebnisliste;6;\r\nPNERGEBNIS:1;\r\n", "Wettkampfergebnisliste", "6"),
        ("(* x *)\nformat:Startliste;99\nirgendwas", "Startliste", "99"),
        ("\u{feff}FORMAT:;;\n\n(* offen\n:::;;;\0\r\r\n", "", ""),
    ] {
        let document = document(text);
        assert_eq!(document.as_bytes(), text.as_bytes());
        assert_eq!(document.listenart(), Some(listenart));
        assert_eq!(document.version(), Some(version));
        let joined: String = document.lines().flat_map(|l| [l.text, l.ending]).collect();
        assert_eq!(joined, text);
    }
    assert_eq!(document("DATEIENDE").listenart(), None);
}

#[test]
fn nennt_felder_beim_namen() {
    let text = format!("{KOPF}abschnitt: 1 ;15.03.2026;09:00;N;\nABSCHNITT:2;\nQUATSCH:1;\n");
    let document = document(&text);
    let elements: Vec<Element<'_>> = document.elements().collect();
    let names: Vec<_> = elements[1].field_names().collect();
    assert_eq!(names.len(), 4);
    assert_eq!(names[1], "abschnittsdatum");
    assert_eq!(elements[1].field("abschnittsdatum"), Some("15.03.2026"));
    assert_eq!(elements[2].field("abschnittsdatum"), None);
    assert_eq!(elements[3].field_names().count(), 0);
    // `FORMAT` ist überall gleich.
    assert_eq!(elements[0].field("version"), Some("8"));
}

#[test]
fn aendert_nur_das_feld() {
    let set = |line, value| edited(line, "abschnittsdatum", value);
    for (line, expected) in [
        ("ABSCHNITT: 1 ; 2 ;3; 4 ;  (* c; *) ", "ABSCHNITT: 1 ;X;3; 4 ;  (* c; *) "),
        ("(* a: b; *) ABSCHNITT:1;2;3;;", "(* a: b; *) ABSCHNITT:1;X;3;;"),
        ("\tABSCHNITT :1;2\t", "\tABSCHNITT :1;X\t"),
        ("ABSCHNITT:1;;;;überzählig;", "ABSCHNITT:1;X;;;überzählig;"),
    ] {
        assert_eq!(set(line, "X").as_deref(), Ok(expected));
    }
    assert_eq!(set("ABSCHNITT:1;2;", " ü (* x *) ").as_deref(), Ok("ABSCHNITT:1; ü (* x *) ;"));
}

/// Ohne Semikolon am Ende wäre das leere Feld weg und die Klammer ein Kommentar.
#[test]
fn schliesst_die_zeile_wenn_das_feld_sonst_verschwaende() {
    let set = |line, value| edited(line, "abschnittsdatum", value);
    assert_eq!(set("ABSCHNITT:1;2", "").as_deref(), Ok("ABSCHNITT:1;;"));
    assert_eq!(set("ABSCHNITT:1;2", "(* x *)").as_deref(), Ok("ABSCHNITT:1;(* x *);"));
    assert_eq!(edited("ABSCHNITT:", "abschnittsnr", "1").as_deref(), Ok("ABSCHNITT:1;"));
}

#[test]
fn traegt_fehlende_felder_nach() {
    for (line, expected) in [
        ("ABSCHNITT:1; (* c *)", "ABSCHNITT:1;;N; (* c *)"),
        ("ABSCHNITT:1", "ABSCHNITT:1;;N"),
        (" ABSCHNITT ", " ABSCHNITT :;;N;"),
    ] {
        assert_eq!(edited(line, "anfangszeit", "N").as_deref(), Ok(expected));
    }
    let mut document = document("FORMAT:Vereinsmeldeliste;");
    document.set_field(1, "version", "8").unwrap();
    assert_eq!((document.version(), document.as_str()), (Some("8"), "FORMAT:Vereinsmeldeliste;8;"));
}

#[test]
fn lehnt_ab_was_sich_nicht_aendern_laesst() {
    let line = 2;
    let field = "abschnittsdatum";
    for (text, name, value, expected) in [
        ("", field, "x", EditError::NoElement { line }),
        ("(* ABSCHNITT:1;2;3;4; *)", field, "x", EditError::NoElement { line }),
        (
            "ABSCHNITT:1;2;3;4;",
            "datum",
            "x",
            EditError::UnknownField { line, field: "datum".into() },
        ),
        ("QUATSCH:1;2;", field, "x", EditError::UnknownField { line, field: field.into() }),
        ("ABSCHNITT:1;2;", field, "a;b", EditError::ForbiddenCharacter { line, character: ';' }),
        ("ABSCHNITT:1;2;", field, "a\nb", EditError::ForbiddenCharacter { line, character: '\n' }),
        ("(* a *) ABSCHNITT:1;2;", field, "*)", EditError::NotRepresentable { line }),
    ] {
        assert_eq!(edited(text, name, value).as_ref(), Err(&expected), "{text}");
        assert!(expected.message(Language::De).starts_with("Zeile 2: "));
        assert_eq!(expected.message(Language::En), expected.to_string());
    }

    // Felder von DSV6 kennt die Bibliothek nicht.
    let mut alt = document("FORMAT:Wettkampfergebnisliste;6;\nABSCHNITT:1;2;");
    assert!(matches!(alt.set_field(2, field, "x"), Err(EditError::UnknownField { .. })));
}

#[test]
fn aendert_alles_oder_nichts() {
    let text = format!("{KOPF}ABSCHNITT:1;2;3;4;\n");
    let mut document = document(&text);
    let edits =
        [FieldEdit::new(2, "abschnittsdatum", "a"), FieldEdit::new(9, "abschnittsdatum", "b")];
    assert_eq!(document.set_fields(edits.clone()), Err(EditError::NoElement { line: 9 }));
    assert_eq!(document.as_str(), text);

    // Bei zwei Änderungen am selben Feld gilt die letzte.
    let [first, _] = edits;
    document.set_fields([first, FieldEdit::new(2, "abschnittsdatum", "c")]).unwrap();
    assert_eq!(document.as_str(), text.replace(";2;", ";c;"));
}

/// In jeder echten Datei jedes erste benannte Feld ändern; alles andere bleibt.
#[test]
fn aendert_echte_dateien_nur_an_ihrem_feld() {
    let mut changed = 0;
    for (name, bytes) in fixtures() {
        let before = Document::parse(&bytes).unwrap();
        let edits: Vec<FieldEdit> = before
            .elements()
            .filter(|e| e.name() != "FORMAT")
            .filter_map(|e| {
                let field = e.field_names().next()?;
                e.field(field)?;
                Some(FieldEdit::new(e.line(), field, "§"))
            })
            .collect();
        changed += edits.len();
        let mut after = before.clone();
        after.set_fields(edits).unwrap();

        assert_eq!(before.lines().count(), after.lines().count(), "{name}");
        for (old, new) in before.lines().zip(after.lines()) {
            assert_eq!(old.ending, new.ending, "{name}");
            let known = |line: LineKind<'_>| match line {
                LineKind::Element(e) => e.name() != "FORMAT" && e.field_names().next().is_some(),
                LineKind::Comment | LineKind::Blank => false,
            };
            if !known(old.kind) || old.text == new.text {
                assert_eq!(old.text, new.text, "{name}");
                continue;
            }
            // Vor dem ersten Feld steht der Name, dahinter das nächste Semikolon.
            let (label, rest) = old.text.split_once(':').unwrap();
            let rest = rest.find(';').map_or("", |end| &rest[end..]);
            assert_eq!(new.text, format!("{label}:§{rest}"), "{name}");
        }
    }
    println!("{changed} Felder geändert");
    assert!(changed > 100_000);
}

/// Zeilenenden vom alten Mac ergeben dasselbe Modell, mit einem einzigen Befund.
#[test]
fn liest_einzelne_cr_als_zeilenende() {
    let original = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
    let text = original.replace("\r\n", "\n").replace('\n', "\r");
    assert_eq!(document(&text).as_bytes(), text.as_bytes());
    let (gelesen, erwartet) = (dsv::read(&text).unwrap(), dsv::read(original).unwrap());
    assert_eq!(gelesen.liste, erwartet.liste);
    let cr: Vec<_> =
        gelesen.diagnostics.iter().filter(|d| d.code == Code::BareCarriageReturn).collect();
    assert_eq!(cr.len(), 1);
    assert_eq!((cr[0].line, cr[0].severity), (Some(1), Severity::Warning));
}

/// Wie in 1.2.0: Ein Element hinter einem Kommentar zählt, eine gestrichene Zeile nie.
#[test]
fn befunde_zu_kommentaren() {
    let verein = include_str!("../../../test/fixtures/synth/vereinsergebnis.dsv8");
    let wertung = "WERTUNG:1;V;1;JG;0;9999;;Offene Wertung;";
    let original = dsv::read(verein).unwrap();
    let befund = |text: &str, code| {
        let gelesen = dsv::read(text).unwrap();
        let befund = gelesen.diagnostics.iter().find(|d| d.code == code).unwrap();
        assert_eq!(befund.line, Some(37));
        (befund.severity, gelesen.liste)
    };
    assert_eq!(verein.lines().nth(36), Some(wertung));

    let vermerk = verein.replace(wertung, &format!("(* geprüft *) {wertung}"));
    let (severity, liste) = befund(&vermerk, Code::ElementAfterComment);
    assert_eq!((severity, &liste), (Severity::Info, &original.liste));

    let gestrichen = verein.replace(wertung, &format!("(* (* geprüft *) {wertung} *)"));
    let (severity, liste) = befund(&gestrichen, Code::MalformedComment);
    assert_eq!(severity, Severity::Warning);
    assert_ne!(liste, original.liste);
}

/// Zeilen, an denen ein unbedachter Lexer quadratisch arbeitet. Die Grenze ist weit: Linear
/// dauert es Sekundenbruchteile, quadratisch viele Minuten.
#[test]
fn bleibt_bei_langen_zeilen_linear() {
    let n = 100_000;
    let start = Instant::now();
    for line in [
        format!("A:{}", ";(*".repeat(n)),
        format!("A:{}*)", ";(*".repeat(n)),
        format!("A:{}*)", "(* ".repeat(n)),
        format!("A:{}*)", "(*  *)".repeat(n)),
        "(*".repeat(n),
        "(**)".repeat(n),
        format!("{}ERZEUGER:{}", "(* *) ".repeat(n), ";".repeat(n)),
        format!("(* *){}", "(* *)x".repeat(n)),
        format!("(* *)ERZEUGER:;{}", "(*".repeat(n)),
        format!("ERZEUGER:{}", ";".repeat(n)),
        format!("ERZEUGER:a{}b", " ".repeat(n)),
        ":".repeat(n),
        "\n".repeat(n),
        "ERZEUGER:1;\n".repeat(n),
        "(* a *) ERZEUGER:1;\n".repeat(n),
    ] {
        for text in [format!("{line}\n{KOPF}"), format!("{KOPF}{line}")] {
            let mut document = document(&text);
            assert!(document.elements().map(|e| e.fields().count()).sum::<usize>() > 0);
            let edits: Vec<_> = document
                .elements()
                .filter(|e| e.field("software").is_some())
                .map(|e| FieldEdit::new(e.line(), "software", "x"))
                .collect();
            document.set_fields(edits).unwrap();
            let _ = dsv::read(&text);
        }
    }
    assert!(start.elapsed() < Duration::from_secs(120), "{:?}", start.elapsed());
}

/// Zeilen aus den Bausteinen, an denen sich Deutungen scheiden.
fn zeile() -> impl Strategy<Value = String> {
    let baustein = prop_oneof![
        3 => Just("ABSCHNITT:"),
        3 => Just(";"),
        2 => Just("(*"),
        2 => Just("*)"),
        1 => Just(":"),
        1 => Just(" "),
        1 => Just("\t"),
        1 => Just("1"),
        1 => Just("ä€"),
        1 => Just("\u{feff}"),
        1 => Just("\u{85}"),
        1 => Just("DATEIENDE"),
        1 => Just("\r"),
    ];
    proptest::collection::vec(baustein, 0..14).prop_map(|parts| parts.concat())
}

fn inhalt() -> impl Strategy<Value = String> {
    prop_oneof!["[a-zä ()*:€0-9]{0,12}", Just("(* x *)".to_owned()), Just("*)".to_owned())]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn aenderungen_treffen_nur_ihr_feld(
        lines in proptest::collection::vec(zeile(), 1..6),
        line in 1..8_u32,
        field in proptest::sample::select(vec![
            "abschnittsnr", "abschnittsdatum", "anfangszeit", "relativeAngabe", "listart",
        ]),
        value in inhalt(),
        crlf in any::<bool>(),
    ) {
        let text = format!("{KOPF}{}", lines.join(if crlf { "\r\n" } else { "\n" }));
        let before = document(&text);
        let mut after = before.clone();
        let result = after.set_field(line, field, &value);
        let old: Vec<_> = before.lines().collect();
        if result.is_err() {
            prop_assert_eq!(after.as_str(), text);
            return Ok(());
        }
        let new: Vec<_> = after.lines().collect();
        prop_assert_eq!(old.len(), new.len());
        for (old, new) in old.iter().zip(&new) {
            prop_assert_eq!(old.ending, new.ending);
            if old.number != line {
                prop_assert_eq!(old.text, new.text);
                continue;
            }
            let (LineKind::Element(a), LineKind::Element(b)) = (old.kind, new.kind) else {
                panic!("{old:?} {new:?}");
            };
            prop_assert_eq!(a.name(), b.name());
            prop_assert_eq!(a.comment(), b.comment());
            prop_assert_eq!(a.leading_comment(), b.leading_comment());
            let position = a.field_names().position(|name| name == field).unwrap();
            let mut expected: Vec<_> = a.fields().collect();
            expected.resize(expected.len().max(position + 1), "");
            expected[position] = value.trim_matches([' ']);
            prop_assert_eq!(b.fields().collect::<Vec<_>>(), expected);
        }
    }

    /// Beim Lesen wie im `Document` gilt dieselbe Zeile als dasselbe Element.
    #[test]
    fn beliebiger_text_bleibt_erhalten(text in "(\\PC|[\r\n;:(*) \u{feff}]){1,200}") {
        let document = document(&text);
        let joined: String = document.lines().flat_map(|l| [l.text, l.ending]).collect();
        prop_assert_eq!(&joined, &text);
        for element in document.elements() {
            let line = document.lines().nth(element.line() as usize - 1).unwrap();
            prop_assert!(line.text.contains(element.name()));
            for field in element.fields() {
                prop_assert!(line.text.contains(field) && !field.contains(';'));
            }
        }
    }
}
