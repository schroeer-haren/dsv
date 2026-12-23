use alloc::{format, string::String, vec::Vec};

use crate::schema::{Listenart, Version};
use crate::value::{Datum, Kennzahl};

const MAX_ORT: usize = 8;
/// Der Text der Norm nennt 16 Zeichen, ihr Beispiel kürzt auf 8. Es gilt der Text.
const MAX_VEREIN: usize = 16;

/// Woraus der Dateiname entsteht.
pub(crate) struct FileName<'a> {
    pub(crate) listenart: Listenart,
    pub(crate) version: Version,
    /// Tag des letzten Abschnitts.
    pub(crate) datum: Option<Datum>,
    pub(crate) ort: &'a str,
    /// Nur bei den beiden Vereinslisten.
    pub(crate) verein: Option<&'a str>,
    /// Steht im Namen, wenn vom Vereinsnamen nichts übrig bleibt.
    pub(crate) kennzahl: Option<Kennzahl>,
    /// Unterscheidet mehrere Dateien vom selben Tag und Ort.
    pub(crate) sequence_number: Option<u32>,
}

/// Eine Angabe, von der im Dateinamen kein Zeichen übrig bliebe, und was dafür dasteht.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Replaced {
    Ort,
    Verein(String),
}

impl FileName<'_> {
    /// Der Dateiname und was darin ersetzt ist; `None` ohne Datum.
    pub(crate) fn build(&self) -> Option<(String, Vec<Replaced>)> {
        let datum = self.datum?;
        let mut replaced = Vec::new();
        let mut ort = shorten(self.ort, MAX_ORT);
        if ort.is_empty() {
            replaced.push(Replaced::Ort);
            ort.push_str("Ort");
        }
        let number = self.sequence_number.map(|n| format!("{n}")).unwrap_or_default();
        let verein = match self.listenart {
            Listenart::Vereinsmeldeliste | Listenart::Vereinsergebnisliste => {
                let mut verein = shorten(self.verein.unwrap_or_default(), MAX_VEREIN);
                if verein.is_empty() {
                    let kennzahl = self.kennzahl.filter(|kennzahl| kennzahl.is_some());
                    verein = kennzahl.map_or_else(|| "Verein".into(), |k| format!("{k}"));
                    replaced.push(Replaced::Verein(verein.clone()));
                }
                format!("-{verein}")
            }
            Listenart::Wettkampfdefinitionsliste | Listenart::Wettkampfergebnisliste => {
                String::new()
            }
        };
        let suffix = match self.listenart {
            Listenart::Wettkampfdefinitionsliste => "Wk",
            Listenart::Vereinsmeldeliste => "Me",
            Listenart::Wettkampfergebnisliste | Listenart::Vereinsergebnisliste => "Pr",
        };
        let name = format!("{datum}-{ort}{number}{verein}-{suffix}.{}", self.version);
        Some((name, replaced))
    }
}

/// Bringt einen Namen auf Buchstaben und Ziffern und kürzt ihn dann. Umlaute ersetzt die
/// Norm, Akzente entfallen, der Buchstabe bleibt.
fn shorten(name: &str, max: usize) -> String {
    let mut out = String::new();
    let mut characters = name.chars().peekable();
    while let Some(first) = characters.next() {
        // Erst zusammensetzen: Ein zerlegtes „ü“ ist sonst ein u mit Zeichen.
        let character = match characters.peek().and_then(|&mark| umlaut(first, mark)) {
            Some(composed) => {
                characters.next();
                composed
            }
            None => first,
        };
        // Ein weiteres Zeichen macht daraus einen anderen Buchstaben, etwa „ǘ“; der verliert wie
        // jeder andere seinen Akzent.
        let other = characters.peek().is_some_and(|&mark| changes_umlaut(character, mark));
        match replacement(character) {
            Some(text) if !other => out.push_str(text),
            _ => out.extend(base(character)),
        }
    }
    // Nur noch ASCII, jedes Zeichen ist ein Byte.
    out.truncate(max);
    out
}

/// Vokal und Trema als ein Zeichen. U+0344 ist ein Trema mit Akut.
const fn umlaut(vowel: char, mark: char) -> Option<char> {
    Some(match (vowel, mark) {
        ('a', '\u{308}' | '\u{344}') => 'ä',
        ('o', '\u{308}' | '\u{344}') => 'ö',
        ('u', '\u{308}') => 'ü',
        ('A', '\u{308}' | '\u{344}') => 'Ä',
        ('O', '\u{308}' | '\u{344}') => 'Ö',
        ('U', '\u{308}') => 'Ü',
        _ => return None,
    })
}

