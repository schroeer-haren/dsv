//! Modell der beiden Ergebnislisten.
//!
//! Protokoll und Vereinsergebnisliste enthalten dieselben Wettkämpfe, Personen und Starts,
//! nur anders auf Zeilen verteilt. Für beide gibt es deshalb ein Modell; `listenart` sagt,
//! welche Datei es ist.

use alloc::{
    borrow::ToOwned,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{
    Ausrichter, Erzeuger, Qualifikation, Veranstaltung, Wertung, WettkampfKey, moved, positions,
};
use crate::diagnostic::{Diagnostic, DiagnosticCode, Loss, MAX_VALUE, Severity, shorten};
use crate::schema::Listenart;
use crate::schema::codes::{
    Ausuebung, Bestenliste, Enm, Geschlecht, Kampfrichterposition, Nichtwertung, Technik,
    Wettkampfart,
};
use crate::value::{Datum, Kennzahl, Strecke, Uhrzeit, Wertungsklasse, Zeit};

/// Welche der beiden Ergebnisdateien ein Modell beschreibt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
pub enum Ergebnisart {
    /// Protokoll mit den Ergebnissen aller Vereine.
    Wettkampfergebnisliste,
    /// Ergebnisse eines Vereins.
    Vereinsergebnisliste,
}

impl Ergebnisart {
    /// Die Listenart der Norm.
    #[must_use]
    pub const fn listenart(self) -> Listenart {
        match self {
            Self::Wettkampfergebnisliste => Listenart::Wettkampfergebnisliste,
            Self::Vereinsergebnisliste => Listenart::Vereinsergebnisliste,
        }
    }
}

/// Ergebnisse einer Veranstaltung: ein Protokoll oder die Ergebnisse eines Vereins.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Ergebnisliste {
    /// Welche der beiden Dateien es ist.
    pub listenart: Ergebnisart,
    /// Software, die die Datei geschrieben hat.
    pub erzeuger: Erzeuger,
    /// Eckdaten der Veranstaltung.
    pub veranstaltung: Veranstaltung,
    /// Name des Veranstalters.
    pub veranstalter: String,
    /// Ausrichter; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub ausrichter: Option<Ausrichter>,
    /// Abschnitte der Veranstaltung.
    #[cfg_attr(feature = "serde", serde(default))]
    pub abschnitte: Vec<Abschnitt>,
    /// Kampfgericht je Abschnitt.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kampfgericht: Vec<Kampfrichter>,
    /// Wettkämpfe mit ihren Wertungen.
    #[cfg_attr(feature = "serde", serde(default))]
    pub wettkaempfe: Vec<Wettkampf>,
    /// Teilnehmende Vereine; in der Vereinsergebnisliste genau einer.
    #[cfg_attr(feature = "serde", serde(default))]
    pub vereine: Vec<Verein>,
    /// Personen mit ihren Einzelstarts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub personen: Vec<Person>,
    /// Staffeln mit ihren Starts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub staffeln: Vec<Staffel>,
    /// Angaben der gelesenen Datei, die im Modell fehlen.
    #[cfg_attr(feature = "serde", serde(default))]
    pub losses: Vec<Loss>,
}

impl Ergebnisliste {
    /// Eine Liste ohne Abschnitte, Wettkämpfe und Ergebnisse.
    #[must_use]
    pub fn new(
        listenart: Ergebnisart,
        erzeuger: Erzeuger,
        veranstaltung: Veranstaltung,
        veranstalter: impl Into<String>,
    ) -> Self {
        Self {
            listenart,
            erzeuger,
            veranstaltung,
            veranstalter: veranstalter.into(),
            ausrichter: None,
            abschnitte: Vec::new(),
            kampfgericht: Vec::new(),
            wettkaempfe: Vec::new(),
            vereine: Vec::new(),
            personen: Vec::new(),
            staffeln: Vec::new(),
            losses: Vec::new(),
        }
    }
}

