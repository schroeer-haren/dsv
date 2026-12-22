//! Felder: Datentypen, Regeln und die Zelle eines Zeilentyps.

use alloc::string::String;
use core::ops::RangeInclusive;

use super::{Listenart, Version};
use crate::diagnostic::DiagnosticCode;

/// Inhalt eines Felds in einem Zeilentyp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Cell<'a, T> {
    /// Nicht angegeben, oder die Norm-Schreibweise für „keine Angabe“.
    Empty,
    Value(T),
    /// Nicht lesbar; der Rohtext aus der Datei.
    Invalid(&'a str),
}

impl<T> Cell<'_, T> {
    /// Der gültige Wert, sonst `None`.
    pub(crate) fn value(self) -> Option<T> {
        match self {
            Self::Value(value) => Some(value),
            Self::Empty | Self::Invalid(_) => None,
        }
    }
}

impl<'a> Cell<'a, &'a str> {
    /// Der Text, auch wenn er nicht zum Datentyp passt.
    pub(crate) fn raw(self) -> &'a str {
        match self {
            Self::Value(text) | Self::Invalid(text) => text,
            Self::Empty => "",
        }
    }
}

impl<T> From<Option<T>> for Cell<'_, T> {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Self::Value)
    }
}

/// Ein Datentyp der Norm: wie ein Feld gelesen und geschrieben wird.
pub(crate) trait FieldType {
    /// Name des Datentyps in Meldungen.
    const KIND: &'static str;
    /// Zulässige Codes; leer bei Typen ohne Werteliste.
    const CODES: &'static [Allowed] = &[];
    /// Name des Code-Typs, unter dem die Formatreferenz die Klartexte nennt.
    #[cfg(feature = "tooling")]
    const CODE_TYPE: Option<&'static str> = None;
    /// Größte Zahl, falls der Typ weniger fasst als die 32 Bit der Norm.
    #[cfg(feature = "tooling")]
    const LIMIT: Option<u32> = None;
    type Value<'a>;

    /// Liest den Wert ohne umgebende Leerzeichen; `None`, wenn er nicht lesbar ist.
    fn decode(raw: &str, version: Version) -> Option<Self::Value<'_>>;
    fn encode(value: &Self::Value<'_>, out: &mut String);

    /// Warum die Schreibweise des Werts in dieser Version nicht diesen Wert meint; `None`,
    /// wenn sie es tut. Am Text allein sieht man es nicht: Bei manchen Codes hängt die
    /// Bedeutung an der Version, und ein `Unbekannt` kann einen bekannten Code enthalten.
    fn conflict(_value: &Self::Value<'_>, _version: Version) -> Option<DiagnosticCode> {
        None
    }
}

/// Besonderheit eines Codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// Steht so in der Norm.
    Regular,
    /// Kommt in echten Dateien vor, steht aber nicht in der Norm: lesen ja, schreiben nein.
    Tolerated,
    /// Fehlt in der Norm offenkundig aus Versehen: lesen und schreiben.
    Gap,
}

/// Ein zulässiger Code eines Felds.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Allowed {
    pub(crate) code: &'static str,
    since: Option<Version>,
    only_in: Option<Listenart>,
    pub(crate) note: Note,
}

impl Allowed {
    pub(crate) const fn new(code: &'static str) -> Self {
        Self { code, since: None, only_in: None, note: Note::Regular }
    }

    pub(crate) const fn since(self, version: Version) -> Self {
        Self { since: Some(version), ..self }
    }

    pub(crate) const fn only_in(self, listenart: Listenart) -> Self {
        Self { only_in: Some(listenart), ..self }
    }

    pub(crate) const fn tolerated(self) -> Self {
        Self { note: Note::Tolerated, ..self }
    }

    pub(crate) const fn gap(self) -> Self {
        Self { note: Note::Gap, ..self }
    }

    pub(crate) fn applies(&self, version: Version, listenart: Listenart) -> bool {
        self.since.is_none_or(|since| since <= version)
            && self.only_in.is_none_or(|only| only == listenart)
    }
}

/// Ein Feld eines Elements.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FieldDef {
    pub(crate) name: &'static str,
    /// Nur für die Formatreferenz; die Texte kämen sonst mit in jede Binärdatei.
    #[cfg(feature = "tooling")]
    pub(crate) doc: &'static str,
    #[cfg(feature = "tooling")]
    pub(crate) code_type: Option<&'static str>,
    #[cfg(feature = "tooling")]
    pub(crate) limit: Option<u32>,
    pub(crate) kind: &'static str,
    pub(crate) required: bool,
    pub(crate) none: Option<&'static str>,
    pub(crate) default: Option<&'static str>,
    pub(crate) range: Option<(u32, u32)>,
    pub(crate) since: Option<Version>,
    pub(crate) codes: &'static [Allowed],
    /// Codes gelten beim Lesen auch in anderer Groß- und Kleinschreibung, mit Warnung.
    pub(crate) any_case: bool,
}

impl FieldDef {
    pub(crate) const fn new<T: FieldType>(name: &'static str) -> Self {
        Self {
            name,
            #[cfg(feature = "tooling")]
            doc: "",
            #[cfg(feature = "tooling")]
            code_type: T::CODE_TYPE,
            #[cfg(feature = "tooling")]
            limit: T::LIMIT,
            kind: T::KIND,
            required: false,
            none: None,
            default: None,
            range: None,
            since: None,
            codes: T::CODES,
            any_case: false,
        }
    }

    #[cfg(feature = "tooling")]
    pub(crate) const fn doc(self, doc: &'static str) -> Self {
        Self { doc, ..self }
    }