/// Ob Unicode aus dem Umlaut und dem Zeichen dahinter einen anderen Buchstaben bildet.
const fn changes_umlaut(umlaut: char, mark: char) -> bool {
    match umlaut {
        'ä' | 'Ä' => matches!(mark, '\u{304}' | '\u{323}' | '\u{325}' | '\u{328}'),
        'ö' | 'Ö' => matches!(mark, '\u{304}' | '\u{31b}' | '\u{323}' | '\u{328}'),
        'ü' | 'Ü' => matches!(
            mark,
            '\u{300}'
                | '\u{301}'
                | '\u{304}'
                | '\u{30c}'
                | '\u{31b}'
                | '\u{323}'
                | '\u{324}'
                | '\u{328}'
                | '\u{32d}'
                | '\u{330}'
                | '\u{340}'
                | '\u{341}'
        ),
        _ => false,
    }
}

/// Lateinische Buchstaben ab dem ersten Zeichen, je mit ihrem Grundbuchstaben; ein Punkt heißt,
/// dass sich das Zeichen nicht zerlegen lässt. Der Crate `unicode-normalization` kann das auch,
/// seine Tabellen machten aber ein Viertel des WebAssembly aus. Ein Test vergleicht beide.
const LETTERS: [(char, &str); 3] = [
    (
        'À',
        "AAAAAA.CEEEEIIII.NOOOOO..UUUUY..aaaaaa.ceeeeiiii.nooooo..uuuuy.yAaAaAaCcCcCcCcDd\
     ..EeEeEeEeEeGgGgGgGgHh..IiIiIiIiI...JjKk.LlLlLl....NnNnNn...OoOoOo..RrRrRrSsSsSs\
     SsTtTt..UuUuUuUuUuUuWwYyYZzZzZz.................................Oo.............U\
     u............................AaIiOoUuUuUuUuUu.AaAa....GgKkOoOo..j...Gg..NnAa....\
     AaAaEeEeIiIiOoOoRrRrUuUuSsTt..Hh......AaEeOoOoOoOoYy",
    ),
    (
        'Ḁ',
        "AaBbBbBbCcDdDdDdDdDdEeEeEeEeEeFfGgHhHhHhHhHhIiIiKkKkKkLlLlLlLlMmMmMmNnNnNnNnOoOo\
     OoOoPpPpRrRrRrRrSsSsSsSsSsTtTtTtTtUuUuUuUuUuVvVvWwWwWwWwWwXxXxYyZzZzZzhtwy......\
     AaAaAaAaAaAaAaAaAaAaAaAaEeEeEeEeEeEeEeEeIiIiOoOoOoOoOoOoOoOoOoOoOoOoUuUuUuUuUuUu\
     UuYyYyYyYy",
    ),
    // Kelvin und Ångström sehen aus wie Buchstaben und kommen beim Kopieren vor.
    ('\u{212a}', "KA"),
];

/// Der Buchstabe ohne Akzent oder die Ziffer; `None` bei allem anderen.
fn base(character: char) -> Option<char> {
    if character.is_ascii() {
        return Some(character).filter(char::is_ascii_alphanumeric);
    }
    LETTERS.iter().find_map(|&(first, bases)| {
        let index = u32::from(character).checked_sub(u32::from(first))?;
        let base = bases.as_bytes().get(usize::try_from(index).ok()?)?;
        Some(char::from(*base)).filter(char::is_ascii_alphabetic)
    })
}

