//! Werttypen: Betrag, Zeit, Datum, Uhrzeit, Strecke und Wertungsklasse.

mod betrag;
mod datum;
mod kennzahl;
mod klasse;
mod uhrzeit;
mod zeit;

use core::fmt;

pub use betrag::Betrag;
pub use datum::Datum;
pub use kennzahl::Kennzahl;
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
///
/// ```
/// use dsv::Strecke;
///
/// assert_eq!(Strecke::einzel(100).to_string(), "100 m");
/// assert_eq!(Strecke::staffel(4, 50).to_string(), "4×50 m");
/// ```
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

/// Dieselbe Tabelle prüft die TypeScript-Seite (`npm/tests/werte.ts`) und die Fassung 1.2.0
/// aus npm (`npm/tests/vergleich.ts`).
#[cfg(all(test, feature = "serde"))]
// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer.
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use std::fmt::{Debug, Display};
    use std::str::FromStr;
    use std::string::{String, ToString};
    use std::vec::Vec;

    use serde::de::DeserializeOwned;
    use serde_json::Value;

    use super::*;
    use crate::schema::codes::Klassentyp;
    use crate::schema::{FieldType, Version};

    fn table(path: &str) -> Vec<Vec<Value>> {
        let all: Value = serde_json::from_str(include_str!("../../tests/werte.json")).unwrap();
        let rows = serde_json::from_value(all.pointer(path).unwrap().clone()).unwrap();
        assert!(!Vec::is_empty(&rows), "{path}");
        rows
    }

    fn value<T: DeserializeOwned>(json: &Value) -> T {
        serde_json::from_value(json.clone()).unwrap()
    }

    /// Die Schreibweise der Datei. Was sich lesen lässt, wird auch wieder so geschrieben.
    fn norm<T>(name: &str)
    where
        T: for<'a> FieldType<Value<'a> = T> + DeserializeOwned + Debug + PartialEq,
    {
        for row in table(&std::format!("/norm/{name}")) {
            let text = row[0].as_str().unwrap();
            let expected: Option<T> = value(&row[1]);
            assert_eq!(T::decode(text, Version::Dsv8), expected, "{name} {text:?}");
            if let Some(expected) = expected {
                let mut out = String::new();
                T::encode(&expected, &mut out);
                // Ein Betrag darf führende Nullen haben.
                assert_eq!(T::decode(&out, Version::Dsv8), Some(expected), "{name} {text:?}");
                assert!(text.ends_with(&out), "{name} {text:?} {out:?}");
            }
        }
    }

    fn input<T: FromStr + DeserializeOwned + Debug + PartialEq>(name: &str) {
        for row in table(&std::format!("/eingabe/{name}")) {
            let text = row[0].as_str().unwrap();
            assert_eq!(text.parse().ok(), value::<Option<T>>(&row[1]), "{name} {text:?}");
        }
    }

    fn display<T: Display + DeserializeOwned>(name: &str) {
        for row in table(&std::format!("/anzeige/{name}")) {
            assert_eq!(value::<T>(&row[0]).to_string(), row[1].as_str().unwrap(), "{name}");
        }
    }

    #[test]
    fn werte_aus_der_tabelle() {
        norm::<Zeit>("zeit");
        norm::<Datum>("datum");
        norm::<Uhrzeit>("uhrzeit");
        norm::<Betrag>("betrag");

        input::<Zeit>("zeit");
        input::<Datum>("datum");
        input::<Uhrzeit>("uhrzeit");
        input::<Betrag>("betrag");

        display::<Zeit>("zeit");
        display::<Betrag>("betrag");
        display::<Strecke>("strecke");
        display::<Wertungsklasse>("wertungsklasse");
    }

    #[test]
    fn klassen_aus_der_tabelle() {
        for row in table("/klassen") {
            let text = |index: usize| row[index].as_str().unwrap();
            let typ = Klassentyp::from_code(text(0), Version::Dsv8);
            let klasse = Wertungsklasse::from_cells(Some(typ), text(1), text(2));
            assert_eq!(klasse, value(&row[3]), "{row:?}");

            // Geschrieben und wieder gelesen bleibt die Bedeutung.
            let (typ, von, bis) = klasse.to_cells();
            let again = Wertungsklasse::from_cells(Some(typ), &von, &bis);
            assert_eq!(again, klasse.ordered(), "{row:?}");

            assert_eq!(Wertungsklasse::from_fields(text(0), text(1), text(2)), klasse, "{row:?}");
            assert_eq!(value::<[String; 3]>(&row[4]), klasse.to_fields(), "{row:?}");
        }
        for row in table("/umfasst") {
            let klasse: Wertungsklasse = value(&row[0]);
            assert_eq!(klasse.umfasst(value(&row[1])), value(&row[2]), "{row:?}");
        }
    }

    /// Im echten Bestand ist jeder Betrag und jede Klasse deutbar. 829 Wertungen nennen
    /// ihre Jahrgänge vertauscht; sie bleiben so und umfassen trotzdem beide.
    #[test]
    fn echte_betraege_und_klassen() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/fixtures/real");
        let (mut amounts, mut classes, mut swapped) = (0, 0, 0);
        let (mut open, mut open_with_9999) = (0, 0);
        for entry in std::fs::read_dir(folder).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            let document = crate::Document::parse(&bytes).unwrap();
            for element in document.elements() {
                let fields: Vec<&str> = element.fields().collect();
                match element.name() {
                    "MELDEGELD" => {
                        assert!(Betrag::decode(fields[1], Version::Dsv7).is_some(), "{fields:?}");
                        amounts += 1;
                    }
                    "WERTUNG" => {
                        let typ = Klassentyp::from_code(fields[3], Version::Dsv7);
                        let klasse = Wertungsklasse::from_cells(Some(typ), fields[4], fields[5]);
                        assert!(!matches!(klasse, Wertungsklasse::Unbekannt { .. }), "{fields:?}");
                        if let Wertungsklasse::Jahrgang { von: Some(von), bis: Some(bis) } = klasse
                            && von > bis
                        {
                            assert_eq!(klasse.umfasst(von), Some(true));
                            assert_eq!(klasse.umfasst(bis), Some(true));
                            swapped += 1;
                        }
                        if klasse == Wertungsklasse::Offen {
                            // Was die verbreiteten Programme schreiben, kommt genauso heraus.
                            let unchanged = klasse.to_fields()[..] == fields[3..6];
                            open += usize::from(unchanged);
                            open_with_9999 += usize::from(fields[5] == "9999");
                            assert!(unchanged || fields[5] == "9999", "{fields:?}");
                        }
                        classes += 1;
                    }
                    _ => {}
                }
            }
        }
        assert_eq!((amounts, classes, swapped), (1204, 35548, 829));
        assert_eq!((open, open_with_9999), (78, 10));
    }
}
