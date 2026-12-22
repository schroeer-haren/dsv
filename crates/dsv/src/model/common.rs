//! Bausteine, die in mehreren Listen vorkommen.

use alloc::string::String;

use crate::schema::codes::{Bahnlaenge, Geschlecht, Wettkampfart, Zeitmessung};
use crate::value::Wertungsklasse;

/// Die Software, die eine Datei geschrieben hat.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Erzeuger {
    /// Name der Software.
    pub software: String,
    /// Version der Software.
    pub version: String,
    /// E-Mail-Adresse des Herstellers.
    pub kontakt: String,
}

impl Erzeuger {
    /// Angaben zur schreibenden Software.
    #[must_use]
    pub fn new(
        software: impl Into<String>,
        version: impl Into<String>,
        kontakt: impl Into<String>,
    ) -> Self {
        Self { software: software.into(), version: version.into(), kontakt: kontakt.into() }
    }
}

/// Eckdaten der Veranstaltung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Veranstaltung {
    /// Name der Veranstaltung.
    pub bezeichnung: String,
    /// Ort der Veranstaltung, nicht der Name des Bads.
    pub ort: String,
    /// Bahnlänge des Wettkampfbeckens.
    pub bahnlaenge: Bahnlaenge,
    /// Art der Zeitmessung.
    pub zeitmessung: Zeitmessung,
}

impl Veranstaltung {
    /// Alle Eckdaten sind Pflicht.
    #[must_use]
    pub fn new(
        bezeichnung: impl Into<String>,
        ort: impl Into<String>,
        bahnlaenge: Bahnlaenge,
        zeitmessung: Zeitmessung,
    ) -> Self {
        Self { bezeichnung: bezeichnung.into(), ort: ort.into(), bahnlaenge, zeitmessung }
    }
}

/// Ansprechperson mit Anschrift.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Kontakt {
    /// Nachname, Vorname.
    pub name: String,
    /// E-Mail-Adresse.
    pub email: String,
    /// Straße und Hausnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub strasse: Option<String>,
    /// Postleitzahl.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub plz: Option<String>,
    /// Ort.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ort: Option<String>,
    /// Land als dreistelliges Nationenkürzel.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub land: Option<String>,
    /// Telefonnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub telefon: Option<String>,
    /// Faxnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub fax: Option<String>,
}

impl Kontakt {
    /// Name und E-Mail-Adresse sind Pflicht.
    #[must_use]
    pub fn new(name: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            strasse: None,
            plz: None,
            ort: None,
            land: None,
            telefon: None,
            fax: None,
        }
    }
}

/// Ausrichter der Veranstaltung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Ausrichter {
    /// Name des Vereins oder Verbands.
    pub name: String,
    /// Ansprechperson.
    pub kontakt: Kontakt,
}

impl Ausrichter {
    /// Ausrichter mit Ansprechperson.
    #[must_use]
    pub fn new(name: impl Into<String>, kontakt: Kontakt) -> Self {
        Self { name: name.into(), kontakt }
    }
}

/// Der Lauf, über den man sich für einen Wettkampf qualifiziert.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Qualifikation {
    /// Nummer des Wettkampfs.
    pub nummer: u16,
    /// Art des Wettkampfs; fehlt in manchen Dateien.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub art: Option<Wettkampfart>,
}

impl Qualifikation {
    /// Verweis auf den Lauf mit dieser Nummer.
    #[must_use]
    pub fn new(nummer: u16) -> Self {
        Self { nummer, art: None }
    }
}

/// Eine Wertung innerhalb eines Wettkampfs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Wertung {
    /// In der ganzen Veranstaltung eindeutige Kennung.
    pub id: u32,
    /// Wer gewertet wird.
    pub klasse: Wertungsklasse,
    /// Geschlecht; nennt die Datei keins, das des Wettkampfs.
    pub geschlecht: Geschlecht,
    /// Bezeichnung der Wertung.
    pub name: String,
}

impl Wertung {
    /// Alle Angaben sind Pflicht.
    #[must_use]
    pub fn new(
        id: u32,
        klasse: Wertungsklasse,
        geschlecht: Geschlecht,
        name: impl Into<String>,
    ) -> Self {
        Self { id, klasse, geschlecht, name: name.into() }
    }
}

/// Nummer und Art zusammen: Dieselbe Nummer gibt es als Vorlauf und als Finale.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct WettkampfKey {
    /// Nummer des Wettkampfs.
    pub nummer: u16,
    /// Art des Wettkampfs.
    pub art: Wettkampfart,
}

impl WettkampfKey {
    /// Verweis auf einen Wettkampf.
    #[must_use]
    pub fn new(nummer: u16, art: Wettkampfart) -> Self {
        Self { nummer, art }
    }
}
