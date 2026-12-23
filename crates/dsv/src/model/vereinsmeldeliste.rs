//! Modell der Vereinsmeldeliste: was ein Verein zu einer Veranstaltung meldet.
//!
//! Dieselben Typen dienen zum Lesen und zum Bauen. `new` verlangt, was die Norm verlangt; alles
//! Weitere kommt mit gleichnamigen Methoden dazu:
//!
//! ```
//! use dsv::vereinsmeldeliste::{Person, Start};
//! use dsv::Geschlecht;
//!
//! let person = Person::new(1, "Schmidt, Lea", Geschlecht::Weiblich, 2012)
//!     .dsv_id(123456)
//!     .start(Start::new(12).meldezeit("32,10".parse()?));
//! # Ok::<(), dsv::ParseValueError>(())
//! ```

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use super::{Erzeuger, Kontakt, Qualifikation, Veranstaltung};
use crate::diagnostic::Loss;
use crate::schema::codes::{
    Ausuebung, Geschlecht, Kampfrichtergruppe, Kampfrichterposition, Startklasse, StartklasseBrust,
    StartklasseLagen, Technik, Wettkampfart,
};
use crate::value::{Datum, Kennzahl, Strecke, Uhrzeit, Wertungsklasse, Zeit};

/// Die Meldung eines Vereins zu einer Veranstaltung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Vereinsmeldeliste {
    /// Steht in JSON dabei, damit sich die Listen unterscheiden lassen.
    #[cfg_attr(feature = "tooling", ts(inline))]
    pub(crate) listenart: Meldungsart,
    /// Software, die die Datei geschrieben hat.
    pub erzeuger: Erzeuger,
    /// Eckdaten der Veranstaltung.
    pub veranstaltung: Veranstaltung,
    /// Abschnitte der Veranstaltung.
    #[cfg_attr(feature = "serde", serde(default))]
    pub abschnitte: Vec<Abschnitt>,
    /// Wettkämpfe der Veranstaltung, in der Reihenfolge, in der sie stattfinden.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wettkaempfe: Vec<Wettkampf>,
    /// Der meldende Verein.
    pub verein: Verein,
    /// Wer Fragen zur Meldung beantwortet.
    pub ansprechpartner: Kontakt,
    /// Kampfrichter, die der Verein stellt.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kampfrichter: Vec<Kampfrichter>,
    /// Trainer; Personen verweisen auf ihre Nummer.
    #[cfg_attr(feature = "serde", serde(default))]
    pub trainer: Vec<Trainer>,
    /// Alle Personen mit ihren Einzelstarts, auch wer nur in einer Staffel schwimmt.
    #[cfg_attr(feature = "serde", serde(default))]
    pub personen: Vec<Person>,
    /// Staffeln mit ihren Starts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub staffeln: Vec<Staffel>,
    /// Angaben der gelesenen Datei, die im Modell fehlen.
    #[cfg_attr(feature = "serde", serde(default))]
    pub losses: Vec<Loss>,
}

/// Der Name der Liste, als eigener Typ mit nur einem Wert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
pub(crate) enum Meldungsart {
    #[default]
    Vereinsmeldeliste,
}

impl Vereinsmeldeliste {
    /// Eine Meldung ohne Abschnitte, Wettkämpfe und Starts.
    #[must_use]
    pub fn new(
        erzeuger: Erzeuger,
        veranstaltung: Veranstaltung,
        verein: Verein,
        ansprechpartner: Kontakt,
    ) -> Self {
        Self {
            listenart: Meldungsart::Vereinsmeldeliste,
            erzeuger,
            veranstaltung,
            abschnitte: Vec::new(),
            wettkaempfe: Vec::new(),
            verein,
            ansprechpartner,
            kampfrichter: Vec::new(),
            trainer: Vec::new(),
            personen: Vec::new(),
            staffeln: Vec::new(),
            losses: Vec::new(),
        }
    }
}

/// Ein Abschnitt der Veranstaltung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Abschnitt")
)]
#[non_exhaustive]
pub struct Abschnitt {
    /// Nummer des Abschnitts.
    pub nummer: u8,
    /// Tag; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub datum: Option<Datum>,
    /// Beginn; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub anfangszeit: Option<Uhrzeit>,
    /// Ob die Uhrzeit den Abstand zum vorherigen Abschnitt angibt.
    pub relativ: bool,
}

