//! Modell der Wettkampfdefinitionsliste, der Ausschreibung einer Veranstaltung.

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use super::{
    Ausrichter, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Vereinsmeldeliste, Wertung,
    WettkampfKey, moved, positions, vereinsmeldeliste,
};
use crate::diagnostic::Loss;
use crate::document::trim;
use crate::schema::Version;
use crate::schema::codes::{
    Ausuebung, Bestenliste, Geschlecht, Meldegeldtyp, Nachweisbahn, Technik, Wettkampfart,
};
use crate::value::{Betrag, Datum, Strecke, Uhrzeit, Wertungsklasse, Zeit};

/// Unterscheidet die Modelle in JSON; es gibt nur einen Wert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
enum Kennung {
    Wettkampfdefinitionsliste,
}

/// Ausschreibung einer Veranstaltung: Termine, Wettkämpfe, Wertungen und Meldegelder.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Wettkampfdefinitionsliste {
    /// Die Listenart der Norm.
    #[cfg_attr(feature = "tooling", ts(inline))]
    listenart: Kennung,
    /// Software, die die Datei geschrieben hat.
    pub erzeuger: Erzeuger,
    /// Eckdaten der Veranstaltung.
    pub veranstaltung: Veranstaltung,
    /// Schwimmhalle; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub schwimmhalle: Option<Schwimmhalle>,
    /// Wo die Ausschreibung im Netz steht. Freier Text: Manche Dateien nennen nur
    /// `www.example.org`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ausschreibung_im_netz: Option<String>,
    /// Name des Veranstalters.
    pub veranstalter: String,
    /// Ausrichter; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ausrichter: Option<Ausrichter>,
    /// Wohin die Meldungen gehen; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub meldeadresse: Option<Kontakt>,
    /// Ende der Meldefrist; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub meldeschluss: Option<Meldeschluss>,
    /// Konto für die Meldegelder. Schließt `lastschrift` aus.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bankverbindung: Option<Bankverbindung>,
    /// Ob die Meldegelder ausschließlich per Lastschrift eingezogen werden; ab DSV8.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub lastschrift: Option<bool>,
    /// Hinweise, für die es kein eigenes Feld gibt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub besonderes: Option<String>,
    /// Wann und wo Pflichtzeiten erreicht sein müssen.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub nachweis: Option<Nachweis>,
    /// Abschnitte der Veranstaltung.
    #[cfg_attr(feature = "serde", serde(default))]
    pub abschnitte: Vec<Abschnitt>,
    /// Wettkämpfe mit ihren Wertungen und Pflichtzeiten.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wettkaempfe: Vec<Wettkampf>,
    /// Was eine Meldung kostet.
    #[cfg_attr(feature = "serde", serde(default))]
    pub meldegelder: Vec<Meldegeld>,
    /// Angaben der gelesenen Datei, die im Modell fehlen.
    #[cfg_attr(feature = "serde", serde(default))]
    pub losses: Vec<Loss>,
}

impl Wettkampfdefinitionsliste {
    /// Eine Ausschreibung ohne Abschnitte, Wettkämpfe und Meldegelder.
    #[must_use]
    pub fn new(
        erzeuger: Erzeuger,
        veranstaltung: Veranstaltung,
        veranstalter: impl Into<String>,
    ) -> Self {
        Self {
            listenart: Kennung::Wettkampfdefinitionsliste,
            erzeuger,
            veranstaltung,
            schwimmhalle: None,
            ausschreibung_im_netz: None,
            veranstalter: veranstalter.into(),
            ausrichter: None,
            meldeadresse: None,
            meldeschluss: None,
            bankverbindung: None,
            lastschrift: None,
            besonderes: None,
            nachweis: None,
            abschnitte: Vec::new(),
            wettkaempfe: Vec::new(),
            meldegelder: Vec::new(),
            losses: Vec::new(),
        }
    }
}

/// Die Schwimmhalle mit ihrer Anschrift.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Schwimmhalle")
)]
#[non_exhaustive]
pub struct Schwimmhalle {
    /// Name der Schwimmhalle.
    pub name: String,
    /// Ort.
    pub ort: String,
    /// Land als dreistelliges Nationenkürzel.
    pub land: String,
    /// Straße und Hausnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub strasse: Option<String>,
    /// Postleitzahl, mit führenden Nullen.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub plz: Option<String>,
    /// Telefonnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub telefon: Option<String>,
    /// Faxnummer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub fax: Option<String>,
    /// E-Mail-Adresse.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub email: Option<String>,
}

impl Schwimmhalle {
    /// Name, Ort und Land sind Pflicht.
    #[must_use]
    pub fn new(name: impl Into<String>, ort: impl Into<String>, land: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ort: ort.into(),
            land: land.into(),
            strasse: None,
            plz: None,
            telefon: None,
            fax: None,
            email: None,
        }
    }
}