impl Ergebnisliste {
    /// Die Vereinsergebnisliste eines Vereins: seine Personen und Staffeln mit allen Starts,
    /// dazu Abschnitte, Kampfgericht, Wettkämpfe und Wertungen vollständig. `None`, wenn kein
    /// Verein der Liste diese Kennzahl hat.
    ///
    /// - Es zählt der Verein, den die Datei beim Ergebnis nennt, nach seiner Kennzahl. Fehlt sie
    ///   dort, zählt der Name.
    /// - Eine Startgemeinschaft ist ein eigener Verein mit eigener Kennzahl. Ihre Starts gehören
    ///   nur ihr, nicht den Vereinen dahinter: Welche das sind, steht nicht in der Datei.
    /// - Eine Staffel bekommt die Klasse ihrer Wertungen, wenn alle dieselbe haben. Sonst bleibt
    ///   `klasse` leer, und `write` verlangt sie.
    /// - Tragen mehrere Staffeln dieselbe Kennung, was nur im Protokoll geht, bekommen die
    ///   späteren eine freie.
    ///
    /// `losses` kommen mit, außer sie betreffen erkennbar nur einen anderen Verein.
    ///
    /// **Teilen sich mehrere Vereine eine Kennzahl**, was in echten Protokollen vorkommt, wählt
    /// `name` einen davon, so geschrieben wie unter `vereine`. Ohne `name` kommen alle zusammen, mit
    /// der Warnung `ambiguous-reference`. Ein Ergebnis, dessen Vereinsname zu keinem von ihnen
    /// passt, fehlt in der Auswahl nach Namen, mit der Warnung `unknown-verein`.
    #[must_use]
    pub fn fuer_verein(&self, kennzahl: Kennzahl, name: Option<&str>) -> Option<Vereinsauszug> {
        // „0“ heißt „keine Kennzahl“ und bezeichnet niemanden.
        let kennzahl = Some(kennzahl).filter(|kennzahl| kennzahl.is_some())?;
        let gleiche = || self.vereine.iter().filter(|verein| verein.kennzahl == Some(kennzahl));
        let verein = gleiche().find(|verein| name.is_none_or(|name| verein.name == name))?;
        let geteilt = gleiche().any(|other| other.name != verein.name);
        // Die Vereinsliste nennt den Verein nur einmal; eine abweichende Schreibweise am Ergebnis
        // hat dort keinen Platz.
        let bezug = Vereinsbezug::new(verein.name.as_str(), verein.kennzahl);
        let gehoert_dazu = |other: &Vereinsbezug| {
            let nummer = other.kennzahl.filter(|nummer| nummer.is_some());
            let nach_namen = nummer.is_none() || (geteilt && name.is_some());
            nummer.is_none_or(|nummer| nummer == kennzahl)
                && (!nach_namen || other.name == verein.name)
        };
        let personen = self.personen.iter().filter(|person| gehoert_dazu(&person.verein));
        let staffeln = self.staffeln.iter().filter(|staffel| gehoert_dazu(&staffel.verein));

        let mut klassen = BTreeMap::new();
        for wertung in self.wettkaempfe.iter().flat_map(|wettkampf| &wettkampf.wertungen) {
            klassen.entry(wertung.id).or_insert(&wertung.klasse);
        }
        let mut staffeln: Vec<_> = staffeln
            .map(|staffel| Staffel {
                verein: bezug.clone(),
                klasse: staffel.klasse.clone().or_else(|| klasse_der_starts(staffel, &klassen)),
                ..staffel.clone()
            })
            .collect();
        eigene_kennungen(&mut staffeln);

        let gewaehlt = |other: &Verein| core::ptr::eq(other, verein);
        let lists = [
            ("vereine", positions(self.vereine.iter().map(gewaehlt))),
            ("personen", positions(self.personen.iter().map(|p| gehoert_dazu(&p.verein)))),
            ("staffeln", positions(self.staffeln.iter().map(|s| gehoert_dazu(&s.verein)))),
        ];
        let losses = self.losses.iter().filter_map(|loss| {
            lists
                .iter()
                .try_fold(loss.clone(), |loss, (list, positions)| moved(loss, list, positions))
        });
        let losses = losses.collect();
        let liste = Self {
            listenart: Ergebnisart::Vereinsergebnisliste,
            erzeuger: self.erzeuger.clone(),
            veranstaltung: self.veranstaltung.clone(),
            veranstalter: self.veranstalter.clone(),
            ausrichter: self.ausrichter.clone(),
            abschnitte: self.abschnitte.clone(),
            kampfgericht: self.kampfgericht.clone(),
            wettkaempfe: self.wettkaempfe.clone(),
            vereine: Vec::from([verein.clone()]),
            personen: personen
                .map(|person| Person { verein: bezug.clone(), ..person.clone() })
                .collect(),
            staffeln,
            losses,
        };
        let diagnostics =
            if geteilt { self.geteilte_kennzahl(kennzahl, name.is_some()) } else { Vec::new() };
        Some(Vereinsauszug { liste, diagnostics })
    }

