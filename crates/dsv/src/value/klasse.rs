use alloc::{
    borrow::ToOwned,
    string::{String, ToString},
};
use core::fmt;
use core::str::FromStr;

use super::ParseValueError;
use crate::schema::codes::Klassentyp;
use crate::schema::{FieldType, JgAk, Version};

/// Wer in einer Wertung gewertet wird.
///
/// ```
/// use dsv::Wertungsklasse;
///
/// let klasse = Wertungsklasse::jahrgang(2012, 2013);
/// assert_eq!(klasse.umfasst(2012), Some(true));
/// assert_eq!(klasse.to_string(), "Jahrgang 2012–2013");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "typ", rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub enum Wertungsklasse {
    /// Offene Klasse.
    Offen,
    /// Jahrgänge vom ältesten bis zum jüngsten. Mindestens eine Grenze ist angegeben, und
    /// für „ohne Grenze“ steht `None`, nie 0 oder 9999; sonst scheitert das Schreiben.
    Jahrgang {
        /// Ältester Jahrgang; fehlt bei „und älter“.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        von: Option<u16>,
        /// Jüngster Jahrgang; fehlt bei „und jünger“.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        bis: Option<u16>,
    },
    /// Altersklassen von der ältesten bis zur jüngsten, mit mindestens einer Grenze.
    Altersklasse {
        /// Älteste Altersklasse; fehlt bei „und älter“.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        von: Option<Altersklasse>,
        /// Jüngste Altersklasse; fehlt bei „und jünger“.
        #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
        bis: Option<Altersklasse>,
    },
    /// Nicht deutbar; Rohwerte aus der Datei. Lässt sich nicht schreiben.
    Unbekannt {
        /// Code der Klassenart, sonst `JG` oder `AK`.
        code: String,
        /// Untere Grenze.
        von: String,
        /// Obere Grenze.
        bis: String,
    },
}

impl Wertungsklasse {
    /// Jahrgänge von `von` bis `bis`, beide eingeschlossen.
    #[must_use]
    pub const fn jahrgang(von: u16, bis: u16) -> Self {
        Self::Jahrgang { von: Some(von), bis: Some(bis) }
    }

    /// Ob der Jahrgang in die Klasse fällt. Die offene Klasse nimmt alle.
    ///
    /// `None`, wenn sich das nicht entscheiden lässt: Welche Jahrgänge eine Altersklasse
    /// umfasst, sagt die Datei nicht. Vertauschte Grenzen kommen in echten Dateien vor und
    /// zählen wie richtig geordnete.
    #[must_use]
    pub fn umfasst(&self, jahrgang: u16) -> Option<bool> {
        match *self {
            Self::Offen => Some(true),
            Self::Jahrgang { von, bis } => Some(match (von, bis) {
                (Some(a), Some(b)) => (a.min(b)..=a.max(b)).contains(&jahrgang),
                (Some(von), None) => jahrgang >= von,
                (None, Some(bis)) => jahrgang <= bis,
                (None, None) => true,
            }),
            Self::Altersklasse { .. } | Self::Unbekannt { .. } => None,
        }
    }

    /// Deutet die drei Felder der Datei. Eine leere Obergrenze heißt „wie die untere“.
    ///
    /// Echte Dateien schreiben die offene Klasse als `0;9999`, `0;0` und `0;`, „und jünger“
    /// als `2012;0` und als `2012;9999`. Vertauschte Grenzen bleiben, wie sie sind.
    pub(crate) fn from_fields(typ: Option<Klassentyp>, von: &str, bis: &str) -> Self {
        let upper = if bis.is_empty() { von } else { bis };
        if is_zero(von)
            && is_unlimited(upper)
            && matches!(typ, Some(Klassentyp::Jahrgang | Klassentyp::Altersklasse))
        {
            return Self::Offen;
        }
        let class = match typ {
            Some(Klassentyp::Jahrgang) => {
                bounds(von, upper).map(|(von, bis)| Self::Jahrgang { von, bis })
            }
            Some(Klassentyp::Altersklasse) => {
                bounds(von, upper).map(|(von, bis)| Self::Altersklasse { von, bis })
            }
            _ => None,
        };
        class.unwrap_or_else(|| Self::Unbekannt {
            code: typ.as_ref().map_or("", Klassentyp::code).to_owned(),
            von: von.to_owned(),
            bis: bis.to_owned(),
        })
    }