/// Ende der Meldefrist.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Meldeschluss")
)]
#[non_exhaustive]
pub struct Meldeschluss {
    /// Letzter Tag; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub datum: Option<Datum>,
    /// Uhrzeit an diesem Tag; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub uhrzeit: Option<Uhrzeit>,
}

impl Meldeschluss {
    /// Tag und Uhrzeit.
    #[must_use]
    pub const fn new(datum: Datum, uhrzeit: Uhrzeit) -> Self {
        Self { datum: Some(datum), uhrzeit: Some(uhrzeit) }
    }
}

/// Konto für die Meldegelder.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Bankverbindung")
)]
#[non_exhaustive]
pub struct Bankverbindung {
    /// IBAN.
    pub iban: String,
    /// Name der Bank.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bank: Option<String>,
    /// BIC.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bic: Option<String>,
    /// Wem das Konto gehört. Erst ab DSV8, dort Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kontoinhaber: Option<String>,
}

impl Bankverbindung {
    /// Nur die IBAN ist in jeder Version Pflicht.
    #[must_use]
    pub fn new(iban: impl Into<String>) -> Self {
        Self { iban: iban.into(), bank: None, bic: None, kontoinhaber: None }
    }
}

/// Wann und auf welcher Bahn eine Pflichtzeit erreicht sein muss.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Nachweis")
)]
#[non_exhaustive]
pub struct Nachweis {
    /// Erster Tag; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub von: Option<Datum>,
    /// Letzter Tag.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bis: Option<Datum>,
    /// Bahnlänge, auf der Zeiten zählen.
    pub bahnlaenge: Nachweisbahn,
}

impl Nachweis {
    /// Zeiten ab diesem Tag auf dieser Bahn.
    #[must_use]
    pub const fn new(von: Option<Datum>, bahnlaenge: Nachweisbahn) -> Self {
        Self { von, bis: None, bahnlaenge }
    }
}

/// Ein Abschnitt der Veranstaltung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Abschnitt")
)]
#[non_exhaustive]
pub struct Abschnitt {
    /// Nummer des Abschnitts.
    pub nummer: u8,
    /// Tag; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub datum: Option<Datum>,
    /// Einlass.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub einlass: Option<Uhrzeit>,
    /// Beginn der Kampfrichtersitzung.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kampfrichtersitzung: Option<Uhrzeit>,
    /// Beginn; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub anfangszeit: Option<Uhrzeit>,
    /// Ob die drei Uhrzeiten den Abstand zum vorherigen Abschnitt angeben.
    pub relativ: bool,
}

impl Abschnitt {
    /// Ein Abschnitt mit Tag und Beginn.
    #[must_use]
    pub const fn new(
        nummer: u8,
        datum: Option<Datum>,
        anfangszeit: Option<Uhrzeit>,
        relativ: bool,
    ) -> Self {
        Self { nummer, datum, einlass: None, kampfrichtersitzung: None, anfangszeit, relativ }
    }
}

/// Ein Wettkampf mit seinen Wertungen und Pflichtzeiten.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Wettkampf")
)]
#[non_exhaustive]
pub struct Wettkampf {
    /// Nummer des Wettkampfs.
    pub nummer: u16,
    /// Art des Wettkampfs.
    pub art: Wettkampfart,
    /// Nummer des Abschnitts.
    pub abschnitt: u8,
    /// Strecke, bei Staffeln mit der Zahl der Teilnehmenden.
    pub strecke: Strecke,
    /// Schwimmart.
    pub technik: Technik,
    /// Welcher Teil der Schwimmart geschwommen wird.
    pub ausuebung: Ausuebung,
    /// Wer startet.
    pub geschlecht: Geschlecht,
    /// Zuordnung für die Bestenlisten.
    pub bestenliste: Bestenliste,
    /// Lauf, über den man sich qualifiziert.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub qualifikation: Option<Qualifikation>,
    /// Kommentar in derselben Zeile der Datei, ohne die Klammern `(*` und `*)`. Die Norm hat kein
    /// Feld für den Namen einer Sonderform; Programme schreiben ihn hierher. Geschrieben wird er
    /// nur, wenn er dasteht; ein Semikolon und die Klammern selbst darf er nicht enthalten.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kommentar: Option<String>,
    /// Wertungen dieses Wettkampfs.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wertungen: Vec<Wertung>,
    /// Zeiten, die für einen Start nachzuweisen sind.
    #[cfg_attr(feature = "serde", serde(default))]
    pub pflichtzeiten: Vec<Pflichtzeit>,
}

