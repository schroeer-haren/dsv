use alloc::{format, string::String};

use unicode_normalization::UnicodeNormalization;

use crate::schema::{Listenart, Version};
use crate::value::Datum;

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
    /// Unterscheidet mehrere Dateien vom selben Tag und Ort.
    pub(crate) sequence_number: Option<u32>,
}

/// Welche Angabe für den Namen fehlt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameError {
    Datum,
    Ort,
    Verein,
}

impl FileName<'_> {
    pub(crate) fn build(&self) -> Result<String, NameError> {
        let datum = self.datum.ok_or(NameError::Datum)?;
        let ort = shorten(self.ort, MAX_ORT);
        if ort.is_empty() {
            return Err(NameError::Ort);
        }
        let number = self.sequence_number.map(|n| format!("{n}")).unwrap_or_default();
        let verein = match self.listenart {
            Listenart::Vereinsmeldeliste | Listenart::Vereinsergebnisliste => {
                let verein = shorten(self.verein.unwrap_or_default(), MAX_VEREIN);
                if verein.is_empty() {
                    return Err(NameError::Verein);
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
        Ok(format!("{datum}-{ort}{number}{verein}-{suffix}.{}", self.version))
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
            sequence_number: Some(2),
        };
        assert_eq!(name.build().as_deref(), Ok("2027-01-10-Haren2-SVHaren-Pr.DSV8"));
        assert_eq!(FileName { ort: "–", ..name }.build(), Err(NameError::Ort));
    }
}
