use alloc::string::String;
use core::fmt::{self, Write};
use core::str::FromStr;

use super::{ParseValueError, two_digits};
use crate::schema::{FieldType, Version};

/// Uhrzeit auf die Minute genau.
///
/// ```
/// use dsv::Uhrzeit;
///
/// let beginn: Uhrzeit = "09:00".parse()?;
/// assert_eq!((beginn.stunde(), beginn.minute()), (9, 0));
/// assert_eq!(Uhrzeit::new(24, 0), None);
/// # Ok::<(), dsv::ParseValueError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(feature = "tooling", ts(type = "`${number}:${number}`"))]
pub struct Uhrzeit {
    stunde: u8,
    minute: u8,
}

impl Uhrzeit {
    /// Eine Uhrzeit von 0:00 bis 23:59, sonst `None`.
    #[must_use]
    pub const fn new(stunde: u8, minute: u8) -> Option<Self> {
        if stunde < 24 && minute < 60 { Some(Self { stunde, minute }) } else { None }
    }

    /// Die Stunde, 0 bis 23.
    #[must_use]
    pub const fn stunde(self) -> u8 {
        self.stunde
    }

    /// Die Minute, 0 bis 59.
    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }
}

impl fmt::Display for Uhrzeit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.stunde, self.minute)
    }
}

/// Liest die Schreibweise der Norm: Stunde und Minute mit je zwei Ziffern.
impl FromStr for Uhrzeit {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let parse = || {
            let &[h1, h2, b':', m1, m2] = text.as_bytes() else {
                return None;
            };
            Self::new(two_digits(h1, h2)?, two_digits(m1, m2)?)
        };
        parse().ok_or(ParseValueError { expected: "a time of day such as 09:00" })
    }
}

impl FieldType for Uhrzeit {
    const KIND: &'static str = "Uhrzeit HH:MM";
    type Value<'a> = Self;

    fn decode(raw: &str, _: Version) -> Option<Self> {
        raw.parse().ok()
    }

    fn encode(value: &Self, out: &mut String) {
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{value}");
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Uhrzeit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Uhrzeit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::text_serde::deserialize(deserializer, "Uhrzeit HH:MM", |text| text.parse().ok())
    }
}
