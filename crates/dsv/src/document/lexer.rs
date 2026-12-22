//! Zerlegt Text in Zeilen und Zeilen in Felder. Kopiert nichts.

use alloc::vec::Vec;

use crate::diagnostic::ReadError;

pub(crate) const BOM: char = '\u{feff}';

/// Prüft die Kodierung.
pub(crate) fn decode(data: &[u8]) -> Result<&str, ReadError> {
    if data.is_empty() {
        return Err(ReadError::Empty);
    }
    core::str::from_utf8(data).map_err(|error| {
        let valid = data.get(..error.valid_up_to()).unwrap_or_default();
        let valid = core::str::from_utf8(valid).unwrap_or_default();
        let line = lines(valid).last().map_or(1, |last| {
            // Hinter einem Zeilenende beginnt schon die nächste Zeile.
            last.number.saturating_add(u32::from(!last.ending.is_empty()))
        });
        ReadError::InvalidEncoding { line }
    })
}

/// Eine Zeile ohne Deutung.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RawLine<'a> {
    pub(crate) number: u32,
    pub(crate) text: &'a str,
    pub(crate) ending: &'a str,
}

/// Zerlegt an `\r\n`, `\n` und einem einzelnen `\r`. Ohne das letzte wäre eine Datei mit
/// Zeilenenden vom alten Mac eine einzige Zeile. `\r\r\n` entsteht, wenn ein Programm
/// Zeilenenden doppelt umwandelt, und ist auch nur ein Ende.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = RawLine<'_>> {
    let mut rest = text;
    let mut number = 0_u32;
    core::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let end = rest.bytes().position(|b| matches!(b, b'\r' | b'\n')).unwrap_or(rest.len());
        let (text, tail) = rest.split_at(end);
        let ending = ["\r\r\n", "\r\n"].into_iter().find(|ending| tail.starts_with(ending));
        let length = ending.map_or(tail.len().min(1), str::len);
        let (ending, next) = tail.split_at(length);
        rest = next;
        number = number.saturating_add(1);
        Some(RawLine { number, text, ending })
    })
}

/// Inhalt einer Zeile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lexed<'a> {
    Blank,
    /// `malformed`: Der Kommentar ist nicht geschlossen, oder dahinter steht etwas, das
    /// nicht sicher ein Element ist. `lost` nennt das Element, wenn dort erkennbar eins steht
    /// und nicht eindeutig gestrichen ist.
    Comment {
        malformed: bool,
        lost: Option<&'a str>,
    },
    Element(RawElement<'a>),
}

/// Eine Elementzeile: Name, Feldliste und Kommentare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawElement<'a> {
    pub(crate) name: &'a str,
    /// Text zwischen Doppelpunkt und letztem Semikolon; `None` ohne Doppelpunkt.
    list: Option<&'a str>,
    /// Beginn der Feldliste in der Zeile, in Bytes.
    list_start: usize,
    /// Kommentare vor dem Element.
    pub(crate) leading_comment: Option<&'a str>,
    /// Kommentar hinter dem letzten Feld.
    pub(crate) comment: Option<&'a str>,
    /// Ob die Feldliste mit einem Semikolon endet.
    pub(crate) terminated: bool,
}

impl<'a> RawElement<'a> {
    /// Felder ohne umgebende Leerzeichen.
    pub(crate) fn fields(self) -> Fields<'a> {
        Fields(self.list.map(|list| list.split(';')))
    }

    /// Die Feldliste am Stück, ohne das letzte Semikolon.
    pub(crate) const fn list(self) -> Option<&'a str> {
        self.list
    }

    /// Felder mit ihren Leerzeichen; Teile des Textes der Zeile.
    pub(crate) fn raw_fields(self) -> impl Iterator<Item = &'a str> {
        self.list.into_iter().flat_map(|list| list.split(';'))
    }

    /// Ob es einen Doppelpunkt gibt.
    pub(crate) const fn has_list(self) -> bool {
        self.list.is_some()
    }

    /// Was in seiner Zeile vor und hinter der Feldliste steht.
    pub(crate) fn around_list(self, line: &str) -> (&str, &str) {
        let end = self.list_start + self.list.map_or(0, str::len);
        (line.get(..self.list_start).unwrap_or(line), line.get(end..).unwrap_or_default())
    }
}

/// Die Felder einer Zeile ohne umgebende Leerzeichen.
#[derive(Debug, Clone)]
pub(crate) struct Fields<'a>(Option<core::str::Split<'a, char>>);

impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.0.as_mut()?.next().map(trim)
    }
}

/// Leerraum wie in JavaScript, damit beide Sprachen dieselben Werte sehen. Anders als
/// `char::is_whitespace` zählt U+FEFF dazu, etwa aus aneinandergehängten Dateien, und das
/// Steuerzeichen U+0085 nicht.
fn is_space(c: char) -> bool {
    c == BOM || (c != '\u{85}' && c.is_whitespace())
}

/// Entfernt Leerraum an beiden Enden.
pub(crate) fn trim(text: &str) -> &str {
    // Fast jedes Feld beginnt und endet mit einem sichtbaren ASCII-Zeichen.
    match text.as_bytes() {
        [] | [b'!'..=b'~'] | [b'!'..=b'~', .., b'!'..=b'~'] => text,
        _ => text.trim_matches(is_space),
    }
}

fn trim_start(text: &str) -> &str {
    text.trim_start_matches(is_space)
}

fn trim_end(text: &str) -> &str {
    text.trim_end_matches(is_space)
}

/// Deutet eine Zeile ohne Zeilenende.
pub(crate) fn lex(line: &str) -> Lexed<'_> {
    let content = trim_start(line);
    if content.is_empty() {
        Lexed::Blank
    } else if content.starts_with("(*") {
        lex_comment_line(line)
    } else {
        Lexed::Element(lex_element(line, 0))
    }
}

/// Deutet eine Zeile, die mit einem Kommentar beginnt.
///
/// Dahinter kann ein Element stehen, etwa hinter einem Vermerk. Gelesen wird es nur, wenn
/// es bekannt ist und eindeutig außerhalb des Kommentars steht. Bei verschachtelten oder
/// überzähligen Klammern könnte die ganze Zeile gestrichen sein, und ein gestrichener Start
/// darf nicht wieder zur Meldung werden: `(* (* Nachmeldung *) STARTPN:1;1;; *)`.
fn lex_comment_line(line: &str) -> Lexed<'_> {
    let mut rest = trim_start(line);
    let mut nested = false;
    while let Some(comment) = rest.strip_prefix("(*") {
        let Some((inside, behind)) = comment.split_once("*)") else {
            return Lexed::Comment { malformed: true, lost: None };
        };
        nested |= inside.contains("(*");
        rest = trim_start(behind);
    }
    if rest.is_empty() {
        return Lexed::Comment { malformed: false, lost: None };
    }
    // Einen vertippten Namen liest auch der Leser als Element und meldet ihn als unbekannt;
    // sonst fehlte die Zeile im Modell, ohne dass es unter `losses` stünde.
    let name = element_name(rest).or_else(|| misspelled_name(rest));
    let terminated = rest.contains(';') || !rest.contains(':');
    if name.is_some() && terminated && !nested && !has_stray_close(rest) {
        return Lexed::Element(lex_element(line, line.len() - rest.len()));
    }
    // Ein `DATEIENDE` enthält nichts, was fehlen könnte.
    let lost = name.filter(|&name| name != "DATEIENDE" && !is_struck(line));
    Lexed::Comment { malformed: true, lost }
}

/// Ob die äußere Klammer erst am Ende der Zeile schließt, also alles darin gestrichen ist.
fn is_struck(line: &str) -> bool {
    let mut rest = trim(line);
    let mut open = 0_usize;
    while let Some(position) = rest.find(['(', '*']) {
        let (_, bracket) = rest.split_at(position);
        let skip = if bracket.starts_with("(*") {
            open += 1;
            2
        } else if bracket.starts_with("*)") {
            open = open.saturating_sub(1);
            if open == 0 {
                return bracket == "*)";
            }
            2
        } else {
            1
        };
        rest = bracket.get(skip..).unwrap_or_default();
    }
    false
}

/// Ob ein `*)` ohne `(*` davor vorkommt.
fn has_stray_close(text: &str) -> bool {
    let mut open = 0_usize;
    let mut bytes = text.bytes().peekable();
    while let Some(byte) = bytes.next() {
        open = match (byte, bytes.peek()) {
            (b'(', Some(b'*')) => open + 1,
            (b'*', Some(b')')) => match open.checked_sub(1) {
                Some(open) => open,
                None => return true,
            },
            _ => continue,
        };
        bytes.next();
    }
    false
}

