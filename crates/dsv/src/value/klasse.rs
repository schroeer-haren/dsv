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
    #[cfg_attr(feature = "serde", serde(deserialize_with = "no_fields"))]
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

/// Lehnt Grenzen an der offenen Klasse ab. `deny_unknown_fields` übergeht Varianten ohne Felder,
/// und die Grenzen fielen still weg.
#[cfg(feature = "serde")]
fn no_fields<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<(), D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct NoFields {}

    let NoFields {} = serde::Deserialize::deserialize(deserializer)?;
    Ok(())
}

/// Eine Angabe zur Klasse, die in der Datei etwas anderes hieße.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Mismatch {
    /// Das Feld der Norm.
    pub(crate) field: &'static str,
    pub(crate) value: String,
    pub(crate) expected: &'static str,
}

const LOWER: &str = "mindestJgAk";
const UPPER: &str = "maximalJgAk";
const ALTERSKLASSEN: &str = "0, A..E, J, 20, 100+";

impl Mismatch {
    const fn typ(value: String, expected: &'static str) -> Self {
        Self { field: "wertungsklasseTyp", value, expected }
    }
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

    /// Deutet eine Klasse, wie sie in der Datei steht: Art `JG` oder `AK`, `mindestJgAk` und
    /// `maximalJgAk`. Eine leere Obergrenze heißt „wie die untere“.
    ///
    /// Was sich nicht deuten lässt, wird [`Unbekannt`](Self::Unbekannt).
    ///
    /// ```
    /// use dsv::Wertungsklasse;
    ///
    /// let klasse = Wertungsklasse::from_fields("JG", "2012", "0");
    /// assert_eq!(klasse, Wertungsklasse::Jahrgang { von: Some(2012), bis: None });
    /// assert_eq!(Wertungsklasse::Offen.to_fields(), ["JG", "0", "9999"]);
    /// ```
    #[must_use]
    pub fn from_fields(typ: &str, von: &str, bis: &str) -> Self {
        // Die Art heißt in beiden Versionen gleich.
        Self::from_cells(Some(Klassentyp::from_code(typ, Version::Dsv8)), von, bis)
    }

    /// Die Klasse, wie sie in der Datei steht, siehe [`from_fields`](Self::from_fields). „Ohne
    /// Grenze“ heißt dort `0`, bei der offenen Klasse oben `9999`. Vertauschte Jahrgänge kommen geordnet heraus.
    #[must_use]
    pub fn to_fields(&self) -> [String; 3] {
        let (typ, von, bis) = self.to_cells();
        [typ.code().to_owned(), von, bis]
    }