    /// Was bei einer Kennzahl unklar bleibt, die mehrere Vereine tragen.
    fn geteilte_kennzahl(&self, kennzahl: Kennzahl, nach_namen: bool) -> Vec<Diagnostic> {
        let mut namen: Vec<&str> = Vec::new();
        let mut zweiter = 0;
        for (index, verein) in self.vereine.iter().enumerate() {
            if verein.kennzahl == Some(kennzahl) && !namen.contains(&verein.name.as_str()) {
                namen.push(&verein.name);
                if namen.len() == 2 {
                    zweiter = index;
                }
            }
        }
        let warning = |code, path, element: &str, field: &str, value: &str, expected| Diagnostic {
            code,
            severity: Severity::Warning,
            data_lost: false,
            line: None,
            path: Some(path),
            element: Some(element.to_owned()),
            field: Some(field.to_owned()),
            value: Some(shorten(value, MAX_VALUE).into_owned()),
            expected,
        };
        if !nach_namen {
            return Vec::from([warning(
                DiagnosticCode::AmbiguousReference,
                format!("vereine[{zweiter}].kennzahl"),
                "VEREIN",
                "vereinskennzahl",
                &kennzahl.to_string(),
                Some(namen.join(" | ")),
            )]);
        }
        let personen = self.personen.iter().map(|person| &person.verein).enumerate();
        let staffeln = self.staffeln.iter().map(|staffel| &staffel.verein).enumerate();
        personen
            .map(|(index, verein)| ("personen", "PNERGEBNIS", index, verein))
            .chain(staffeln.map(|(index, verein)| ("staffeln", "STERGEBNIS", index, verein)))
            .filter_map(|(list, element, index, verein)| {
                let name = verein.name.as_str();
                // Jede Schreibweise einmal.
                if verein.kennzahl != Some(kennzahl) || namen.contains(&name) {
                    return None;
                }
                namen.push(name);
                let path = format!("{list}[{index}].verein.name");
                let code = DiagnosticCode::UnknownVerein;
                Some(warning(code, path, element, "verein", name, None))
            })
            .collect()
    }
}

/// Was [`Ergebnisliste::fuer_verein`] liefert.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Vereinsauszug {
    /// Die Vereinsergebnisliste.
    pub liste: Ergebnisliste,
    /// Warnungen, wenn sich mehrere Vereine die Kennzahl teilen.
    pub diagnostics: Vec<Diagnostic>,
}

/// Die Klasse, in der eine Staffel überall gewertet wurde.
fn klasse_der_starts(
    staffel: &Staffel,
    klassen: &BTreeMap<u32, &Wertungsklasse>,
) -> Option<Wertungsklasse> {
    let mut found = staffel
        .starts
        .iter()
        .flat_map(|start| &start.platzierungen)
        .map(|platzierung| klassen.get(&platzierung.wertung).copied());
    let first = found.next()??;
    found.all(|klasse| klasse == Some(first)).then(|| first.clone())
}

/// Gibt Staffeln, deren Kennung schon eine frühere trägt, die nächste freie.
fn eigene_kennungen(staffeln: &mut [Staffel]) {
    let mut used: BTreeSet<_> = staffeln.iter().map(|staffel| staffel.id).collect();
    let mut seen = BTreeSet::new();
    let mut free = (1..=u32::MAX).filter(|id| used.insert(*id));
    for staffel in staffeln {
        if !seen.insert(staffel.id)
            && let Some(id) = free.next()
        {
            staffel.id = id;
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
    ts(optional_fields, rename = "Ergebnisliste.Abschnitt")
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
    /// Ein Abschnitt mit Tag und Beginn.
    #[must_use]
    pub fn new(
        nummer: u8,
        datum: Option<Datum>,
        anfangszeit: Option<Uhrzeit>,
        relativ: bool,
    ) -> Self {
        Self { nummer, datum, anfangszeit, relativ }
    }
}

/// Ein Einsatz im Kampfgericht.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Kampfrichter")
)]
#[non_exhaustive]
pub struct Kampfrichter {
    /// Nummer des Abschnitts.
    pub abschnitt: u8,
    /// Aufgabe im Kampfgericht.
    pub position: Kampfrichterposition,
    /// Nachname, Vorname.
    pub name: String,
    /// Verein der Person.
    pub verein: String,
}

