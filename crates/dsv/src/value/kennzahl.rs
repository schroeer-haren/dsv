use alloc::string::String;
use core::fmt::{self, Write};
use core::str::FromStr;

use super::ParseValueError;
use crate::schema::{FieldType, Version};

/// Vierstellige Vereinskennzahl, auch mit führenden Nullen: Landesverbände haben Kennzahlen wie
/// `0100`. Eine Kennung, keine Menge; deshalb steht sie auch in JSON als Text.
///
/// `0` heißt „keine“ und sagt dasselbe wie eine fehlende Angabe.
///
/// ```
/// use dsv::Kennzahl;
///
/// let verband: Kennzahl = "0100".parse()?;
/// assert_eq!(Some(verband), Kennzahl::new(100));
/// assert_eq!(verband.to_string(), "0100");
/// assert!("100".parse::<Kennzahl>().is_err());
/// # Ok::<(), dsv::ParseValueError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(feature = "tooling", ts(type = "string"))]
pub struct Kennzahl(u16);

impl Kennzahl {
    /// Die Kennzahl zu dieser Nummer; `None` über 9999.
    #[must_use]
    pub const fn new(nummer: u16) -> Option<Self> {
        if nummer <= 9999 { Some(Self(nummer)) } else { None }
    }

    /// Ob ein Verein gemeint ist und nicht „keine Kennzahl“.
    pub(crate) const fn is_some(self) -> bool {
        self.0 != 0
    }
}

impl fmt::Display for Kennzahl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 { f.write_str("0") } else { write!(f, "{:04}", self.0) }
    }
}

/// Liest vier Ziffern oder `0`. Eine kürzere Zahl hat vermutlich ihre führende Null verloren.
impl FromStr for Kennzahl {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let digits = text.bytes().all(|b| b.is_ascii_digit());
        (digits && (text.len() == 4 || text == "0"))
            .then(|| text.parse().ok().map(Self))
            .flatten()
            .ok_or(ParseValueError { expected: "four digits such as 0100, or 0" })
    }
}

impl FieldType for Kennzahl {
    const KIND: &'static str = "Zahl";
    type Value<'a> = Self;

    /// Echte Dateien dürfen kürzer schreiben; das meldet die Prüfung der Form.
    fn decode(raw: &str, version: Version) -> Option<Self> {
        <u16 as FieldType>::decode(raw, version).and_then(Self::new)
    }

    fn encode(value: &Self, out: &mut String) {
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{value}");
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Kennzahl {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Kennzahl {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::text_serde::deserialize(deserializer, "Kennzahl als Text wie '0100'", |text| {
            text.parse().ok()
        })
    }
}

#[cfg(test)]
mod tests {
    use std::string::ToString;

    use super::*;

    #[test]
    fn behaelt_fuehrende_nullen() {
        for text in ["0", "0100", "0001", "9999"] {
            assert_eq!(text.parse::<Kennzahl>().map(|k| k.to_string()).as_deref(), Ok(text));
        }
        assert_eq!("0000".parse::<Kennzahl>(), "0".parse());
        for text in ["", "1", "100", "10000", "+100", "0x10", "١٢٣٤"] {
            assert!(text.parse::<Kennzahl>().is_err(), "{text}");
        }
        assert_eq!(Kennzahl::new(10_000), None);
        assert_eq!(Kennzahl::decode("100", Version::Dsv8), Kennzahl::new(100));
    }
}