/// Umlaute und Buchstaben, die sich nicht in Grundbuchstabe und Akzent zerlegen lassen.
const fn replacement(character: char) -> Option<&'static str> {
    Some(match character {
        'ä' | 'æ' | 'ǣ' | 'ǽ' => "ae",
        'ö' | 'œ' => "oe",
        'ü' => "ue",
        'Ä' | 'Æ' | 'Ǣ' | 'Ǽ' => "Ae",
        'Ö' | 'Œ' => "Oe",
        'Ü' => "Ue",
        'ß' => "ss",
        'ẞ' => "SS",
        'ø' | 'ǿ' => "o",
        'Ø' | 'Ǿ' => "O",
        'ł' => "l",
        'Ł' => "L",
        'đ' | 'ð' => "d",
        'Đ' | 'Ð' => "D",
        'ı' => "i",
        'þ' => "th",
        'Þ' => "Th",
        'ħ' => "h",
        'Ħ' => "H",
        'ŧ' => "t",
        'Ŧ' => "T",
        'ŋ' => "n",
        'Ŋ' => "N",
        'ĳ' => "ij",
        'Ĳ' => "IJ",
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::vec;

    use unicode_normalization::UnicodeNormalization;

    use super::*;

    /// Dasselbe mit den vollständigen Tabellen von Unicode.
    fn reference(name: &str) -> String {
        let mut out = String::new();
        for character in name.nfc() {
            match replacement(character) {
                Some(text) => out.push_str(text),
                None => out
                    .extend(core::iter::once(character).nfd().filter(char::is_ascii_alphanumeric)),
            }
        }
        out
    }

    /// Jedes Zeichen einzeln, jeder Buchstabe mit jedem kombinierenden Zeichen dahinter, und
    /// jeder zerlegte Umlaut mit noch einem.
    #[test]
    fn gleicht_den_tabellen_von_unicode() {
        let same = |text: String| assert_eq!(shorten(&text, 99), reference(&text), "{text:?}");
        for character in '\0'..=char::MAX {
            same(String::from(character));
        }
        for letter in ('A'..='z').chain('À'..='ɏ').chain('Ḁ'..='ỿ') {
            for mark in '\u{300}'..='\u{36f}' {
                // Der Crate bildet „ǽ“ und verliert dann den ganzen Buchstaben, siehe unten.
                if !matches!(letter, 'æ' | 'Æ' | 'ø' | 'Ø') {
                    same(String::from_iter([letter, mark]));
                }
            }
        }
        for vowel in ['a', 'o', 'u', 'A', 'O', 'U'] {
            for mark in '\u{300}'..='\u{36f}' {
                same(String::from_iter([vowel, '\u{308}', mark]));
            }
        }
    }

    #[test]
    fn behaelt_jeden_buchstaben() {
        assert_eq!(shorten("Straße ẞ Łódź Đorđe", 99), "StrasseSSLodzDorde");
        assert_eq!(shorten("Ærø Œuvre Søren", 99), "AeroOeuvreSoren");
        assert_eq!(shorten("Ǽǣ Ǿø\u{301}æ\u{301}", 99), "AeaeOoae");
        assert_eq!(shorten("Diyarbakır Þórður Ħamrun", 99), "DiyarbakirThordurHamrun");
        assert_eq!(shorten("Ŧŋ ĳsselmeer ﬁt ﬂott", 99), "Tnijsselmeerfitflott");
        assert_eq!(shorten("Nu\u{308}\u{301} ǘ ü", 99), "Nuuue");
    }

    #[test]
    fn kuerzt_wie_1_1_0() {
        assert_eq!(shorten("Köln-Mülheim", 8), "KoelnMue");
        assert_eq!(shorten("Ko\u{308}ln", 8), "Koeln");
        assert_eq!(shorten("Café & Co.", 16), "CafeCo");
        assert_eq!(shorten("Łódź", 8), "Lodz");
        assert_eq!(shorten("東京", 8), "");
    }

    #[test]
    fn baut_den_namen() {
        let name = FileName {
            listenart: Listenart::Vereinsergebnisliste,
            version: Version::Dsv8,
            datum: Datum::new(2027, 1, 10),
            ort: "Haren",
            verein: Some("SV Haren"),
            kennzahl: Kennzahl::new(100),
            sequence_number: Some(2),
        };
        let built = |name: &FileName<'_>| name.build().unwrap();
        assert_eq!(built(&name), ("2027-01-10-Haren2-SVHaren-Pr.DSV8".into(), vec![]));
        let name =
            FileName { ort: "東京", verein: Some("水泳"), sequence_number: None, ..name };
        let replaced = vec![Replaced::Ort, Replaced::Verein("0100".into())];
        assert_eq!(built(&name), ("2027-01-10-Ort-0100-Pr.DSV8".into(), replaced));
        let name = FileName { ort: "Haren", kennzahl: Kennzahl::new(0), ..name };
        let replaced = vec![Replaced::Verein("Verein".into())];
        assert_eq!(built(&name), ("2027-01-10-Haren-Verein-Pr.DSV8".into(), replaced));
        assert_eq!(FileName { datum: None, ..name }.build(), None);
    }
}
