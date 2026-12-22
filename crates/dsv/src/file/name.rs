use alloc::{format, string::String, vec::Vec};

use unicode_normalization::UnicodeNormalization;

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
    // Erst zusammensetzen: Ein zerlegtes „ü“ ist sonst ein u mit Zeichen.
    for character in name.nfc() {
        match replacement(character) {
            Some(text) => out.push_str(text),
            None => {
                out.extend(core::iter::once(character).nfd().filter(char::is_ascii_alphanumeric))
            }
        }
    }
    // Nur noch ASCII, jedes Zeichen ist ein Byte.
    out.truncate(max);
    out
}

/// Umlaute und Buchstaben, die sich nicht in Grundbuchstabe und Akzent zerlegen lassen.
const fn replacement(character: char) -> Option<&'static str> {
    Some(match character {
        'ä' | 'æ' => "ae",
        'ö' | 'œ' => "oe",
        'ü' => "ue",
        'Ä' | 'Æ' => "Ae",
        'Ö' | 'Œ' => "Oe",
        'Ü' => "Ue",
        'ß' => "ss",
        'ẞ' => "SS",
        'ø' => "o",
        'Ø' => "O",
        'ł' => "l",
        'Ł' => "L",
        'đ' => "d",
        'Đ' => "D",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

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