    /// Ob die Klasse in der Datei sich selbst bedeutet, also wieder als dieselbe gelesen wird.
    ///
    /// Für `0` und `9999` hat die Datei eine eigene Bedeutung, und eine Klasse ohne Grenzen
    /// ist die offene. Wer solche Werte ins Modell schreibt, bekommt beim Schreiben einen
    /// Fehler, statt dass still eine andere Klasse entsteht. Was schon wegen eines einzelnen
    /// Felds auffällt, zählt hier nicht noch einmal.
    pub(crate) fn is_faithful(&self) -> bool {
        if let Self::Unbekannt { code, von, bis } = self {
            let readable = |bound: &str| JgAk::decode(bound, Version::Dsv8).is_some();
            return !matches!(code.as_str(), "JG" | "AK")
                || !readable(von)
                || !(bis.is_empty() || readable(bis));
        }
        let (typ, von, bis) = self.to_fields();
        Self::from_fields(Some(typ), &von, &bis) == *self
    }

    /// Die drei Felder der Datei. „Und jünger“ und „und älter“ stehen dort als `0`.
    pub(crate) fn to_fields(&self) -> (Klassentyp, String, String) {
        fn bound<T: ToString>(value: Option<&T>) -> String {
            value.map_or_else(|| "0".to_owned(), T::to_string)
        }
        match self {
            Self::Offen | Self::Jahrgang { von: None, bis: None } => {
                (Klassentyp::Jahrgang, "0".to_owned(), "9999".to_owned())
            }
            Self::Altersklasse { von: None, bis: None } => {
                (Klassentyp::Altersklasse, "0".to_owned(), "9999".to_owned())
            }
            Self::Jahrgang { von, bis } => {
                (Klassentyp::Jahrgang, bound(von.as_ref()), bound(bis.as_ref()))
            }
            Self::Altersklasse { von, bis } => {
                (Klassentyp::Altersklasse, bound(von.as_ref()), bound(bis.as_ref()))
            }
            Self::Unbekannt { code, von, bis } => {
                (Klassentyp::Unbekannt(code.clone()), von.clone(), bis.clone())
            }
        }
    }
}

/// Zum Anzeigen: `offen`, `Jahrgang 2012–2013`, `Jahrgang 2012 und jünger`, `AK 25`.
///
/// Vertauschte Jahrgänge erscheinen in der üblichen Reihenfolge. Der Wortlaut ist nicht
/// zugesichert und lässt sich nicht wieder lesen.
impl fmt::Display for Wertungsklasse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn range<T: fmt::Display + PartialEq>(
            f: &mut fmt::Formatter<'_>,
            kind: &str,
            von: Option<T>,
            bis: Option<T>,
        ) -> fmt::Result {
            match (von, bis) {
                (Some(von), Some(bis)) if von == bis => write!(f, "{kind} {von}"),
                (Some(von), Some(bis)) => write!(f, "{kind} {von}–{bis}"),
                (Some(von), None) => write!(f, "{kind} {von} und jünger"),
                (None, Some(bis)) => write!(f, "{kind} {bis} und älter"),
                (None, None) => f.write_str("offen"),
            }
        }
        match self {
            Self::Offen => f.write_str("offen"),
            Self::Jahrgang { von: Some(a), bis: Some(b) } => {
                range(f, "Jahrgang", Some(a.min(b)), Some(a.max(b)))
            }
            Self::Jahrgang { von, bis } => range(f, "Jahrgang", von.as_ref(), bis.as_ref()),
            Self::Altersklasse { von, bis } => range(f, "AK", von.as_ref(), bis.as_ref()),
            Self::Unbekannt { code, von, bis } => write!(f, "{code};{von};{bis}"),
        }
    }
}

/// Eine Null, auch als `0000`.
fn is_zero(bound: &str) -> bool {
    !bound.is_empty() && bound.bytes().all(|b| b == b'0')
}

/// Ob eine Obergrenze „und jünger“ heißt.
fn is_unlimited(bound: &str) -> bool {
    bound == "9999" || is_zero(bound)
}

/// Beide Grenzen einer Klasse; `None`, wenn eine nicht lesbar ist.
fn bounds<T: FromStr>(von: &str, bis: &str) -> Option<(Option<T>, Option<T>)> {
    let lower = if is_zero(von) { None } else { Some(von.parse().ok()?) };
    let upper = if is_unlimited(bis) { None } else { Some(bis.parse().ok()?) };
    Some((lower, upper))
}

