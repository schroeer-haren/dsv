//! Zerlegt Text in Zeilen und Zeilen in Felder. Kopiert nichts.

use crate::diagnostic::ReadError;

pub(crate) const BOM: char = '\u{feff}';

/// Prüft die Kodierung.
pub(crate) fn decode(data: &[u8]) -> Result<&str, ReadError> {
    if data.is_empty() {
        return Err(ReadError::Empty);
    }
    core::str::from_utf8(data).map_err(|error| {
        let valid = data.iter().take(error.valid_up_to());
        let breaks = valid.filter(|b| **b == b'\n').count();
        ReadError::InvalidEncoding { line: line_number(breaks) }
    })
}

/// Zeilennummer ab 1. Mehr Zeilen, als `u32` zählt, passen in keine echte Datei.
fn line_number(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX).saturating_add(1)
}

/// Eine Zeile ohne Deutung.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RawLine<'a> {
    pub(crate) number: u32,
    pub(crate) text: &'a str,
    pub(crate) ending: &'a str,
}

/// Zerlegt an `\n`; ein `\r` davor gehört zum Zeilenende.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = RawLine<'_>> {
    text.split_inclusive('\n').enumerate().map(|(index, line)| {
        let content = line.strip_suffix('\n').map_or(line, |l| l.strip_suffix('\r').unwrap_or(l));
        let (text, ending) = line.split_at(content.len());
        RawLine { number: line_number(index), text, ending }
    })
}

/// Inhalt einer Zeile.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Lexed<'a> {
    Blank,
    Comment,
    Element(RawElement<'a>),
}

/// Eine Elementzeile: Name, Feldliste und Kommentar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawElement<'a> {
    pub(crate) name: &'a str,
    /// Text zwischen Doppelpunkt und letztem Semikolon; `None` ohne Doppelpunkt.
    list: Option<&'a str>,
    pub(crate) comment: Option<&'a str>,
    /// Ob die Feldliste mit einem Semikolon endet.
    pub(crate) terminated: bool,
}

impl<'a> RawElement<'a> {
    /// Felder ohne umgebende Leerzeichen.
    pub(crate) fn fields(self) -> Fields<'a> {
        Fields(self.list.map(|list| list.split(';')))
    }

    /// Felder mit ihren Leerzeichen; Teile des Textes der Zeile.
    pub(crate) fn raw_fields(self) -> impl Iterator<Item = &'a str> {
        self.list.into_iter().flat_map(|list| list.split(';'))
    }
}

/// Die Felder einer Zeile ohne umgebende Leerzeichen.
#[derive(Debug, Clone)]
pub(crate) struct Fields<'a>(Option<core::str::Split<'a, char>>);

impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.0.as_mut()?.next().map(str::trim)
    }
}

/// Deutet eine Zeile ohne Zeilenende.
pub(crate) fn lex(line: &str) -> Lexed<'_> {
    let line = line.strip_prefix(BOM).unwrap_or(line);
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Lexed::Blank;
    }
    if trimmed.starts_with("(*") {
        return Lexed::Comment;
    }
    let Some((name, rest)) = line.split_once(':') else {
        return Lexed::Element(RawElement {
            name: trimmed,
            list: None,
            comment: None,
            terminated: true,
        });
    };
    let (body, comment) = split_comment(rest);
    // Ein Semikolon schließt jedes Feld ab, auch das letzte. Fehlt es dort, zählt das
    // Feld trotzdem: Echte Dateien lassen es weg.
    let body = body.trim_end();
    let list = body.strip_suffix(';');
    Lexed::Element(RawElement {
        name: name.trim(),
        list: Some(list.unwrap_or(body)),
        comment,
        terminated: list.is_some() || body.is_empty(),
    })
}

/// Trennt einen Kommentar am Zeilenende ab.
///
/// Als Kommentar zählt nur ein `(* … *)` hinter dem letzten Semikolon; in einem Feld ist
/// `(*` gewöhnlicher Text. Gesucht wird von hinten, damit eine Zeile aus lauter `;(*`
/// keinen quadratischen Aufwand erzeugt.
fn split_comment(rest: &str) -> (&str, Option<&str>) {
    let Some(head) = rest.trim_end().strip_suffix("*)") else {
        return (rest, None);
    };
    let mut open = head.rfind("(*");
    while let Some(position) = open {
        let (before, comment) = rest.split_at(position);
        if before.trim_end().ends_with(';') {
            return (before, Some(comment.trim()));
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
        assert!(matches!(lex("  (* x *)"), Lexed::Comment));
        assert!(matches!(lex(" \t"), Lexed::Blank));
        assert_eq!(element("\u{feff}FORMAT:x;").name, "FORMAT");
    }

    #[test]
    fn zeilen_ergeben_den_text() {
        let text = "a\r\nb\nc\r\r\n\nletzte";
        let joined: Vec<_> = lines(text).flat_map(|l| [l.text, l.ending]).collect();
        assert_eq!(joined.concat(), text);
        assert_eq!(lines(text).last().map(|l| (l.number, l.ending)), Some((5, "")));
    }
}
