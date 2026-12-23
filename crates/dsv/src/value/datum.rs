use alloc::string::String;
use core::fmt::{self, Write};
use core::str::FromStr;

use super::{ParseValueError, two_digits};
use crate::schema::{FieldType, Version};

/// Kalendertag ohne Zeitzone.
///
/// ```
/// use dsv::Datum;
///
/// let datum: Datum = "2027-01-10".parse()?;
/// assert_eq!(datum.monat(), 1);
/// assert_eq!(Datum::new(2027, 2, 30), None);
/// # Ok::<(), dsv::ParseValueError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(feature = "tooling", ts(type = "`${number}-${number}-${number}`"))]
pub struct Datum {
    // Reihenfolge der Felder trägt die Sortierung.
    jahr: u16,
    monat: u8,
    tag: u8,
}

impl Datum {
    /// Ein Tag des Kalenders bis zum Jahr 9999, sonst `None`.
    #[must_use]
    pub const fn new(jahr: u16, monat: u8, tag: u8) -> Option<Self> {
        let leap =
            jahr.is_multiple_of(4) && (!jahr.is_multiple_of(100) || jahr.is_multiple_of(400));
        let days = match monat {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        if jahr > 9999 || tag == 0 || tag > days {
            return None;
        }
        Some(Self { jahr, monat, tag })
    }

    /// Das Jahr.
    #[must_use]
    pub const fn jahr(self) -> u16 {
        self.jahr
    }

    /// Der Monat, 1 bis 12.
    #[must_use]
    pub const fn monat(self) -> u8 {
        self.monat
    }

    /// Der Tag im Monat, ab 1.
    #[must_use]
    pub const fn tag(self) -> u8 {
        self.tag
    }

    fn from_digits(year: [u8; 4], month: [u8; 2], day: [u8; 2]) -> Option<Self> {
        let [y1, y2, y3, y4] = year;
        let [m1, m2] = month;
        let [d1, d2] = day;
        let year = u16::from(two_digits(y1, y2)?) * 100 + u16::from(two_digits(y3, y4)?);
        Self::new(year, two_digits(m1, m2)?, two_digits(d1, d2)?)
    }
}

/// `2027-01-10`: sortiert als Text richtig.
impl fmt::Display for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.jahr, self.monat, self.tag)
    }
}

/// Liest dieselbe Form, nicht die der Datei: `2027-01-10`.
impl FromStr for Datum {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let parse = || {
            let &[y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] = text.as_bytes() else {
                return None;
            };
            Self::from_digits([y1, y2, y3, y4], [m1, m2], [d1, d2])
        };
        parse().ok_or(ParseValueError { expected: "a date such as 2027-01-10" })
    }
}

impl FieldType for Datum {
    const KIND: &'static str = "Datum TT.MM.JJJJ";
    type Value<'a> = Self;

    fn decode(raw: &str, _: Version) -> Option<Self> {
        let &[d1, d2, b'.', m1, m2, b'.', y1, y2, y3, y4] = raw.as_bytes() else {
            return None;
        };
        Self::from_digits([y1, y2, y3, y4], [m1, m2], [d1, d2])
    }

    fn encode(value: &Self, out: &mut String) {
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{:02}.{:02}.{:04}", value.tag, value.monat, value.jahr);
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Datum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Datum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::text_serde::deserialize(deserializer, "Datum JJJJ-MM-TT", |text| text.parse().ok())
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Beide Schreibweisen ergeben wieder denselben Tag, und Tage sortieren wie ihr Text.
        #[test]
        fn hin_und_zurueck(a in tag(), b in tag()) {
            let mut out = String::new();
            Datum::encode(&a, &mut out);
            prop_assert_eq!(<Datum as FieldType>::decode(&out, Version::Dsv7), Some(a));
            let (text_a, text_b) = (std::format!("{a}"), std::format!("{b}"));
            prop_assert_eq!(text_a.parse(), Ok(a));
            prop_assert_eq!(a.cmp(&b), text_a.cmp(&text_b));
        }
    }

    fn tag() -> impl Strategy<Value = Datum> {
        (0..=9999_u16, 1..=12_u8, 1..=31_u8)
            .prop_filter_map("kein Tag des Kalenders", |(j, m, t)| Datum::new(j, m, t))
    }

    #[test]
    fn kennt_den_kalender() {
        assert!(Datum::new(2024, 2, 29).is_some());
        assert!(Datum::new(2025, 2, 29).is_none());
        assert!(Datum::new(1900, 2, 29).is_none());
        assert!(Datum::new(2026, 13, 1).is_none());
    }

    #[test]
    fn liest_die_schreibweise_der_norm() {
        let datum = <Datum as FieldType>::decode("10.01.2027", Version::Dsv8);
        assert_eq!(datum, Datum::new(2027, 1, 10));
        assert_eq!(<Datum as FieldType>::decode("1.1.2027", Version::Dsv8), None);
    }
}
