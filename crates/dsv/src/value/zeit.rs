use alloc::string::String;
use core::fmt::{self, Write};
use core::str::FromStr;

use super::{ParseValueError, two_digits};
use crate::document::trim;
use crate::schema::{FieldType, Version};

/// Schwimmzeit, auf die Hundertstelsekunde genau.
///
/// ```
/// use dsv::Zeit;
///
/// let zeit: Zeit = "1:02,45".parse()?;
/// assert_eq!(zeit.hundredths(), 6245);
/// assert_eq!(zeit.to_string(), "1:02,45");
/// # Ok::<(), dsv::ParseValueError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u32", into = "u32"))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(feature = "tooling", ts(type = "number & { readonly __einheit: 'hundertstel' }"))]
pub struct Zeit(u32);

impl Zeit {
    /// `99:59:59,99`: Das Format hat zwei Stellen für die Stunden.
    const MAX: u32 = 35_999_999;

    /// Eine Zeit aus Hundertstelsekunden; `None` ab 100 Stunden.
    #[must_use]
    pub const fn from_hundredths(value: u32) -> Option<Self> {
        if value <= Self::MAX { Some(Self(value)) } else { None }
    }

    /// Die Zeit in Hundertstelsekunden.
    #[must_use]
    pub const fn hundredths(self) -> u32 {
        self.0
    }

    /// Stunden, Minuten, Sekunden, Hundertstel.
    const fn parts(self) -> (u32, u32, u32, u32) {
        let seconds = self.0 / 100;
        (seconds / 3600, seconds / 60 % 60, seconds % 60, self.0 % 100)
    }

    fn from_parts(hours: u32, minutes: u32, seconds: u32, hundredths: u32) -> Option<Self> {
        if hours > 99 || minutes > 59 || seconds > 59 || hundredths > 99 {
            return None;
        }
        Self::from_hundredths(((hours * 60 + minutes) * 60 + seconds) * 100 + hundredths)
    }
}

/// Kurz, wie auf einer Ergebnisliste: `32,10`, `1:02,45` oder `1:02:03,45`.
impl fmt::Display for Zeit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.parts() {
            (0, 0, s, h) => write!(f, "{s},{h:02}"),
            (0, m, s, h) => write!(f, "{m}:{s:02},{h:02}"),
            (hours, m, s, h) => write!(f, "{hours}:{m:02}:{s:02},{h:02}"),
        }
    }
}

/// Liest die Schreibweise der Norm und die kurze von Menschen, mit Komma oder Punkt.
impl FromStr for Zeit {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let number = |part: &str| -> Option<u32> {
            let valid = (1..=2).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
            valid.then(|| part.parse().ok()).flatten()
        };
        let parse = || {
            let (clock, hundredths) = trim(text).split_once([',', '.'])?;
            let hundredths = (hundredths.len() == 2).then(|| number(hundredths)).flatten()?;
            let mut parts = clock.rsplit(':');
            let seconds = number(parts.next()?)?;
            let minutes = parts.next().map_or(Some(0), number)?;
            let hours = parts.next().map_or(Some(0), number)?;
            if parts.next().is_some() {
                return None;
            }
            Self::from_parts(hours, minutes, seconds, hundredths)
        };
        parse().ok_or(ParseValueError { expected: "a time such as 1:02,45" })
    }
}

impl TryFrom<u32> for Zeit {
    type Error = ParseValueError;

    fn try_from(value: u32) -> Result<Self, ParseValueError> {
        Self::from_hundredths(value)
            .ok_or(ParseValueError { expected: "hundredths of a second below 36000000" })
    }
}

impl From<Zeit> for u32 {
    fn from(zeit: Zeit) -> Self {
        zeit.0
    }
}

impl FieldType for Zeit {
    const KIND: &'static str = "Zeit HH:MM:SS,hh";
    type Value<'a> = Self;

    fn decode(raw: &str, _: Version) -> Option<Self> {
        let &[h1, h2, b':', m1, m2, b':', s1, s2, b',', c1, c2] = raw.as_bytes() else {
            return None;
        };
        Self::from_parts(
            two_digits(h1, h2)?.into(),
            two_digits(m1, m2)?.into(),
            two_digits(s1, s2)?.into(),
            two_digits(c1, c2)?.into(),
        )
    }

    fn encode(value: &Self, out: &mut String) {
        let (hours, minutes, seconds, hundredths) = value.parts();
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{hours:02}:{minutes:02}:{seconds:02},{hundredths:02}");
    }
}

#[cfg(test)]
mod tests {
    use std::string::ToString;

    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Was sich lesen lässt, steht nach dem Schreiben genauso da, kurz wie nach Norm.
        #[test]
        fn hin_und_zurueck(hundredths in 0..=Zeit::MAX) {
            let zeit = Zeit(hundredths);
            let mut out = String::new();
            Zeit::encode(&zeit, &mut out);
            prop_assert_eq!(<Zeit as FieldType>::decode(&out, Version::Dsv7), Some(zeit));
            prop_assert_eq!(out.parse(), Ok(zeit));
            prop_assert_eq!(zeit.to_string().parse(), Ok(zeit));
        }
    }

    #[test]
    fn liest_schreibweisen_von_menschen() {
        for (text, hundredths) in
            [("32,10", 3210), ("1:02,45", 6245), ("00:01:02,45", 6245), ("1:02.45", 6245)]
        {
            assert_eq!(text.parse::<Zeit>().map(Zeit::hundredths), Ok(hundredths), "{text}");
        }
        for text in ["", "32", "1:O2,45", "1:62,00", "1:2:3:4,00", "+1,00", "32,1"] {
            assert!(text.parse::<Zeit>().is_err(), "{text}");
        }
    }

    #[test]
    fn schreibt_kurz_und_nach_norm() {
        let zeit = Zeit(6245);
        assert_eq!(zeit.to_string(), "1:02,45");
        let mut out = String::new();
        Zeit::encode(&zeit, &mut out);
        assert_eq!(out, "00:01:02,45");
        assert_eq!(<Zeit as FieldType>::decode(&out, Version::Dsv8), Some(zeit));
        assert_eq!(<Zeit as FieldType>::decode("1:02,45", Version::Dsv8), None);
    }
}