impl Abschnitt {
    /// Ein Abschnitt mit fester Anfangszeit.
    #[must_use]
    pub fn new(nummer: u8, datum: Datum, anfangszeit: Uhrzeit) -> Self {
        Self { nummer, datum: Some(datum), anfangszeit: Some(anfangszeit), relativ: false }
    }

    /// Die Uhrzeit ist der Abstand zum vorherigen Abschnitt.
    #[must_use]
    pub fn relativ(mut self, relativ: bool) -> Self {
        self.relativ = relativ;
        self
    }
}

/// Ein Wettkampf, zu dem gemeldet werden kann.
///
/// Starts nennen nur seine Nummer. Gemeldet wird zu Vorläufen und Entscheidungen; andere Arten
/// dürfen dastehen, nehmen aber keine Meldung an.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Wettkampf")
)]
#[non_exhaustive]
pub struct Wettkampf {
    /// Nummer des Wettkampfs.
    pub nummer: u16,
    /// Art des Wettkampfs.
    pub art: Wettkampfart,
    /// Nummer des Abschnitts.
    pub abschnitt: u8,
    /// Strecke; bei Staffeln gehört die Zahl der Teilnehmenden dazu.
    pub strecke: Strecke,
    /// Schwimmart.
    pub technik: Technik,
    /// Welcher Teil der Schwimmart geschwommen wird.
    pub ausuebung: Ausuebung,
    /// Wer startet.
    pub geschlecht: Geschlecht,
    /// Lauf, über den man sich qualifiziert.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub qualifikation: Option<Qualifikation>,
    /// Kommentar in derselben Zeile der Datei, ohne die Klammern `(*` und `*)`. Die Norm hat kein
    /// Feld für den Namen einer Sonderform; Programme schreiben ihn hierher. Geschrieben wird er
    /// nur, wenn er dasteht; ein Semikolon und die Klammern selbst darf er nicht enthalten.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kommentar: Option<String>,
}

impl Wettkampf {
    /// Ein Wettkampf über die ganze Lage.
    #[must_use]
    pub fn new(
        nummer: u16,
        art: Wettkampfart,
        abschnitt: u8,
        strecke: Strecke,
        technik: Technik,
        geschlecht: Geschlecht,
    ) -> Self {
        Self {
            nummer,
            art,
            abschnitt,
            strecke,
            technik,
            ausuebung: Ausuebung::GanzeLage,
            geschlecht,
            qualifikation: None,
            kommentar: None,
        }
    }

    /// Nur ein Teil der Lage, etwa Beine.
    #[must_use]
    pub fn ausuebung(mut self, ausuebung: Ausuebung) -> Self {
        self.ausuebung = ausuebung;
        self
    }

    /// Der Lauf, über den man sich qualifiziert.
    #[must_use]
    pub fn qualifikation(mut self, qualifikation: Qualifikation) -> Self {
        self.qualifikation = Some(qualifikation);
        self
    }

    /// Ein Kommentar in derselben Zeile, etwa der Name einer Sonderform.
    #[must_use]
    pub fn kommentar(mut self, kommentar: impl Into<String>) -> Self {
        self.kommentar = Some(kommentar.into());
        self
    }

    /// Ob man zu diesem Wettkampf melden kann: nur zu Vorläufen und Entscheidungen.
    pub(crate) const fn accepts_entries(&self) -> bool {
        matches!(self.art, Wettkampfart::Vorlauf | Wettkampfart::Entscheidung)
    }
}

/// Der meldende Verein.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Verein")
)]
#[non_exhaustive]
pub struct Verein {
    /// Name des Vereins.
    pub name: String,
    /// Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kennzahl: Option<Kennzahl>,
    /// Kennzahl des Landesschwimmverbands: 1 bis 18, 99 für Auswahlmannschaften, 0 im Ausland.
    /// Zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub landesverband: Option<u16>,
    /// Nationenkürzel, etwa `GER`.
    pub nation: String,
    /// Ob der Verein dem Einzug per Lastschrift zustimmt. Gibt es ab DSV8; ohne Angabe heißt es
    /// nein. In DSV7 lässt sich deshalb nur `true` nicht schreiben.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub lastschrift: Option<bool>,
}

