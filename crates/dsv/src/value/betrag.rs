use alloc::string::String;
use core::fmt::{self, Write};
use core::str::FromStr;

use super::ParseValueError;
use crate::schema::{FieldType, Version};

/// Geldbetrag in Euro, auf den Cent genau.
///
/// ```
/// use dsv::Betrag;
///
/// let betrag: Betrag = "7,50".parse()?;
/// assert_eq!(betrag.cents(), 750);
/// assert_eq!(betrag.to_string(), "7,50");
/// # Ok::<(), dsv::ParseValueError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(feature = "tooling", ts(type = "number & { readonly __einheit: 'cent' }"))]
pub struct Betrag(u32);

impl Betrag {
    /// Ein Betrag aus Cent.
    #[must_use]
    pub const fn from_cents(value: u32) -> Self {
        Self(value)
    }

    /// Der Betrag in Cent.
    #[must_use]
    pub const fn cents(self) -> u32 {
        self.0
    }
}

impl fmt::Display for Betrag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02}", self.0 / 100, self.0 % 100)
    }
}

/// Liest die Schreibweise der Norm: Euro, Komma, zwei Stellen Cent.
impl FromStr for Betrag {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let parse = || {
            let (euros, cents) = text.split_once(',')?;
            let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            if !digits(euros) || !digits(cents) || cents.len() != 2 {
                return None;
            }
            let euros: u32 = euros.parse().ok()?;
            euros.checked_mul(100)?.checked_add(cents.parse().ok()?).map(Self)
        };
        parse().ok_or(ParseValueError { expected: "an amount such as 7,50" })
    }
}

impl FieldType for Betrag {
    const KIND: &'static str = "Betrag 0,00";
    type Value<'a> = Self;

    fn decode(raw: &str, _: Version) -> Option<Self> {
        raw.parse().ok()
    }

    fn encode(value: &Self, out: &mut String) {
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{value}");
    }
}

#[cfg(test)]
mod tests {
    use std::string::ToString;

    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn hin_und_zurueck(cents in any::<u32>()) {
            prop_assert_eq!(Betrag(cents).to_string().parse(), Ok(Betrag(cents)));
        }
    }

    #[test]
    fn liest_nur_die_schreibweise_der_norm() {
        assert_eq!("10,00".parse(), Ok(Betrag(1000)));
        for text in ["", "10", "10,0", "10.00", "-1,00", "+1,00", ",50", "42949672,96"] {
            assert!(text.parse::<Betrag>().is_err(), "{text}");
        }
    }
}