/// Der Name, wenn der Text mit einem Element der Norm beginnt, in deren Schreibweise.
///
/// Groß- und Kleinschreibung zählen nicht, wie bei Zeilen ohne Kommentar. Ohne Semikolon ist
/// `Verein: siehe Anlage` aber gewöhnlicher Text und nur `VEREIN:…` ein Element.
fn element_name(text: &str) -> Option<&'static str> {
    let find = |name: &str| ELEMENT_NAMES.into_iter().find(|n| n.eq_ignore_ascii_case(name));
    match text.split_once(':') {
        Some((name, rest)) => {
            let name = trim_end(name);
            find(name).filter(|known| rest.contains(';') || *known == name)
        }
        None => find(trim_end(text)).filter(|&name| name == "DATEIENDE"),
    }
}

/// Der Name, wenn der Text wie ein Element mit einem Tippfehler aussieht: Großbuchstaben, ein
/// Semikolon in der Liste und fast der Name eines Elements. `ACHTUNG: …;` ist keins.
fn misspelled_name(text: &str) -> Option<&str> {
    let (name, rest) = text.split_once(':')?;
    let name = trim_end(name);
    let shape = (4..=24).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_uppercase());
    if !shape || !rest.contains(';') {
        return None;
    }
    let close = |known: &str| {
        let allowed = if known.len() < 6 { 1 } else { 2 };
        known != "DATEIENDE" && distance(known.as_bytes(), name.as_bytes()) <= allowed
    };
    ELEMENT_NAMES.into_iter().any(close).then_some(name)
}

/// Wie viele Buchstaben zu ändern, einzufügen oder zu streichen sind.
fn distance(a: &[u8], b: &[u8]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (index, x) in a.iter().enumerate() {
        let mut diagonal = index;
        let mut left = index + 1;
        let (first, others) = row.split_at_mut(1);
        if let [first] = first {
            *first = left;
        }
        for (above, y) in others.iter_mut().zip(b) {
            let best = (diagonal + usize::from(x != y)).min(*above + 1).min(left + 1);
            diagonal = core::mem::replace(above, best);
            left = best;
        }
    }
    row.last().copied().unwrap_or_default()
}

/// Ob ein Element dieses Namens in irgendeiner Liste vorkommt.
pub(crate) fn is_element_name(name: &str) -> bool {
    ELEMENT_NAMES.into_iter().any(|known| known.eq_ignore_ascii_case(name))
}

/// Alle Elemente der Norm. Eine eigene Liste, weil diese Ebene auch Dateien liest, deren
/// Listenart oder Version das Schema nicht kennt; ein Test vergleicht sie mit dem Schema.
#[rustfmt::skip]
const ELEMENT_NAMES: [&str; 41] = [
    "FORMAT", "ERZEUGER", "VERANSTALTUNG", "VERANSTALTUNGSORT", "AUSSCHREIBUNGIMNETZ",
    "VERANSTALTER", "AUSRICHTER", "MELDEADRESSE", "MELDESCHLUSS", "BANKVERBINDUNG",
    "LASTSCHRIFT", "BESONDERES", "NACHWEIS", "ABSCHNITT", "WETTKAMPF", "WERTUNG",
    "PFLICHTZEIT", "MELDEGELD", "DATEIENDE", "VEREIN", "ANSPRECHPARTNER", "KARIMELDUNG",
    "KARIABSCHNITT", "TRAINER", "PNMELDUNG", "HANDICAP", "STARTPN", "STMELDUNG", "STARTST",
    "STAFFELPERSON", "KAMPFGERICHT", "PNERGEBNIS", "PNZWISCHENZEIT", "PNREAKTION",
    "STERGEBNIS", "STZWISCHENZEIT", "STABLOESE", "PERSON", "PERSONENERGEBNIS", "STAFFEL",
    "STAFFELERGEBNIS",
];

/// Zerlegt die Elementzeile `line`, deren Element beim Byte `start` beginnt. Davor stehen
/// höchstens Kommentare.
fn lex_element(line: &str, start: usize) -> RawElement<'_> {
    let (before, text) = line.split_at(start);
    let leading_comment = Some(trim(before)).filter(|comment| !comment.is_empty());
    let Some((name, rest)) = text.split_once(':') else {
        return RawElement {
            name: trim(text),
            list: None,
            list_start: line.len(),
            leading_comment,
            comment: None,
            terminated: true,
        };
    };
    let (body, comment) = split_comment(rest);
    // Ein Semikolon schließt jedes Feld ab, auch das letzte. Fehlt es dort, zählt das
    // Feld trotzdem: Echte Dateien lassen es weg.
    let body = trim_end(body);
    let list = body.strip_suffix(';');
    RawElement {
        name: trim(name),
        list: Some(list.unwrap_or(body)),
        list_start: line.len() - rest.len(),
        leading_comment,
        comment,
        terminated: list.is_some() || body.is_empty(),
    }
}