impl Verein {
    /// Ein Verein mit Namen und Nationenkürzel.
    #[must_use]
    pub fn new(name: impl Into<String>, nation: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kennzahl: None,
            landesverband: None,
            nation: nation.into(),
            lastschrift: None,
        }
    }

    /// Die Vereinskennzahl.
    #[must_use]
    pub fn kennzahl(mut self, kennzahl: Kennzahl) -> Self {
        self.kennzahl = Some(kennzahl);
        self
    }

    /// Die Kennzahl des Landesschwimmverbands.
    #[must_use]
    pub fn landesverband(mut self, landesverband: u16) -> Self {
        self.landesverband = Some(landesverband);
        self
    }

    /// Ob der Verein dem Einzug per Lastschrift zustimmt; `true` nur in DSV8.
    #[must_use]
    pub fn lastschrift(mut self, lastschrift: bool) -> Self {
        self.lastschrift = Some(lastschrift);
        self
    }
}

/// Eine Kampfrichterin oder ein Kampfrichter des Vereins.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Kampfrichter")
)]
#[non_exhaustive]
pub struct Kampfrichter {
    /// Laufende Nummer in der Datei. Fehlt sie, vergibt das Schreiben die nächste freie.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub nummer: Option<u32>,
    /// Nachname, Vorname.
    pub name: String,
    /// Kampfrichtergruppe, für die die Person ausgebildet ist.
    pub gruppe: Kampfrichtergruppe,
    /// Geschlecht; gibt es ab DSV8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub geschlecht: Option<Geschlecht>,
    /// Abschnitte, in denen die Person zur Verfügung steht.
    #[cfg_attr(feature = "serde", serde(default))]
    pub einsaetze: Vec<Einsatz>,
}

impl Kampfrichter {
    /// Name und Gruppe sind Pflicht.
    #[must_use]
    pub fn new(name: impl Into<String>, gruppe: Kampfrichtergruppe) -> Self {
        Self { nummer: None, name: name.into(), gruppe, geschlecht: None, einsaetze: Vec::new() }
    }

    /// Eine feste Nummer statt der nächsten freien.
    #[must_use]
    pub fn nummer(mut self, nummer: u32) -> Self {
        self.nummer = Some(nummer);
        self
    }

    /// Das Geschlecht; nur DSV8.
    #[must_use]
    pub fn geschlecht(mut self, geschlecht: Geschlecht) -> Self {
        self.geschlecht = Some(geschlecht);
        self
    }

    /// Steht in diesem Abschnitt zur Verfügung.
    #[must_use]
    pub fn einsatz(mut self, abschnitt: u8) -> Self {
        self.einsaetze.push(Einsatz { abschnitt, wunsch: None });
        self
    }

    /// Steht in diesem Abschnitt zur Verfügung, am liebsten für diese Aufgabe.
    #[must_use]
    pub fn einsatz_als(mut self, abschnitt: u8, wunsch: Kampfrichterposition) -> Self {
        self.einsaetze.push(Einsatz { abschnitt, wunsch: Some(wunsch) });
        self
    }
}

/// Ein Abschnitt, in dem jemand zur Verfügung steht.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Einsatz")
)]
#[non_exhaustive]
pub struct Einsatz {
    /// Nummer des Abschnitts.
    pub abschnitt: u8,
    /// Gewünschte Aufgabe.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub wunsch: Option<Kampfrichterposition>,
}

impl Einsatz {
    /// Ein Abschnitt ohne gewünschte Aufgabe.
    #[must_use]
    pub const fn new(abschnitt: u8) -> Self {
        Self { abschnitt, wunsch: None }
    }
}

/// Eine Trainerin oder ein Trainer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Trainer")
)]
#[non_exhaustive]
pub struct Trainer {
    /// Nummer innerhalb dieser Meldung; Personen verweisen darauf.
    pub nummer: u32,
    /// Nachname, Vorname.
    pub name: String,
    /// Geschlecht; gibt es ab DSV8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub geschlecht: Option<Geschlecht>,
}