impl Kampfrichter {
    /// Ein Einsatz in einem Abschnitt.
    #[must_use]
    pub fn new(
        abschnitt: u8,
        position: Kampfrichterposition,
        name: impl Into<String>,
        verein: impl Into<String>,
    ) -> Self {
        Self { abschnitt, position, name: name.into(), verein: verein.into() }
    }
}

/// Ein Wettkampf mit seinen Wertungen.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Wettkampf")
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
}

impl Wettkampf {
    /// Ein Wettkampf über die ganze Lage, ohne Wertungen. Alles andere ist anzugeben: Ein
    /// stiller Vorgabewert, etwa für die Bestenliste, wäre eine gültige Falschangabe.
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
        }
    }

    /// Nummer und Art, wie Starts darauf verweisen.
    #[must_use]
    pub fn key(&self) -> WettkampfKey {
        WettkampfKey { nummer: self.nummer, art: self.art.clone() }
    }
}

/// Ein teilnehmender Verein.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Verein")
)]
#[non_exhaustive]
pub struct Verein {
    /// Name des Vereins.
    pub name: String,
    /// Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kennzahl: Option<Kennzahl>,
    /// Kennzahl des Landesschwimmverbands; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub landesverband: Option<u16>,
    /// Nationenkürzel.
    pub nation: String,
}

impl Verein {
    /// Ein Verein mit allen Angaben.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        kennzahl: Option<Kennzahl>,
        landesverband: Option<u16>,
        nation: impl Into<String>,
    ) -> Self {
        Self { name: name.into(), kennzahl, landesverband, nation: nation.into() }
    }
}

/// Für welchen Verein eine Person oder Staffel startet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Vereinsbezug")
)]
#[non_exhaustive]
pub struct Vereinsbezug {
    /// Name des Vereins.
    pub name: String,
    /// Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub kennzahl: Option<Kennzahl>,
}

impl Vereinsbezug {
    /// Verweis auf einen Verein.
    #[must_use]
    pub fn new(name: impl Into<String>, kennzahl: Option<Kennzahl>) -> Self {
        Self { name: name.into(), kennzahl }
    }
}

/// Eine Person mit ihren Einzelstarts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Person")
)]
#[non_exhaustive]
pub struct Person {
    /// Kennung innerhalb der Veranstaltung.
    pub id: u32,
    /// Nachname, Vorname.
    pub name: String,
    /// DSV-ID; fehlt, wenn die Datei die vorgeschriebene `0` nennt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub dsv_id: Option<u32>,
    /// Geschlecht.
    pub geschlecht: Geschlecht,
    /// Geburtsjahrgang; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub jahrgang: Option<u16>,
    /// Altersklasse, vor allem bei Masters.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub altersklasse: Option<u16>,
    /// Staatsangehörigkeiten als Nationenkürzel, höchstens drei.
    #[cfg_attr(feature = "serde", serde(default))]
    pub nationen: Vec<String>,
    /// Verein der Person.
    pub verein: Vereinsbezug,
    /// Einzelstarts; darf in der Vereinsergebnisliste leer sein.
    #[cfg_attr(feature = "serde", serde(default))]
    pub starts: Vec<Start>,
}

impl Person {
    /// Eine Person ohne Starts.
    #[must_use]
    pub fn new(
        id: u32,
        name: impl Into<String>,
        geschlecht: Geschlecht,
        jahrgang: Option<u16>,
        verein: Vereinsbezug,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            dsv_id: None,
            geschlecht,
            jahrgang,
            altersklasse: None,
            nationen: Vec::new(),
            verein,
            starts: Vec::new(),
        }
    }
}

