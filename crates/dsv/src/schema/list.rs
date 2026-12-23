//! Elemente, ihre Häufigkeit und die Listenarten der Norm.

use core::fmt;

use super::{Cell, FieldDef, FieldType};

/// Fassung des DSV-Standards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Version {
    /// DSV7, zulässig bis 31.12.2026.
    Dsv7,
    /// DSV8, gültig ab 01.08.2026.
    Dsv8,
}

impl Version {
    /// Die Zahl aus dem Element `FORMAT`.
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::Dsv7 => 7,
            Self::Dsv8 => 8,
        }
    }

    /// Die Version zu einer Zahl; `None` bei einer nicht unterstützten.
    #[must_use]
    pub const fn from_number(number: u8) -> Option<Self> {
        match number {
            7 => Some(Self::Dsv7),
            8 => Some(Self::Dsv8),
            _ => None,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DSV{}", self.number())
    }
}

/// Die vier Listenarten der Norm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Listenart {
    /// Ausschreibung.
    Wettkampfdefinitionsliste,
    /// Meldung eines Vereins.
    Vereinsmeldeliste,
    /// Protokoll mit den Ergebnissen aller Vereine.
    Wettkampfergebnisliste,
    /// Ergebnisse eines Vereins.
    Vereinsergebnisliste,
}

impl Listenart {
    pub(crate) const ALL: [Self; 4] = [
        Self::Wettkampfdefinitionsliste,
        Self::Vereinsmeldeliste,
        Self::Wettkampfergebnisliste,
        Self::Vereinsergebnisliste,
    ];

    /// Der Name, wie er im Element `FORMAT` steht.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Wettkampfdefinitionsliste => "Wettkampfdefinitionsliste",
            Self::Vereinsmeldeliste => "Vereinsmeldeliste",
            Self::Wettkampfergebnisliste => "Wettkampfergebnisliste",
            Self::Vereinsergebnisliste => "Vereinsergebnisliste",
        }
    }

    /// Echte Dateien schreiben die Listenart auch ganz in Großbuchstaben.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|art| art.name().eq_ignore_ascii_case(name))
    }
}

impl fmt::Display for Listenart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Ein Element der Norm mit seinen Feldern in der vorgeschriebenen Reihenfolge.
#[derive(Debug)]
pub(crate) struct ElementDef {
    pub(crate) name: &'static str,
    /// Nur für die Formatreferenz; die Texte kämen sonst mit in jede Binärdatei.
    #[cfg(feature = "tooling")]
    pub(crate) doc: &'static str,
    /// Seiten in der Norm DSV8, eine je Listenart.
    #[cfg(feature = "tooling")]
    pub(crate) spec: &'static str,
    pub(crate) fields: &'static [FieldDef],
}

/// Liefert die Felder einer Zeile der Reihe nach.
pub(crate) trait ReadCells<'a> {
    fn read<T: FieldType>(&mut self) -> Cell<'a, T::Value<'a>>;
}

/// Nimmt die Felder einer Zeile der Reihe nach auf.
pub(crate) trait WriteCells {
    fn write<'a, T: FieldType>(&mut self, cell: &Cell<'a, T::Value<'a>>);
}

/// Ein Zeilentyp aus `elements!`.
pub(crate) trait Row<'a>: Sized {
    const DEF: &'static ElementDef;

    fn read<C: ReadCells<'a>>(cells: &mut C) -> Self;
    fn write<C: WriteCells>(&self, cells: &mut C);
}

/// Ein Element in einer Listenart samt erlaubter Häufigkeit.
#[derive(Debug)]
pub(crate) struct Occurrence {
    pub(crate) def: &'static ElementDef,
    pub(crate) min: u32,
    /// `None` heißt beliebig oft.
    pub(crate) max: Option<u32>,
    /// Das Element gibt es erst ab dieser Version.
    pub(crate) since: Option<Version>,
}