impl Trainer {
    /// Nummer und Name sind Pflicht.
    #[must_use]
    pub fn new(nummer: u32, name: impl Into<String>) -> Self {
        Self { nummer, name: name.into(), geschlecht: None }
    }

    /// Das Geschlecht; nur DSV8.
    #[must_use]
    pub fn geschlecht(mut self, geschlecht: Geschlecht) -> Self {
        self.geschlecht = Some(geschlecht);
        self
    }
}

/// Eine gemeldete Person mit ihren Einzelstarts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Person")
)]
#[non_exhaustive]
pub struct Person {
    /// Kennung innerhalb dieser Meldung; Staffeln verweisen darauf.
    pub id: u32,
    /// Nachname, Vorname.
    pub name: String,
    /// Sechsstellige DSV-ID. Ohne Angabe schreibt die Bibliothek die vorgeschriebene `0`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub dsv_id: Option<u32>,
    /// Geschlecht.
    pub geschlecht: Geschlecht,
    /// Geburtsjahrgang; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub jahrgang: Option<u16>,
    /// Altersklasse; die Norm beschreibt das Feld nicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub altersklasse: Option<u16>,
    /// Nummer aus `trainer` der Meldung.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub trainer: Option<u32>,
    /// Bis zu drei Nationenkürzel.
    #[cfg_attr(feature = "serde", serde(default))]
    pub nationen: Vec<String>,
    /// Startklassen im Para-Schwimmen.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub handicap: Option<Handicap>,
    /// Einzelstarts; leer, wenn die Person nur in Staffeln schwimmt.
    #[cfg_attr(feature = "serde", serde(default))]
    pub starts: Vec<Start>,
}

impl Person {
    /// Eine Person ohne Starts.
    #[must_use]
    pub fn new(id: u32, name: impl Into<String>, geschlecht: Geschlecht, jahrgang: u16) -> Self {
        Self {
            id,
            name: name.into(),
            dsv_id: None,
            geschlecht,
            jahrgang: Some(jahrgang),
            altersklasse: None,
            trainer: None,
            nationen: Vec::new(),
            handicap: None,
            starts: Vec::new(),
        }
    }

    /// Die sechsstellige DSV-ID.
    #[must_use]
    pub fn dsv_id(mut self, dsv_id: u32) -> Self {
        self.dsv_id = Some(dsv_id);
        self
    }

    /// Die Altersklasse.
    #[must_use]
    pub fn altersklasse(mut self, altersklasse: u16) -> Self {
        self.altersklasse = Some(altersklasse);
        self
    }

    /// Die Nummer einer Trainerin oder eines Trainers.
    #[must_use]
    pub fn trainer(mut self, trainer: u32) -> Self {
        self.trainer = Some(trainer);
        self
    }

    /// Eine Staatsangehörigkeit; bis zu dreimal.
    #[must_use]
    pub fn nation(mut self, nation: impl Into<String>) -> Self {
        self.nationen.push(nation.into());
        self
    }

    /// Die Startklassen im Para-Schwimmen.
    #[must_use]
    pub fn handicap(mut self, handicap: Handicap) -> Self {
        self.handicap = Some(handicap);
        self
    }

    /// Ein Einzelstart.
    #[must_use]
    pub fn start(mut self, start: Start) -> Self {
        self.starts.push(start);
        self
    }
}

/// Startklassen im Para-Schwimmen.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Handicap")
)]
#[non_exhaustive]
pub struct Handicap {
    /// Kennung beim Deutschen Behindertensportverband.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub dbs_id: Option<String>,
    /// Kennung beim Internationalen Paralympischen Komitee.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ipc_id: Option<String>,
    /// Startklasse für Freistil, Rücken und Schmetterling.
    pub startklasse: Startklasse,
    /// Startklasse für Brust.
    pub brust: StartklasseBrust,
    /// Startklasse für Lagen.
    pub lagen: StartklasseLagen,
    /// Ausnahmen der Klassifizierung, durch einzelne Leerzeichen getrennt, etwa `T A 3 12+`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub exceptions: Option<String>,
}