/// Altersklasse der Norm.
///
/// ```
/// use dsv::Altersklasse;
///
/// assert_eq!("100+".parse(), Ok(Altersklasse::MastersStaffel(100)));
/// assert_eq!(Altersklasse::Masters(25).to_string(), "25");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(
    feature = "tooling",
    ts(type = "'A' | 'B' | 'C' | 'D' | 'E' | 'J' | `${number}` | `${number}+`")
)]
#[non_exhaustive]
pub enum Altersklasse {
    /// Altersklasse A.
    A,
    /// Altersklasse B.
    B,
    /// Altersklasse C.
    C,
    /// Altersklasse D.
    D,
    /// Altersklasse E.
    E,
    /// Jugend.
    J,
    /// Masters im Einzel, etwa 25.
    Masters(u16),
    /// Masters-Staffel nach Gesamtalter, etwa 100+.
    MastersStaffel(u16),
}

impl fmt::Display for Altersklasse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::A => f.write_str("A"),
            Self::B => f.write_str("B"),
            Self::C => f.write_str("C"),
            Self::D => f.write_str("D"),
            Self::E => f.write_str("E"),
            Self::J => f.write_str("J"),
            Self::Masters(age) => write!(f, "{age}"),
            Self::MastersStaffel(age) => write!(f, "{age}+"),
        }
    }
}

impl FromStr for Altersklasse {
    type Err = ParseValueError;

    fn from_str(text: &str) -> Result<Self, ParseValueError> {
        let age = |digits: &str| {
            digits
                .bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| digits.parse().ok())
                .flatten()
                // 0 und 9999 heißen in der Datei „ohne Grenze“.
                .filter(|age| !matches!(age, 0 | 9999))
                .ok_or(ParseValueError { expected: "an age class such as A, 25 or 100+" })
        };
        match text {
            "A" => Ok(Self::A),
            "B" => Ok(Self::B),
            "C" => Ok(Self::C),
            "D" => Ok(Self::D),
            "E" => Ok(Self::E),
            "J" => Ok(Self::J),
            _ => match text.strip_suffix('+') {
                Some(digits) => age(digits).map(Self::MastersStaffel),
                None => age(text).map(Self::Masters),
            },
        }
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Altersklasse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Altersklasse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::text_serde::deserialize(deserializer, "Altersklasse", |text| text.parse().ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jahrgang(von: &str, bis: &str) -> Wertungsklasse {
        Wertungsklasse::from_fields(Some(Klassentyp::Jahrgang), von, bis)
    }

    #[test]
    fn deutet_die_grenzen() {
        assert_eq!(jahrgang("0", "9999"), Wertungsklasse::Offen);
        assert_eq!(jahrgang("0", ""), Wertungsklasse::Offen);
        assert_eq!(jahrgang("2012", ""), Wertungsklasse::jahrgang(2012, 2012));
        assert_eq!(jahrgang("2012", "0"), Wertungsklasse::Jahrgang { von: Some(2012), bis: None });
        assert!(matches!(jahrgang("A", "B"), Wertungsklasse::Unbekannt { .. }));
    }

    #[test]
    fn kennt_nur_einen_weg_zum_selben_text() {
        let ak = |von, bis| Wertungsklasse::Altersklasse { von, bis };
        for klasse in [
            Wertungsklasse::Jahrgang { von: None, bis: None },
            Wertungsklasse::Jahrgang { von: Some(0), bis: Some(2012) },
            Wertungsklasse::Jahrgang { von: Some(2012), bis: Some(9999) },
            ak(None, None),
            ak(Some(Altersklasse::Masters(0)), Some(Altersklasse::A)),
            ak(Some(Altersklasse::A), Some(Altersklasse::Masters(9999))),
            Wertungsklasse::Unbekannt { code: "JG".into(), von: "2012".into(), bis: "".into() },
            Wertungsklasse::Unbekannt { code: "JG".into(), von: "A".into(), bis: "B".into() },
        ] {
            assert!(!klasse.is_faithful(), "{klasse:?}");
        }
        for klasse in [Wertungsklasse::Offen, jahrgang("2013", "2012"), jahrgang("0", "2012")] {
            assert!(klasse.is_faithful(), "{klasse:?}");
        }
        assert!("0".parse::<Altersklasse>().is_err());
    }

    #[test]
    fn umfasst_auch_vertauschte_grenzen() {
        assert_eq!(jahrgang("2014", "2012").umfasst(2013), Some(true));
        assert_eq!(jahrgang("2012", "0").umfasst(2011), Some(false));
        let ak = Wertungsklasse::from_fields(Some(Klassentyp::Altersklasse), "A", "");
        assert_eq!(ak.umfasst(2012), None);
    }
}