impl Wettkampf {
    /// Ein Wettkampf über die ganze Lage, ohne Wertungen und Pflichtzeiten. Alles andere ist
    /// anzugeben: Ein stiller Vorgabewert, etwa für die Bestenliste, wäre eine gültige
    /// Falschangabe.
    #[must_use]
    pub const fn new(
        nummer: u16,
        art: Wettkampfart,
        abschnitt: u8,
        strecke: Strecke,
        technik: Technik,
        geschlecht: Geschlecht,
        bestenliste: Bestenliste,
    ) -> Self {
        Self {
            nummer,
            art,
            abschnitt,
            strecke,
            technik,
            ausuebung: Ausuebung::GanzeLage,
            geschlecht,
            bestenliste,
            qualifikation: None,
            kommentar: None,
            wertungen: Vec::new(),
            pflichtzeiten: Vec::new(),
        }
    }

    /// Nummer und Art; erst beides zusammen ist eindeutig.
    #[must_use]
    pub fn key(&self) -> WettkampfKey {
        WettkampfKey { nummer: self.nummer, art: self.art.clone() }
    }
}

/// Eine Zeit, die für einen Start nachzuweisen ist.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Pflichtzeit")
)]
#[non_exhaustive]
pub struct Pflichtzeit {
    /// Für wen sie gilt.
    pub klasse: Wertungsklasse,
    /// Die nachzuweisende Zeit.
    pub zeit: Zeit,
    /// Geschlecht, falls ein gemischter Wettkampf je Geschlecht andere Zeiten verlangt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub geschlecht: Option<Geschlecht>,
}

impl Pflichtzeit {
    /// Eine Pflichtzeit für alle Geschlechter des Wettkampfs.
    #[must_use]
    pub const fn new(klasse: Wertungsklasse, zeit: Zeit) -> Self {
        Self { klasse, zeit, geschlecht: None }
    }
}

/// Ein Posten der Meldegelder.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Wettkampfdefinitionsliste.Meldegeld")
)]
#[non_exhaustive]
pub struct Meldegeld {
    /// Wofür der Betrag erhoben wird.
    pub art: Meldegeldtyp,
    /// Der Betrag.
    pub betrag: Betrag,
    /// Nummer des Wettkampfs; Pflicht beim Wettkampfmeldegeld.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub wettkampf: Option<u16>,
}

impl Meldegeld {
    /// Ein Betrag, der nicht an einem bestimmten Wettkampf hängt.
    #[must_use]
    pub const fn new(art: Meldegeldtyp, betrag: Betrag) -> Self {
        Self { art, betrag, wettkampf: None }
    }

    /// Der Betrag für einen bestimmten Wettkampf; er geht den übrigen vor.
    #[must_use]
    pub const fn fuer_wettkampf(nummer: u16, betrag: Betrag) -> Self {
        Self { art: Meldegeldtyp::Wettkampfmeldegeld, betrag, wettkampf: Some(nummer) }
    }
}

impl Wettkampfdefinitionsliste {
    /// Eine leere Meldung zu dieser Ausschreibung, mit Veranstaltung, Abschnitten und allen
    /// Wettkämpfen, zu denen man meldet: Vorläufen und Entscheidungen. Ein Wettkampf mit
    /// unbekannter Art kommt mit, und `write` nennt ihn, bis die Art feststeht.
    ///
    /// War beim Lesen der Ausschreibung davon etwas verloren gegangen, steht es auch in den
    /// `losses` der Meldung, und `write` lehnt sie ab. Was nur ein Finale oder einen anderen
    /// Lauf betrifft, zu dem niemand meldet, zählt nicht dazu.
    #[must_use]
    pub fn neue_meldung(
        &self,
        erzeuger: Erzeuger,
        verein: vereinsmeldeliste::Verein,
        ansprechpartner: Kontakt,
    ) -> Vereinsmeldeliste {
        let veranstaltung = self.veranstaltung.clone();
        let mut meldung = Vereinsmeldeliste::new(erzeuger, veranstaltung, verein, ansprechpartner);
        meldung.abschnitte = self
            .abschnitte
            .iter()
            .map(|abschnitt| vereinsmeldeliste::Abschnitt {
                nummer: abschnitt.nummer,
                datum: abschnitt.datum,
                anfangszeit: abschnitt.anfangszeit,
                relativ: abschnitt.relativ,
            })
            .collect();
        meldung.wettkaempfe = self
            .wettkaempfe
            .iter()
            .filter(|wettkampf| nimmt_meldungen(&wettkampf.art))
            .map(|wettkampf| vereinsmeldeliste::Wettkampf {
                nummer: wettkampf.nummer,
                art: wettkampf.art.clone(),
                abschnitt: wettkampf.abschnitt,
                strecke: wettkampf.strecke,
                technik: wettkampf.technik.clone(),
                ausuebung: wettkampf.ausuebung.clone(),
                geschlecht: wettkampf.geschlecht.clone(),
                // Auf einen Zwischenlauf ließe sich hier nicht verweisen.
                qualifikation: wettkampf
                    .qualifikation
                    .clone()
                    .filter(|lauf| lauf.art.as_ref().is_none_or(nimmt_meldungen)),
                // Der Veranstalter hat ihn selbst geschrieben.
                kommentar: None,
            })
            .collect();
        let positions = positions(self.wettkaempfe.iter().map(|w| nimmt_meldungen(&w.art)));
        meldung.losses = self
            .losses
            .iter()
            .filter(|loss| betrifft_meldung(loss))
            .filter_map(|loss| moved(loss.clone(), "wettkaempfe", &positions))
            .collect();
        meldung
    }
}