    pub(crate) const fn required(self) -> Self {
        Self { required: true, ..self }
    }

    pub(crate) const fn none(self, text: &'static str) -> Self {
        Self { none: Some(text), ..self }
    }

    pub(crate) const fn default(self, text: &'static str) -> Self {
        Self { default: Some(text), ..self }
    }

    pub(crate) const fn range(self, range: RangeInclusive<u32>) -> Self {
        Self { range: Some((*range.start(), *range.end())), ..self }
    }

    pub(crate) const fn since(self, version: Version) -> Self {
        Self { since: Some(version), ..self }
    }

    pub(crate) const fn any_case(self) -> Self {
        Self { any_case: true, ..self }
    }

    pub(crate) const fn only(self, codes: &'static [Allowed]) -> Self {
        Self { codes, ..self }
    }

    /// Ob der Wert die Schreibweise der Norm für „keine Angabe“ ist. Echte Dateien schreiben
    /// eine Null auch als `0000`.
    pub(crate) fn is_none(&self, raw: &str) -> bool {
        self.none.is_some_and(|none| {
            raw == none || (none == "0" && !raw.is_empty() && raw.bytes().all(|b| b == b'0'))
        })
    }

    /// Die Schreibweise der Norm, falls das Feld auch andere annimmt; sonst der Text selbst.
    pub(crate) fn spelling<'a>(&self, raw: &'a str) -> &'a str {
        if !self.any_case {
            return raw;
        }
        let known = self.codes.iter().find(|allowed| allowed.code.eq_ignore_ascii_case(raw));
        known.map_or(raw, |allowed| allowed.code)
    }

    /// Ob es das Feld in dieser Version gibt.
    pub(crate) fn exists_in(&self, version: Version) -> bool {
        self.since.is_none_or(|since| since <= version)
    }
}

/// Zeichenkette (`ZK`).
pub(crate) struct Text;

impl FieldType for Text {
    const KIND: &'static str = "Text";
    type Value<'a> = &'a str;

    fn decode(raw: &str, _: Version) -> Option<&str> {
        Some(raw)
    }

    fn encode(value: &&str, out: &mut String) {
        out.push_str(value.trim());
    }
}

/// `Zahl`: nur Ziffern, ohne Vorzeichen. Führende Nullen sind zulässig.
macro_rules! zahl {
    ($($ty:ty: $limit:expr),+) => {$(
        impl FieldType for $ty {
            const KIND: &'static str = "Zahl";
            #[cfg(feature = "tooling")]
            const LIMIT: Option<u32> = $limit;
            type Value<'a> = Self;

            fn decode(raw: &str, _: Version) -> Option<Self> {
                // `parse` nähme auch ein führendes Pluszeichen an.
                raw.bytes().all(|b| b.is_ascii_digit()).then(|| raw.parse().ok()).flatten()
            }

            fn encode(value: &Self, out: &mut String) {
                use core::fmt::Write;
                // Schreiben in einen String schlägt nicht fehl.
                let _ = write!(out, "{value}");
            }
        }
    )+};
}
zahl!(u8: Some(u8::MAX as u32), u16: Some(u16::MAX as u32), u32: None);

/// Vereinskennzahl: vierstellig, mit führenden Nullen. Auswahlmannschaften der
/// Landesverbände haben Kennzahlen wie `0100`.
pub(crate) struct Kennzahl;

impl FieldType for Kennzahl {
    const KIND: &'static str = "Zahl";
    type Value<'a> = u16;

    fn decode(raw: &str, version: Version) -> Option<u16> {
        <u16 as FieldType>::decode(raw, version)
    }

    fn encode(value: &u16, out: &mut String) {
        use core::fmt::Write;
        // Schreiben in einen String schlägt nicht fehl.
        let _ = write!(out, "{value:04}");
    }
}

/// Grenze einer Wertungsklasse: Jahrgang, Altersklasse oder Masters-Angabe.
///
/// Der Wert bleibt Text; gedeutet wird er zusammen mit dem Typ der Klasse.
pub(crate) struct JgAk;

impl FieldType for JgAk {
    const KIND: &'static str = "Jahrgang oder Altersklasse";
    type Value<'a> = &'a str;

    fn decode(raw: &str, _: Version) -> Option<&str> {
        let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
        let valid = match raw.strip_suffix('+') {
            Some(number) => (2..=3).contains(&number.len()) && digits(number),
            None => {
                matches!(raw, "A" | "B" | "C" | "D" | "E" | "J")
                    || ((1..=4).contains(&raw.len()) && digits(raw))
            }
        };
        valid.then_some(raw)
    }

    fn encode(value: &&str, out: &mut String) {
        out.push_str(value);
    }
}

/// Zwei Codes für einen Wahrheitswert.
macro_rules! schalter {
    ($(#[doc = $doc:literal])+ $name:ident, $yes:literal, $no:literal) => {
        $(#[doc = $doc])+
        pub(crate) struct $name;

        impl FieldType for $name {
            const KIND: &'static str = "Code";
            const CODES: &'static [Allowed] = &[Allowed::new($yes), Allowed::new($no)];
            type Value<'a> = bool;

            fn decode(raw: &str, _: Version) -> Option<bool> {
                match raw {
                    $yes => Some(true),
                    $no => Some(false),
                    _ => None,
                }
            }

            fn encode(value: &bool, out: &mut String) {
                out.push_str(if *value { $yes } else { $no });
            }
        }
    };
}
schalter!(
    /// `J` oder `N`.
    JaNein,
    "J",
    "N"
);
schalter!(
    /// Vorzeichen einer Reaktionszeit; `true` heißt vor dem Signal.
    Vorzeichen,
    "-",
    "+"
);