/// Ein Einzelstart mit seinem Ergebnis.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Start")
)]
#[non_exhaustive]
pub struct Start {
    /// Der geschwommene Wettkampf.
    pub wettkampf: WettkampfKey,
    /// Endzeit; fehlt, wenn die Datei keine nennt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub endzeit: Option<Zeit>,
    /// Grund, aus dem das Ergebnis nicht zählt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub nichtwertung: Option<Nichtwertung>,
    /// Erläuterung zur Disqualifikation.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bemerkung: Option<String>,
    /// Platz je Wertung; zum Schreiben mindestens einer.
    #[cfg_attr(feature = "serde", serde(default))]
    pub platzierungen: Vec<Platzierung>,
    /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub enm: Option<Enm>,
    /// Zwischenzeiten in der Reihenfolge der Datei.
    #[cfg_attr(feature = "serde", serde(default))]
    pub zwischenzeiten: Vec<Zwischenzeit>,
    /// Reaktionszeit am Start.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub reaktion: Option<Reaktion>,
}

impl Start {
    /// Ein gewerteter Start.
    #[must_use]
    pub fn new(
        wettkampf: WettkampfKey,
        endzeit: Option<Zeit>,
        platzierungen: Vec<Platzierung>,
    ) -> Self {
        Self {
            wettkampf,
            endzeit,
            nichtwertung: None,
            bemerkung: None,
            platzierungen,
            enm: None,
            zwischenzeiten: Vec::new(),
            reaktion: None,
        }
    }
}

/// Platz in einer Wertung.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Platzierung")
)]
#[non_exhaustive]
pub struct Platzierung {
    /// Kennung der Wertung.
    pub wertung: u32,
    /// Platz; fehlt, wenn das Ergebnis nicht zählt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub platz: Option<u32>,
}

impl Platzierung {
    /// Ein Platz in einer Wertung.
    #[must_use]
    pub fn new(wertung: u32, platz: Option<u32>) -> Self {
        Self { wertung, platz }
    }
}

/// Eine Zwischenzeit.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Zwischenzeit")
)]
#[non_exhaustive]
pub struct Zwischenzeit {
    /// Zurückgelegte Strecke in Metern.
    pub meter: u32,
    /// Zeit seit dem Start.
    pub zeit: Zeit,
}

impl Zwischenzeit {
    /// Eine Zwischenzeit.
    #[must_use]
    pub fn new(meter: u32, zeit: Zeit) -> Self {
        Self { meter, zeit }
    }
}

/// Reaktionszeit am Start.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Reaktion")
)]
#[non_exhaustive]
pub struct Reaktion {
    /// Abstand zum Startsignal.
    pub zeit: Zeit,
    /// Ob der Start vor dem Signal lag.
    pub vor_signal: bool,
}

impl Reaktion {
    /// Eine Reaktionszeit.
    #[must_use]
    pub fn new(zeit: Zeit, vor_signal: bool) -> Self {
        Self { zeit, vor_signal }
    }
}

/// Eine Staffelmannschaft mit ihren Starts.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Staffel")
)]
#[non_exhaustive]
pub struct Staffel {
    /// Kennung der Staffel. Im Protokoll ist sie nur je Wettkampf eindeutig.
    pub id: u32,
    /// Nummer der Mannschaft im Verein.
    pub mannschaft: u32,
    /// Verein der Staffel.
    pub verein: Vereinsbezug,
    /// Klasse der Staffel; gibt es nur in der Vereinsergebnisliste und ist dort Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub klasse: Option<Wertungsklasse>,
    /// Starts der Staffel.
    #[cfg_attr(feature = "serde", serde(default))]
    pub starts: Vec<Staffelstart>,
}

impl Staffel {
    /// Eine Staffel ohne Starts.
    #[must_use]
    pub fn new(id: u32, mannschaft: u32, verein: Vereinsbezug) -> Self {
        Self { id, mannschaft, verein, klasse: None, starts: Vec::new() }
    }
}