/// Ob man zu einem Wettkampf dieser Art melden kann. Bei einer unbekannten Art ist das offen; er
/// darf deshalb nicht still fehlen.
const fn nimmt_meldungen(art: &Wettkampfart) -> bool {
    matches!(art, Wettkampfart::Vorlauf | Wettkampfart::Entscheidung | Wettkampfart::Unbekannt(_))
}

/// Ob ein Verlust in einem Teil liegt, den eine Meldung übernimmt.
fn betrifft_meldung(loss: &Loss) -> bool {
    // Eine ganze Zeile hat keinen Platz im Modell; ihre Art steht im Rohtext.
    let art = || {
        let (_, fields) = loss.value.split_once(':')?;
        let code = trim(fields.split(';').nth(1)?);
        Some(Wettkampfart::from_code(&code.to_ascii_uppercase(), Version::Dsv8))
    };
    if loss.element == "WETTKAMPF" && loss.path.is_none() && loss.field.is_none() {
        return art().is_none_or(|art| nimmt_meldungen(&art));
    }
    match loss.element.as_str() {
        "VERANSTALTUNG" | "ABSCHNITT" | "WETTKAMPF" => !matches!(
            loss.field.as_deref(),
            Some("einlass" | "kampfrichtersitzung" | "zuordnungBestenliste")
        ),
        // Der Sammeleintrag sagt nicht, was alles fehlt.
        _ => loss.further.is_some(),
    }
}

/// Nachschlagen in einer [`Wettkampfdefinitionsliste`].
#[derive(Debug, Clone)]
pub struct DefinitionsIndex<'a> {
    wettkaempfe: BTreeMap<WettkampfKey, &'a Wettkampf>,
    wertungen: BTreeMap<u32, (&'a Wettkampf, &'a Wertung)>,
    abschnitte: BTreeMap<u8, &'a Abschnitt>,
    je_abschnitt: BTreeMap<u8, Vec<&'a Wettkampf>>,
}

impl Wettkampfdefinitionsliste {
    /// Baut ein Verzeichnis zum Nachschlagen. Bei doppelter Kennung gilt der erste Eintrag.
    #[must_use]
    pub fn index(&self) -> DefinitionsIndex<'_> {
        let mut index = DefinitionsIndex {
            wettkaempfe: BTreeMap::new(),
            wertungen: BTreeMap::new(),
            abschnitte: BTreeMap::new(),
            je_abschnitt: BTreeMap::new(),
        };
        for abschnitt in &self.abschnitte {
            index.abschnitte.entry(abschnitt.nummer).or_insert(abschnitt);
        }
        for wettkampf in &self.wettkaempfe {
            index.wettkaempfe.entry(wettkampf.key()).or_insert(wettkampf);
            index.je_abschnitt.entry(wettkampf.abschnitt).or_default().push(wettkampf);
            for wertung in &wettkampf.wertungen {
                index.wertungen.entry(wertung.id).or_insert((wettkampf, wertung));
            }
        }
        index
    }
}

impl<'a> DefinitionsIndex<'a> {
    /// Der Wettkampf zu Nummer und Art.
    #[must_use]
    pub fn wettkampf(&self, key: &WettkampfKey) -> Option<&'a Wettkampf> {
        self.wettkaempfe.get(key).copied()
    }

    /// Die Wertung zu ihrer Kennung, mit ihrem Wettkampf.
    #[must_use]
    pub fn wertung(&self, id: u32) -> Option<(&'a Wettkampf, &'a Wertung)> {
        self.wertungen.get(&id).copied()
    }

    /// Der Abschnitt zu seiner Nummer.
    #[must_use]
    pub fn abschnitt(&self, nummer: u8) -> Option<&'a Abschnitt> {
        self.abschnitte.get(&nummer).copied()
    }

    /// Alle Wettkämpfe eines Abschnitts in ihrer Reihenfolge.
    #[must_use]
    pub fn wettkaempfe(&self, abschnitt: u8) -> &[&'a Wettkampf] {
        self.je_abschnitt.get(&abschnitt).map_or(&[], Vec::as_slice)
    }
}
