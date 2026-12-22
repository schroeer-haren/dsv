//! Werttypen: Betrag, Zeit, Datum, Uhrzeit, Strecke und Wertungsklasse.

mod betrag;
mod datum;
mod klasse;
mod uhrzeit;
mod zeit;

use core::fmt;

pub use betrag::Betrag;
pub use datum::Datum;
pub use klasse::{Altersklasse, Wertungsklasse};
pub use uhrzeit::Uhrzeit;
pub use zeit::Zeit;

/// Ein Text, der sich nicht als Wert lesen lässt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseValueError {
    expected: &'static str,
}

impl fmt::Display for ParseValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected {}", self.expected)
    }
}

impl core::error::Error for ParseValueError {}

/// Länge eines Wettkampfs, bei Staffeln mit der Zahl der Teilnehmenden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Strecke {
    /// Zahl der Teilnehmenden je Start; fehlt, wenn die Datei nichts angibt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub starter: Option<u16>,
    /// Strecke je Person in Metern; 0 steht für eine sonstige Strecke.
    pub meter: u16,
}

impl Strecke {
    /// Strecke eines Einzelwettkampfs.
    #[must_use]
    pub const fn einzel(meter: u16) -> Self {
        Self { starter: None, meter }
    }

    /// Strecke einer Staffel, etwa 4 × 50 m.
    #[must_use]
    pub const fn staffel(starter: u16, meter: u16) -> Self {
        Self { starter: Some(starter), meter }
    }
}

impl fmt::Display for Strecke {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.starter {
            Some(starter) if starter > 1 => write!(f, "{starter}×{} m", self.meter),
            _ => write!(f, "{} m", self.meter),
        }
    }
}

/// Zwei Ziffern als Zahl.
fn two_digits(tens: u8, ones: u8) -> Option<u8> {
    (tens.is_ascii_digit() && ones.is_ascii_digit()).then(|| (tens - b'0') * 10 + (ones - b'0'))
}