impl Handicap {
    /// Alle drei Startklassen sind Pflicht.
    #[must_use]
    pub fn new(startklasse: Startklasse, brust: StartklasseBrust, lagen: StartklasseLagen) -> Self {
        Self { dbs_id: None, ipc_id: None, startklasse, brust, lagen, exceptions: None }
    }

    /// Die Kennung beim Deutschen Behindertensportverband.
    #[must_use]
    pub fn dbs_id(mut self, dbs_id: impl Into<String>) -> Self {
        self.dbs_id = Some(dbs_id.into());
        self
    }

    /// Die Kennung beim Internationalen Paralympischen Komitee.
    #[must_use]
    pub fn ipc_id(mut self, ipc_id: impl Into<String>) -> Self {
        self.ipc_id = Some(ipc_id.into());
        self
    }

    /// Ausnahmen der Klassifizierung, durch einzelne Leerzeichen getrennt.
    #[must_use]
    pub fn exceptions(mut self, exceptions: impl Into<String>) -> Self {
        self.exceptions = Some(exceptions.into());
        self
    }
}

/// Ein gemeldeter Einzelstart.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Start")
)]
#[non_exhaustive]
pub struct Start {
    /// Nummer des Wettkampfs.
    pub wettkampf: u16,
    /// Gemeldete Zeit; fehlt bei einer Meldung ohne Zeit.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub meldezeit: Option<Zeit>,
}

impl Start {
    /// Eine Meldung ohne Zeit.
    #[must_use]
    pub fn new(wettkampf: u16) -> Self {
        Self { wettkampf, meldezeit: None }
    }

    /// Die gemeldete Zeit.
    #[must_use]
    pub fn meldezeit(mut self, meldezeit: Zeit) -> Self {
        self.meldezeit = Some(meldezeit);
        self
    }
}

/// Eine gemeldete Staffel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Staffel")
)]
#[non_exhaustive]
pub struct Staffel {
    /// Kennung der Staffel innerhalb dieser Meldung.
    pub id: u32,
    /// `1` für die erste Mannschaft des Vereins, `2` für die zweite.
    pub mannschaft: u32,
    /// Wertungsklasse, in der die Staffel startet.
    pub klasse: Wertungsklasse,
    /// Bezeichnung der Staffel.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub name: Option<String>,
    /// Starts mit ihrer Besetzung.
    #[cfg_attr(feature = "serde", serde(default))]
    pub starts: Vec<Staffelstart>,
}

impl Staffel {
    /// Eine Staffel ohne Starts.
    #[must_use]
    pub fn new(id: u32, mannschaft: u32, klasse: Wertungsklasse) -> Self {
        Self { id, mannschaft, klasse, name: None, starts: Vec::new() }
    }

    /// Die Bezeichnung der Staffel.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Ein Start mit Besetzung.
    #[must_use]
    pub fn start(mut self, start: Staffelstart) -> Self {
        self.starts.push(start);
        self
    }
}

/// Ein gemeldeter Staffelstart.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Staffelstart")
)]
#[non_exhaustive]
pub struct Staffelstart {
    /// Nummer des Wettkampfs.
    pub wettkampf: u16,
    /// Gemeldete Zeit; fehlt bei einer Meldung ohne Zeit.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub meldezeit: Option<Zeit>,
    /// Wer an welcher Stelle schwimmt; leer, wenn es noch nicht feststeht.
    #[cfg_attr(feature = "serde", serde(default))]
    pub besetzung: Vec<Staffelschwimmer>,
}

impl Staffelstart {
    /// Eine Meldung ohne Zeit und ohne Besetzung.
    #[must_use]
    pub fn new(wettkampf: u16) -> Self {
        Self { wettkampf, meldezeit: None, besetzung: Vec::new() }
    }

    /// Die gemeldete Zeit.
    #[must_use]
    pub fn meldezeit(mut self, meldezeit: Zeit) -> Self {
        self.meldezeit = Some(meldezeit);
        self
    }