impl Occurrence {
    /// Genau einmal.
    pub(crate) const fn once<R: Row<'static>>() -> Self {
        Self { def: R::DEF, min: 1, max: Some(1), since: None }
    }

    /// Höchstens einmal.
    pub(crate) const fn at_most_once<R: Row<'static>>() -> Self {
        Self { def: R::DEF, min: 0, max: Some(1), since: None }
    }

    /// Mindestens `min`-mal.
    pub(crate) const fn many<R: Row<'static>>(min: u32) -> Self {
        Self { def: R::DEF, min, max: None, since: None }
    }

    pub(crate) const fn since(self, version: Version) -> Self {
        Self { since: Some(version), ..self }
    }

    /// Ob es das Element in dieser Version gibt.
    pub(crate) fn exists_in(&self, version: Version) -> bool {
        self.since.is_none_or(|since| since <= version)
    }
}

/// Die Elemente einer Listenart, ohne den Rahmen aus `FORMAT` und `DATEIENDE`.
#[derive(Debug)]
pub(crate) struct ListDef {
    pub(crate) listenart: Listenart,
    pub(crate) elements: &'static [Occurrence],
}

impl ListDef {
    /// Sucht ein Element; Groß- und Kleinschreibung zählen nicht.
    pub(crate) fn find(&self, element: &str) -> Option<&'static ElementDef> {
        self.elements.iter().map(|o| o.def).find(|def| def.name.eq_ignore_ascii_case(element))
    }
}

/// Die Tabelle einer Listenart.
pub(crate) fn list_def(listenart: Listenart) -> &'static ListDef {
    match listenart {
        Listenart::Wettkampfdefinitionsliste => {
            &super::wettkampfdefinitionsliste::WETTKAMPFDEFINITIONSLISTE
        }
        Listenart::Vereinsmeldeliste => &super::vereinsmeldeliste::VEREINSMELDELISTE,
        Listenart::Wettkampfergebnisliste => &super::ergebnisliste::WETTKAMPFERGEBNISLISTE,
        Listenart::Vereinsergebnisliste => &super::ergebnisliste::VEREINSERGEBNISLISTE,
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::*;
    use crate::schema::ergebnisliste::ErgebnisRow;
    use crate::schema::vereinsmeldeliste::MeldungRow;
    use crate::schema::wettkampfdefinitionsliste::DefinitionRow;

    /// Ein Element ohne Zeilentyp in der Aufzählung würde still überlesen.
    #[test]
    fn jede_aufzaehlung_kennt_alle_elemente_ihrer_listen() {
        let enums: [(&[Listenart], &[&str]); 3] = [
            (
                &[Listenart::Wettkampfergebnisliste, Listenart::Vereinsergebnisliste],
                ErgebnisRow::ELEMENTS,
            ),
            (&[Listenart::Wettkampfdefinitionsliste], DefinitionRow::ELEMENTS),
            (&[Listenart::Vereinsmeldeliste], MeldungRow::ELEMENTS),
        ];
        for (lists, elements) in enums {
            let expected: BTreeSet<_> = lists
                .iter()
                .flat_map(|&list| list_def(list).elements)
                .map(|occurrence| occurrence.def.name)
                .collect();
            assert_eq!(elements.iter().copied().collect::<BTreeSet<_>>(), expected);
        }
    }
    /// Was eine Version nicht kennt, lässt der Schreiber ohne Befund weg, wenn es dem
    /// Unterlassungswert gleicht. Ein falscher Unterlassungswert wäre dort ein stiller Verlust;
    /// wer ein Feld ergänzt, trägt es deshalb hier ein.
    #[test]
    fn neue_felder_haben_den_richtigen_unterlassungswert() {
        let mut found = BTreeSet::new();
        for occurrence in Listenart::ALL.into_iter().flat_map(|list| list_def(list).elements) {
            for field in occurrence.def.fields {
                if occurrence.since.or(field.since).is_some() {
                    found.insert((occurrence.def.name, field.name, field.default));
                }
            }
        }
        let expected = [
            ("BANKVERBINDUNG", "kontoinhaber", None),
            ("KARIMELDUNG", "geschlecht", None),
            ("LASTSCHRIFT", "hinweis", Some("N")),
            ("TRAINER", "geschlecht", None),
            ("VEREIN", "lastschrift", Some("N")),
        ];
        assert_eq!(found, BTreeSet::from(expected));
    }
}