/// Ein Staffelstart mit seinem Ergebnis.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Staffelstart")
)]
#[non_exhaustive]
pub struct Staffelstart {
    /// Der geschwommene Wettkampf.
    pub wettkampf: WettkampfKey,
    /// Endzeit; fehlt, wenn die Datei keine nennt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub endzeit: Option<Zeit>,
    /// Grund, aus dem das Ergebnis nicht zählt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub nichtwertung: Option<Nichtwertung>,
    /// Erläuterung zur Disqualifikation.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bemerkung: Option<String>,
    /// Platz je Wertung; zum Schreiben mindestens einer.
    #[cfg_attr(feature = "serde", serde(default))]
    pub platzierungen: Vec<Platzierung>,
    /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub enm: Option<Enm>,
    /// Wer den Fehler gemacht hat; fehlt, wenn die Datei es nicht sagt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub disqualifiziert: Option<Disqualifiziert>,
    /// Wer geschwommen ist.
    #[cfg_attr(feature = "serde", serde(default))]
    pub besetzung: Vec<Staffelschwimmer>,
    /// Zwischenzeiten in der Reihenfolge der Datei.
    #[cfg_attr(feature = "serde", serde(default))]
    pub zwischenzeiten: Vec<Staffelzwischenzeit>,
    /// Ablösezeiten in der Reihenfolge der Datei.
    #[cfg_attr(feature = "serde", serde(default))]
    pub abloesen: Vec<Abloese>,
}

impl Staffelstart {
    /// Ein gewerteter Staffelstart.
    #[must_use]
    pub fn new(
        wettkampf: WettkampfKey,
        endzeit: Option<Zeit>,
        platzierungen: Vec<Platzierung>,
    ) -> Self {
        Self {
            wettkampf,
            endzeit,
            nichtwertung: None,
            bemerkung: None,
            platzierungen,
            enm: None,
            disqualifiziert: None,
            besetzung: Vec::new(),
            zwischenzeiten: Vec::new(),
            abloesen: Vec::new(),
        }
    }
}

/// Ein Mitglied einer Staffel. Die Datei verweist hier auf niemanden, sie nennt alle Angaben.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Staffelschwimmer")
)]
#[non_exhaustive]
pub struct Staffelschwimmer {
    /// Stelle in der Staffel, ab 1.
    pub position: u8,
    /// Nachname, Vorname.
    pub name: String,
    /// DSV-ID; fehlt, wenn die Datei die vorgeschriebene `0` nennt.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub dsv_id: Option<u32>,
    /// Geschlecht.
    pub geschlecht: Geschlecht,
    /// Geburtsjahrgang; zum Schreiben Pflicht.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub jahrgang: Option<u16>,
    /// Altersklasse, vor allem bei Masters.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub altersklasse: Option<u16>,
    /// Staatsangehörigkeiten als Nationenkürzel, höchstens drei.
    #[cfg_attr(feature = "serde", serde(default))]
    pub nationen: Vec<String>,
}

impl Staffelschwimmer {
    /// Ein Mitglied an seiner Stelle.
    #[must_use]
    pub fn new(
        position: u8,
        name: impl Into<String>,
        geschlecht: Geschlecht,
        jahrgang: Option<u16>,
    ) -> Self {
        Self {
            position,
            name: name.into(),
            dsv_id: None,
            geschlecht,
            jahrgang,
            altersklasse: None,
            nationen: Vec::new(),
        }
    }
}

/// Eine Zwischenzeit einer Staffel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Staffelzwischenzeit")
)]
#[non_exhaustive]
pub struct Staffelzwischenzeit {
    /// Stelle in der Staffel, ab 1.
    pub position: u8,
    /// Von der Staffel zurückgelegte Strecke in Metern.
    pub meter: u32,
    /// Zeit seit dem Start.
    pub zeit: Zeit,
}

impl Staffelzwischenzeit {
    /// Eine Zwischenzeit.
    #[must_use]
    pub fn new(position: u8, meter: u32, zeit: Zeit) -> Self {
        Self { position, meter, zeit }
    }
}

/// Eine Ablösezeit.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(
    feature = "tooling",
    derive(ts_rs::TS),
    ts(optional_fields, rename = "Ergebnisliste.Abloese")
)]
#[non_exhaustive]
pub struct Abloese {
    /// Stelle der ablösenden Person, ab 1.
    pub position: u8,
    /// Abstand zum Anschlag.
    pub zeit: Zeit,
    /// Ob die Ablösung vor dem Anschlag lag.
    pub vor_signal: bool,
}

impl Abloese {
    /// Eine Ablösezeit.
    #[must_use]
    pub fn new(position: u8, zeit: Zeit, vor_signal: bool) -> Self {
        Self { position, zeit, vor_signal }
    }
}

/// Wer den Fehler gemacht hat, der zur Disqualifikation führte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[cfg_attr(
    feature = "tooling",
    ts(rename = "Ergebnisliste.Disqualifiziert", type = "'staffel' | number")
)]
pub enum Disqualifiziert {
    /// Die Staffel als Ganzes.
    Staffel,
    /// Die Person an dieser Stelle.
    Position(u8),
}