    /// Die Kennungen der Personen in der Reihenfolge, in der sie schwimmen.
    #[must_use]
    pub fn besetzung(mut self, personen: impl IntoIterator<Item = u32>) -> Self {
        // Mehr als 255 behalten alle dieselbe Stelle, und `write` lehnt sie als doppelt ab.
        self.besetzung = personen
            .into_iter()
            .zip(1_usize..)
            .map(|(person, position)| {
                let position = u8::try_from(position).unwrap_or(u8::MAX);
                Staffelschwimmer { position, person }
            })
            .collect();
        self
    }
}

/// Eine Stelle in der Besetzung einer Staffel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Vereinsmeldeliste.Staffelschwimmer")
)]
#[non_exhaustive]
pub struct Staffelschwimmer {
    /// Stelle in der Staffel, ab 1.
    pub position: u8,
    /// Kennung der Person.
    pub person: u32,
}

impl Staffelschwimmer {
    /// Eine Person an einer Stelle der Staffel.
    #[must_use]
    pub const fn new(position: u8, person: u32) -> Self {
        Self { position, person }
    }
}

/// Nachschlagen in einer [`Vereinsmeldeliste`], siehe [`Vereinsmeldeliste::index`].
#[derive(Debug, Clone)]
pub struct MeldungIndex<'a> {
    wettkaempfe: BTreeMap<u16, &'a Wettkampf>,
    personen: BTreeMap<u32, &'a Person>,
    trainer: BTreeMap<u32, &'a Trainer>,
    starts: BTreeMap<u16, Vec<(&'a Person, &'a Start)>>,
    staffeln: BTreeMap<u16, Vec<(&'a Staffel, &'a Staffelstart)>>,
}

impl Vereinsmeldeliste {
    /// Baut ein Verzeichnis zum Nachschlagen. Bei doppelter Kennung gilt der erste Eintrag.
    #[must_use]
    pub fn index(&self) -> MeldungIndex<'_> {
        let mut index = MeldungIndex {
            wettkaempfe: BTreeMap::new(),
            personen: BTreeMap::new(),
            trainer: BTreeMap::new(),
            starts: BTreeMap::new(),
            staffeln: BTreeMap::new(),
        };
        // Zuerst die Wettkämpfe, die eine Meldung meinen kann.
        for accepts in [true, false] {
            for wettkampf in self.wettkaempfe.iter().filter(|w| w.accepts_entries() == accepts) {
                index.wettkaempfe.entry(wettkampf.nummer).or_insert(wettkampf);
            }
        }
        for trainer in &self.trainer {
            index.trainer.entry(trainer.nummer).or_insert(trainer);
        }
        for person in &self.personen {
            index.personen.entry(person.id).or_insert(person);
            for start in &person.starts {
                index.starts.entry(start.wettkampf).or_default().push((person, start));
            }
        }
        for staffel in &self.staffeln {
            for start in &staffel.starts {
                index.staffeln.entry(start.wettkampf).or_default().push((staffel, start));
            }
        }
        index
    }
}

impl<'a> MeldungIndex<'a> {
    /// Der Wettkampf, den ein Start mit dieser Nummer meint: Tragen ein Vorlauf und sein Finale
    /// dieselbe Nummer, ist es der Vorlauf.
    #[must_use]
    pub fn wettkampf(&self, nummer: u16) -> Option<&'a Wettkampf> {
        self.wettkaempfe.get(&nummer).copied()
    }

    /// Die Person zu ihrer Kennung.
    #[must_use]
    pub fn person(&self, id: u32) -> Option<&'a Person> {
        self.personen.get(&id).copied()
    }

    /// Die Trainerin oder der Trainer zur Nummer.
    #[must_use]
    pub fn trainer(&self, nummer: u32) -> Option<&'a Trainer> {
        self.trainer.get(&nummer).copied()
    }

    /// Alle Einzelstarts eines Wettkampfs.
    #[must_use]
    pub fn starts(&self, wettkampf: u16) -> &[(&'a Person, &'a Start)] {
        self.starts.get(&wettkampf).map_or(&[], Vec::as_slice)
    }

    /// Alle Staffelstarts eines Wettkampfs.
    #[must_use]
    pub fn staffeln(&self, wettkampf: u16) -> &[(&'a Staffel, &'a Staffelstart)] {
        self.staffeln.get(&wettkampf).map_or(&[], Vec::as_slice)
    }
}