/// Trennt einen Kommentar am Zeilenende ab.
///
/// Als Kommentar zählt nur ein `(* … *)` hinter dem letzten Semikolon; in einem Feld ist
/// `(*` gewöhnlicher Text. Gesucht wird von hinten, damit eine Zeile aus lauter `;(*`
/// keinen quadratischen Aufwand erzeugt.
fn split_comment(rest: &str) -> (&str, Option<&str>) {
    let Some(head) = trim_end(rest).strip_suffix("*)") else {
        return (rest, None);
    };
    let mut open = head.rfind("(*");
    while let Some(position) = open {
        let (before, comment) = rest.split_at(position);
        if trim_end(before).ends_with(';') {
            return (before, Some(trim(comment)));
        }
        open = before.rfind("(*");
    }
    (rest, None)
}

/// Sucht das Element `FORMAT`.
pub(crate) fn find_format(text: &str) -> Option<RawElement<'_>> {
    lines(text).find_map(|line| match lex(line.text) {
        Lexed::Element(element) if element.name.eq_ignore_ascii_case("FORMAT") => Some(element),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use std::vec::Vec;

    use super::*;

    fn element(line: &str) -> RawElement<'_> {
        match lex(line) {
            Lexed::Element(element) => element,
            other => panic!("{line:?} ist {other:?}"),
        }
    }

    fn fields(line: &str) -> Vec<&str> {
        element(line).fields().collect()
    }

    #[test]
    fn zerlegt_felder() {
        assert_eq!(fields("A: 1;x ;;"), ["1", "x", ""]);
        assert_eq!(fields("A:1; "), ["1"]);
        assert_eq!(fields("A:"), [""]);
        assert_eq!(fields("DATEIENDE"), [""; 0]);
        assert_eq!(fields("A:1;2"), ["1", "2"]);
        assert!(!element("A:1;2").terminated);
        assert!(element("A:1; ").terminated);
    }

    #[test]
    fn trennt_nur_kommentare_am_ende_ab() {
        let e = element("A:1;2; (* Hinweis; mit Semikolon *) ");
        assert_eq!(e.fields().collect::<Vec<_>>(), ["1", "2"]);
        assert_eq!(e.comment, Some("(* Hinweis; mit Semikolon *)"));
        assert_eq!(fields("A:x (* y *);"), ["x (* y *)"]);
        assert_eq!(fields("A:1;(*)"), ["1", "(*)"]);
    }

    #[test]
    fn erkennt_kommentar_und_leerzeile() {
        for line in ["(* x *)", "  (* x *)  ", "(* a *) (* b *)", "(* STARTPN:11;3;; *)"] {
            assert_eq!(lex(line), Lexed::Comment { malformed: false, lost: None }, "{line}");
        }
        assert!(matches!(lex(" \t"), Lexed::Blank));
        assert_eq!(element("\u{feff}FORMAT:x;").name, "FORMAT");
    }

    #[test]
    fn trennt_auch_an_einem_einzelnen_cr() {
        let endings: Vec<_> = lines("a\rb\r\nc\n\r").map(|l| (l.text, l.ending)).collect();
        assert_eq!(endings, [("a", "\r"), ("b", "\r\n"), ("c", "\n"), ("", "\r")]);
        assert_eq!(lines("a\r\r\nb").map(|l| l.ending).collect::<Vec<_>>(), ["\r\r\n", ""]);
        let cases: [(&[u8], u32); 3] = [(b"\xff", 1), (b"a\n\xff", 2), (b"a\rb\r\nc\xff", 3)];
        for (data, line) in cases {
            assert_eq!(decode(data), Err(ReadError::InvalidEncoding { line }));
        }
    }

    #[test]
    fn zeilen_ergeben_den_text() {
        let text = "a\r\nb\nc\r\r\r\n\nletzte";
        let joined: Vec<_> = lines(text).flat_map(|l| [l.text, l.ending]).collect();
        assert_eq!(joined.concat(), text);
        assert_eq!(lines(text).last().map(|l| (l.number, l.ending)), Some((6, "")));
    }

    #[test]
    fn liest_ein_element_hinter_einem_kommentar() {
        let cases: [(&str, &str, &str, &[&str]); 5] = [
            ("(* neu *) Startpn:11;3;", "(* neu *)", "Startpn", &["11", "3"]),
            ("(* Nachmeldung *) STARTPN:11;3;;", "(* Nachmeldung *)", "STARTPN", &["11", "3", ""]),
            ("\u{feff} (* a: b; *)STARTPN: 11;3", "(* a: b; *)", "STARTPN", &["11", "3"]),
            ("(* a *) (* b *) STARTPN:11;", "(* a *) (* b *)", "STARTPN", &["11"]),
            ("(* Ende *) DATEIENDE ", "(* Ende *)", "DATEIENDE", &[]),
        ];
        for (line, comment, name, expected) in cases {
            let e = element(line);
            assert_eq!((e.name, e.leading_comment), (name, Some(comment)), "{line}");
            assert_eq!(fields(line), expected, "{line}");
        }
        let e = element("(* a *) STARTPN:11;3;; (* b *)");
        assert_eq!((e.leading_comment, e.comment), (Some("(* a *)"), Some("(* b *)")));
        assert_eq!(element("STARTPN:1;").leading_comment, None);
    }

    #[test]
    fn ein_vertippter_name_hinter_einem_kommentar_ist_ein_element() {
        for (line, name) in [
            ("(* a *) PERSOM:1;", "PERSOM"),
            ("(* a *) STARTPM:1;1;;", "STARTPM"),
            ("(* a *) WETKAMPF:1;", "WETKAMPF"),
        ] {
            assert_eq!(element(line).name, name);
        }
        let unclear = lex("(* a (* b *) PERSOM:1; (* c *)");
        assert_eq!(unclear, Lexed::Comment { malformed: true, lost: Some("PERSOM") });
        assert_eq!((distance(b"PERSON", b"PERSOM"), distance(b"", b"AB")), (1, 2));
    }

    /// Ein gestrichener Start darf nicht wieder zur Meldung werden.
    #[test]
    fn raet_nicht_bei_unklaren_kommentaren() {
        for line in [
            "(* offen",
            "(* STARTPN:11;3;;",
            "(* a *) bitte beachten",
            "(* a *) Hinweis: bitte; beachten",
            "(* a *) Verein: siehe Anlage",
            "(* a (* b *) c *)",
            "(* a *) ACHTUNG: bitte melden; danke;",
            "(* a *) STARTPN",
            "(* (* Nachmeldung *) STARTPN:1;1;; *)",
            "(* (* a *) STARTPN:1;1;; (* b *) *)",
            "(* (* Ende *) DATEIENDE *)",
            "(* (* Ende *) DATEIENDE",
            "(*)",
        ] {
            assert_eq!(lex(line), Lexed::Comment { malformed: true, lost: None }, "{line}");
        }
    }

    /// Gelesen wird die Zeile nicht, aber sie verschwindet auch nicht still.
    #[test]
    fn nennt_das_element_einer_unklaren_zeile() {
        for line in [
            "(* (* Nachmeldung *) STARTPN:1;1;;",
            "(* gestrichen *) STARTPN:1;1;; *)",
            "(* gestrichen *) startpn:1;1;; *)",
            "(* a *) STARTPN:1;1;; (* b *) *)",
            "(* a (* b *) (* c *) STARTPN:1;1;;",
            "(* a *) STARTPN:1",
        ] {
            let lost = Some("STARTPN");
            assert_eq!(lex(line), Lexed::Comment { malformed: true, lost }, "{line}");
        }
    }

    #[test]
    fn leerraum_wie_in_javascript() {
        assert_eq!(fields("A:\u{a0}1\u{feff};\u{85}2;"), ["1", "\u{85}2"]);
        assert_eq!(lex("\u{feff} "), Lexed::Blank);
    }

    #[test]
    fn kennt_jedes_element_des_schemas() {
        use crate::schema::{Listenart, list_def};
        for listenart in [
            Listenart::Wettkampfdefinitionsliste,
            Listenart::Vereinsmeldeliste,
            Listenart::Wettkampfergebnisliste,
            Listenart::Vereinsergebnisliste,
        ] {
            for occurrence in list_def(listenart).into_iter().flat_map(|list| list.elements) {
                assert!(ELEMENT_NAMES.contains(&occurrence.def.name), "{}", occurrence.def.name);
            }
        }
    }
}