#[cfg(feature = "serde")]
impl serde::Serialize for Disqualifiziert {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Staffel => serializer.serialize_str("staffel"),
            Self::Position(position) => serializer.serialize_u8(*position),
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Disqualifiziert {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(untagged, expecting = "\"staffel\" or a position")]
        enum Input {
            Staffel(Staffel),
            Position(u8),
        }
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        enum Staffel {
            Staffel,
        }
        Ok(match Input::deserialize(deserializer)? {
            Input::Staffel(Staffel::Staffel) => Self::Staffel,
            Input::Position(position) => Self::Position(position),
        })
    }
}

impl Start {
    /// Die Endzeit, sofern das Ergebnis zählt.
    #[must_use]
    pub fn gueltige_zeit(&self) -> Option<Zeit> {
        self.endzeit.filter(|_| self.nichtwertung.is_none())
    }
}

impl Staffelstart {
    /// Die Endzeit, sofern das Ergebnis zählt.
    #[must_use]
    pub fn gueltige_zeit(&self) -> Option<Zeit> {
        self.endzeit.filter(|_| self.nichtwertung.is_none())
    }
}

/// Nachschlagen in einer Ergebnisliste, siehe [`Ergebnisliste::index`].
#[derive(Debug, Clone)]
pub struct ErgebnisIndex<'a> {
    wettkaempfe: BTreeMap<WettkampfKey, &'a Wettkampf>,
    wertungen: BTreeMap<u32, &'a Wertung>,
    personen: BTreeMap<u32, &'a Person>,
    starts: BTreeMap<WettkampfKey, Vec<(&'a Person, &'a Start)>>,
    staffeln: BTreeMap<WettkampfKey, Vec<(&'a Staffel, &'a Staffelstart)>>,
}

impl Ergebnisliste {
    /// Baut ein Verzeichnis zum Nachschlagen. Bei doppelter Kennung gilt der erste Eintrag.
    #[must_use]
    pub fn index(&self) -> ErgebnisIndex<'_> {
        let mut index = ErgebnisIndex {
            wettkaempfe: BTreeMap::new(),
            wertungen: BTreeMap::new(),
            personen: BTreeMap::new(),
            starts: BTreeMap::new(),
            staffeln: BTreeMap::new(),
        };
        for wettkampf in &self.wettkaempfe {
            index.wettkaempfe.entry(wettkampf.key()).or_insert(wettkampf);
            for wertung in &wettkampf.wertungen {
                index.wertungen.entry(wertung.id).or_insert(wertung);
            }
        }
        for person in &self.personen {
            index.personen.entry(person.id).or_insert(person);
            for start in &person.starts {
                index.starts.entry(start.wettkampf.clone()).or_default().push((person, start));
            }
        }
        for staffel in &self.staffeln {
            for start in &staffel.starts {
                index.staffeln.entry(start.wettkampf.clone()).or_default().push((staffel, start));
            }
        }
        index
    }
}

impl<'a> ErgebnisIndex<'a> {
    /// Der Wettkampf zu Nummer und Art.
    #[must_use]
    pub fn wettkampf(&self, key: &WettkampfKey) -> Option<&'a Wettkampf> {
        self.wettkaempfe.get(key).copied()
    }

    /// Die Wertung zu ihrer Kennung.
    #[must_use]
    pub fn wertung(&self, id: u32) -> Option<&'a Wertung> {
        self.wertungen.get(&id).copied()
    }

    /// Die Person zu ihrer Kennung.
    #[must_use]
    pub fn person(&self, id: u32) -> Option<&'a Person> {
        self.personen.get(&id).copied()
    }

    /// Alle Einzelstarts eines Wettkampfs.
    #[must_use]
    pub fn starts(&self, key: &WettkampfKey) -> &[(&'a Person, &'a Start)] {
        self.starts.get(key).map_or(&[], Vec::as_slice)
    }

    /// Alle Staffelstarts eines Wettkampfs.
    #[must_use]
    pub fn staffeln(&self, key: &WettkampfKey) -> &[(&'a Staffel, &'a Staffelstart)] {
        self.staffeln.get(key).map_or(&[], Vec::as_slice)
    }
}