    /// Deutet die drei Felder der Datei. Eine leere Obergrenze heißt „wie die untere“.
    ///
    /// Echte Dateien schreiben die offene Klasse als `0;9999`, `0;0` und `0;`, „und jünger“
    /// als `2012;0` und als `2012;9999`. Vertauschte Grenzen bleiben, wie sie sind.
    pub(crate) fn from_cells(typ: Option<Klassentyp>, von: &str, bis: &str) -> Self {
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

    /// Was an der Klasse in der Datei etwas anderes hieße als hier; `None`, wenn sie wieder als
    /// dieselbe gelesen wird.
    ///
    /// Für `0` und `9999` hat die Datei eine eigene Bedeutung, und eine Klasse ohne Grenzen
    /// ist die offene. Wer solche Werte ins Modell schreibt, bekommt beim Schreiben einen
    /// Fehler, statt dass still eine andere Klasse entsteht. Was schon wegen eines einzelnen
    /// Felds auffällt, zählt hier nicht noch einmal.
    pub(crate) fn mismatch(&self) -> Option<Mismatch> {
        fn bound<T: FromStr + PartialEq + ToString>(value: Option<&T>, upper: bool) -> bool {
            value.is_none_or(|value| {
                let text = value.to_string();
                let reserved = if upper { is_unlimited(&text) } else { is_zero(&text) };
                !reserved && text.parse().is_ok_and(|again: T| again == *value)
            })
        }
        fn check<T: FromStr + PartialEq + ToString>(
            von: Option<&T>,
            bis: Option<&T>,
            [lower, upper]: [&'static str; 2],
        ) -> Option<Mismatch> {
            let text = |value: Option<&T>| value.map(T::to_string).unwrap_or_default();
            if von.is_none() && bis.is_none() {
                Some(Mismatch::typ(String::new(), "offen"))
            } else if !bound(von, false) {
                Some(Mismatch { field: LOWER, value: text(von), expected: lower })
            } else if !bound(bis, true) {
                Some(Mismatch { field: UPPER, value: text(bis), expected: upper })
            } else {
                None
            }
        }

        match self {
            Self::Offen => None,
            Self::Jahrgang { von, bis } => {
                check(von.as_ref(), bis.as_ref(), ["1..9999", "1..9998"])
            }
            Self::Altersklasse { von, bis } => {
                check(von.as_ref(), bis.as_ref(), [ALTERSKLASSEN; 2])
            }
            Self::Unbekannt { code, von, bis } => {
                let readable = |bound: &str| JgAk::decode(bound, Version::Dsv8).is_some();
                if !readable(von) || !(bis.is_empty() || readable(bis)) {
                    return None;
                }
                let (typ, expected, fits): (_, _, fn(&str) -> bool) = match code.as_str() {
                    "JG" => ("jahrgang", "0, 1..9999", |text| text.parse::<u16>().is_ok()),
                    "AK" => ("altersklasse", ALTERSKLASSEN, |text| {
                        is_unlimited(text) || text.parse::<Altersklasse>().is_ok()
                    }),
                    _ => return None,
                };
                if !fits(von) {
                    Some(Mismatch { field: LOWER, value: von.clone(), expected })
                } else if !(bis.is_empty() || fits(bis)) {
                    Some(Mismatch { field: UPPER, value: bis.clone(), expected })
                } else {
                    // Beide Grenzen sind deutbar; dafür gibt es die eigene Variante.
                    Some(Mismatch::typ(code.clone(), typ))
                }
            }
        }
    }

    /// Vertauschte Jahrgänge in der Reihenfolge der Norm, den ältesten zuerst. Sie umfassen
    /// dasselbe. Eine 9999 bleibt stehen, denn als Obergrenze hieße sie „und jünger“.
    pub(crate) fn ordered(&self) -> Self {
        match *self {
            Self::Jahrgang { von: Some(von), bis: Some(bis) }
                if von > bis && von != 9999 && bis != 0 =>
            {
                Self::jahrgang(bis, von)
            }
            _ => self.clone(),
        }
    }

    /// Die drei Felder der Datei. „Und jünger“ und „und älter“ stehen dort als `0`.
    pub(crate) fn to_cells(&self) -> (Klassentyp, String, String) {
        fn bound<T: ToString>(value: Option<&T>) -> String {
            value.map_or_else(|| "0".to_owned(), T::to_string)
        }
        match &self.ordered() {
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
    // Rust nähme bei einer Zahl auch ein Pluszeichen davor an.
    let parse = |bound: &str| (!bound.starts_with('+')).then(|| bound.parse().ok()).flatten();
    let lower = if is_zero(von) { None } else { Some(parse(von)?) };
    let upper = if is_unlimited(bis) { None } else { Some(parse(bis)?) };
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
        Wertungsklasse::from_cells(Some(Klassentyp::Jahrgang), von, bis)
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
        let raw = |code: &str, von: &str, bis: &str| Wertungsklasse::Unbekannt {
            code: code.into(),
            von: von.into(),
            bis: bis.into(),
        };
        let (typ, von, bis) = ("wertungsklasseTyp", "mindestJgAk", "maximalJgAk");
        for (klasse, field) in [
            (Wertungsklasse::Jahrgang { von: None, bis: None }, typ),
            (Wertungsklasse::Jahrgang { von: Some(0), bis: Some(2012) }, von),
            (Wertungsklasse::Jahrgang { von: Some(2012), bis: Some(9999) }, bis),
            (Wertungsklasse::Jahrgang { von: Some(2012), bis: Some(0) }, bis),
            (ak(None, None), typ),
            (ak(Some(Altersklasse::Masters(0)), Some(Altersklasse::A)), von),
            (ak(Some(Altersklasse::A), Some(Altersklasse::Masters(9999))), bis),
            (raw("JG", "2012", ""), typ),
            (raw("JG", "A", "B"), von),
            (raw("JG", "2012", "B"), bis),
        ] {
            assert_eq!(klasse.mismatch().map(|found| found.field), Some(field), "{klasse:?}");
        }
        for klasse in [
            Wertungsklasse::Offen,
            jahrgang("2013", "2012"),
            jahrgang("0", "2012"),
            ak(Some(Altersklasse::MastersStaffel(100)), None),
            // Meldet schon das einzelne Feld.
            raw("JG", "§", "2012"),
            raw("XX", "2012", ""),
        ] {
            assert_eq!(klasse.mismatch(), None, "{klasse:?}");
        }
        assert!("0".parse::<Altersklasse>().is_err());
    }

    /// `mismatch` sagt genau dann nichts, wenn die Klasse den Weg durch die Datei übersteht.
    #[test]
    fn abweichung_heisst_andere_deutung() {
        let years = [None, Some(0), Some(1), Some(2012), Some(9998), Some(9999)];
        let ages = [
            None,
            Some(Altersklasse::A),
            Some(Altersklasse::J),
            Some(Altersklasse::Masters(0)),
            Some(Altersklasse::Masters(25)),
            Some(Altersklasse::Masters(9999)),
            Some(Altersklasse::MastersStaffel(100)),
        ];
        let years =
            years.iter().flat_map(|&von| years.map(|bis| Wertungsklasse::Jahrgang { von, bis }));
        let ages =
            ages.iter().flat_map(|&von| ages.map(|bis| Wertungsklasse::Altersklasse { von, bis }));
        for klasse in years.chain(ages) {
            let (typ, von, bis) = klasse.to_cells();
            let again = Wertungsklasse::from_cells(Some(typ), &von, &bis);
            assert_eq!(klasse.mismatch().is_none(), again == klasse.ordered(), "{klasse:?}");
        }
    }

    #[test]
    fn schreibt_jahrgaenge_geordnet() {
        let fields = |von, bis| {
            let [_, von, bis] = Wertungsklasse::jahrgang(von, bis).to_fields();
            (von, bis)
        };
        assert_eq!(fields(2013, 2012), ("2012".to_owned(), "2013".to_owned()));
        assert_eq!(fields(2012, 2013), ("2012".to_owned(), "2013".to_owned()));
        // `2012;9999` hieße „2012 und jünger“.
        assert_eq!(fields(9999, 2012), ("9999".to_owned(), "2012".to_owned()));
    }

    #[test]
    fn umfasst_auch_vertauschte_grenzen() {
        assert_eq!(jahrgang("2014", "2012").umfasst(2013), Some(true));
        assert_eq!(jahrgang("2012", "0").umfasst(2011), Some(false));
        let ak = Wertungsklasse::from_cells(Some(Klassentyp::Altersklasse), "A", "");
        assert_eq!(ak.umfasst(2012), None);
    }
}
