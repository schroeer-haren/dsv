//! Frei gebaute Modelle, auch solche, die keine Datei hergäbe: Entweder lehnt `write` ab, oder
//! das Geschriebene liest sich ohne Fehler und enthält jede Angabe.
//!
//! Anders als `write` geht dieses Ziel nicht vom Lesen aus. Es findet deshalb Werte, die der
//! Leser nie liefert und der Schreiber still umdeutet.
#![no_main]

mod ausschreibung;
mod meldung;

use arbitrary::{Arbitrary, Result, Unstructured};
use dsv::ergebnisliste::{
    Abloese, Abschnitt, Disqualifiziert, Ergebnisart, Kampfrichter, Person, Platzierung, Reaktion,
    Staffel, Staffelschwimmer, Staffelstart, Staffelzwischenzeit, Start, Verein, Vereinsbezug,
    Wettkampf, Zwischenzeit,
};
use dsv::{
    Altersklasse, Ausrichter, Ausuebung, Bahnlaenge, Bestenliste, Datum, Enm, Ergebnisliste,
    Erzeuger, Geschlecht, Kampfrichterposition, Kennzahl, Kontakt, Liste, Nichtwertung,
    Qualifikation, Strecke, Technik, Uhrzeit, Veranstaltung, Version, Wertung, Wertungsklasse,
    Wettkampfart, Zeit, Zeitmessung,
};
use libfuzzer_sys::fuzz_target;
use serde_json::{Map, Value};

struct Eingabe {
    liste: Liste,
    version: Version,
}

impl<'a> Arbitrary<'a> for Eingabe {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
        let version = if u.ratio(1, 3)? { Version::Dsv7 } else { Version::Dsv8 };
        let mut bauer = Bauer { u, version };
        let liste = match bauer.u.int_in_range(0..=2)? {
            0 => Liste::Wettkampfdefinitionsliste(bauer.ausschreibung()?),
            1 => Liste::Vereinsmeldeliste(bauer.meldung()?),
            _ => Liste::Ergebnisliste(bauer.ergebnisliste()?),
        };
        Ok(Self { liste, version })
    }
}

impl std::fmt::Debug for Eingabe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:#?}", self.version, self.liste)
    }
}

/// Meist stimmige Angaben, damit `write` oft genug zustimmt, dazwischen beliebige.
struct Bauer<'u, 'a> {
    u: &'u mut Unstructured<'a>,
    version: Version,
}

impl Bauer<'_, '_> {
    /// Selten: hier etwas Beliebiges statt etwas Stimmigem.
    fn frei(&mut self) -> Result<bool> {
        self.u.ratio(1, 40)
    }

    fn zahl(&mut self, von: u32, bis: u32) -> Result<u32> {
        if self.frei()? { self.u.arbitrary() } else { self.u.int_in_range(von..=bis) }
    }

    fn klein(&mut self, von: u32, bis: u32) -> Result<u16> {
        Ok(u16::try_from(self.zahl(von, bis)?).unwrap_or(u16::MAX))
    }

    fn stelle(&mut self, bis: u32) -> Result<u8> {
        Ok(u8::try_from(self.zahl(1, bis)?).unwrap_or(u8::MAX))
    }

    fn vielleicht<T>(&mut self, bauen: impl FnOnce(&mut Self) -> Result<T>) -> Result<Option<T>> {
        if self.u.arbitrary()? { bauen(self).map(Some) } else { Ok(None) }
    }

    fn text(&mut self) -> Result<String> {
        if self.frei()? {
            return self.u.arbitrary();
        }
        Ok((*self.u.choose(&["Muster, Mia", "SV Änders & Co.", "a (* b", "*)", "x:y", "0"])?)
            .into())
    }

    fn nation(&mut self) -> Result<String> {
        if self.frei()? { self.text() } else { Ok((*self.u.choose(&["GER", "POL"])?).into()) }
    }

    fn zeit(&mut self) -> Result<Zeit> {
        let value = if self.frei()? { self.u.arbitrary()? } else { self.zahl(1, 40_000)? };
        Ok(Zeit::from_hundredths(value % 36_000_000).unwrap())
    }

    /// Einer der Codes der Norm, selten ein beliebiger.
    fn code<T>(&mut self, codes: &[&str], deuten: fn(&str, Version) -> T) -> Result<T> {
        let code = if self.frei()? { self.text()? } else { (*self.u.choose(codes)?).into() };
        Ok(deuten(&code, self.version))
    }

    fn geschlecht(&mut self) -> Result<Geschlecht> {
        self.code(&["M", "W", "D"], Geschlecht::from_code)
    }

    fn klasse(&mut self) -> Result<Wertungsklasse> {
        let alter = |b: &mut Self| {
            Ok(match b.u.int_in_range(0..=3)? {
                0 => Altersklasse::A,
                1 => Altersklasse::J,
                2 => Altersklasse::Masters(b.klein(20, 95)?),
                _ => Altersklasse::MastersStaffel(b.klein(80, 320)?),
            })
        };
        Ok(match self.u.int_in_range(0..=9)? {
            0..=2 => Wertungsklasse::Offen,
            3..=6 => Wertungsklasse::Jahrgang {
                von: self.vielleicht(|b| b.klein(1990, 2020))?,
                bis: self.vielleicht(|b| b.klein(1990, 2020))?,
            },
            7..=8 => Wertungsklasse::Altersklasse {
                von: self.vielleicht(alter)?,
                bis: self.vielleicht(alter)?,
            },
            _ => Wertungsklasse::Unbekannt {
                code: self.text()?,
                von: self.text()?,
                bis: self.text()?,
            },
        })
    }

    fn kontakt(&mut self) -> Result<Kontakt> {
        let mut kontakt = Kontakt::new(self.text()?, self.text()?);
        kontakt.strasse = self.vielleicht(Self::text)?;
        kontakt.plz = self.vielleicht(Self::text)?;
        kontakt.ort = self.vielleicht(Self::text)?;
        kontakt.land = self.vielleicht(Self::nation)?;
        kontakt.telefon = self.vielleicht(Self::text)?;
        kontakt.fax = self.vielleicht(Self::text)?;
        Ok(kontakt)
    }

    fn ergebnisliste(&mut self) -> Result<Ergebnisliste> {
        let art = if self.u.arbitrary()? {
            Ergebnisart::Wettkampfergebnisliste
        } else {
            Ergebnisart::Vereinsergebnisliste
        };
        let erzeuger = Erzeuger::new(self.text()?, self.text()?, self.text()?);
        let bahn = self.code(&["25", "50", "FW", "X"], Bahnlaenge::from_code)?;
        let messung = self.code(&["HANDZEIT", "AUTOMATISCH"], Zeitmessung::from_code)?;
        let ort = if self.frei()? { self.text()? } else { "Haren".into() };
        let veranstaltung = Veranstaltung::new(self.text()?, ort, bahn, messung);
        let mut liste = Ergebnisliste::new(art, erzeuger, veranstaltung, self.text()?);
        if !self.frei()? {
            liste.ausrichter = Some(Ausrichter::new(self.text()?, self.kontakt()?));
        }
        let datum = |b: &mut Self| {
            let (monat, tag) = (b.u.int_in_range(1..=12)?, b.u.int_in_range(1..=28)?);
            Ok(Datum::new(b.klein(1990, 2030)?, monat, tag))
        };
        for nummer in 1..=self.u.int_in_range(1..=2)? {
            let uhrzeit = Uhrzeit::new(self.u.int_in_range(0..=24)?, 30);
            liste.abschnitte.push(Abschnitt::new(
                nummer,
                datum(self)?,
                uhrzeit,
                self.u.arbitrary()?,
            ));
        }
        // Ein Protokoll verlangt ein Kampfgericht.
        for _ in 0..self.u.int_in_range(1..=2)? {
            let position = self.code(&["SCH", "STA", "ZR"], Kampfrichterposition::from_code)?;
            let abschnitt = self.stelle(1)?;
            let kampfrichter = Kampfrichter::new(abschnitt, position, self.text()?, self.text()?);
            liste.kampfgericht.push(kampfrichter);
        }
        self.wettkaempfe(&mut liste)?;
        self.teilnehmende(&mut liste, art)?;
        Ok(liste)
    }

    fn wettkaempfe(&mut self, liste: &mut Ergebnisliste) -> Result<()> {
        let mut id = 0;
        for nummer in 1..=self.u.int_in_range(1..=3)? {
            let art = self.code(&["V", "E", "Z", "F"], Wettkampfart::from_code)?;
            let mut strecke = Strecke::einzel(self.klein(0, 400)?);
            strecke.starter = self.vielleicht(|b| b.klein(1, 4))?;
            let technik = self.code(&["F", "S", "X"], Technik::from_code)?;
            let geschlecht = self.code(&["M", "W", "X", "D"], Geschlecht::from_code)?;
            let bestenliste = self.code(&["SW", "MS"], Bestenliste::from_code)?;
            let abschnitt = self.stelle(1)?;
            let mut wettkampf =
                Wettkampf::new(nummer, art, abschnitt, strecke, technik, geschlecht, bestenliste);
            wettkampf.ausuebung = self.code(&["GL", "BE", "KB"], Ausuebung::from_code)?;
            wettkampf.qualifikation = self.vielleicht(|b| {
                let mut qualifikation = Qualifikation::new(b.klein(1, 3)?);
                qualifikation.art =
                    b.vielleicht(|b| b.code(&["V", "Z"], Wettkampfart::from_code))?;
                Ok(qualifikation)
            })?;
            if self.u.ratio(1, 8)? {
                wettkampf.kommentar = Some(self.text()?);
            }
            for _ in 0..self.u.int_in_range(1..=2)? {
                id += 1;
                let id = if self.frei()? { self.u.arbitrary()? } else { id };
                let klasse = self.klasse()?;
                let geschlecht = self.code(&["M", "W", "X", "D"], Geschlecht::from_code)?;
                wettkampf.wertungen.push(Wertung::new(id, klasse, geschlecht, self.text()?));
            }
            liste.wettkaempfe.push(wettkampf);
        }
        Ok(())
    }

    fn teilnehmende(&mut self, liste: &mut Ergebnisliste, art: Ergebnisart) -> Result<()> {
        let anzahl = if art == Ergebnisart::Vereinsergebnisliste { 1 } else { 2 };
        for nummer in 1..=anzahl {
            let kennzahl =
                if self.frei()? { self.vielleicht(|b| b.klein(0, 9999))? } else { Some(nummer) };
            let kennzahl = kennzahl.and_then(Kennzahl::new);
            let verband = if self.frei()? { self.vielleicht(|b| b.klein(0, 99))? } else { Some(9) };
            liste.vereine.push(Verein::new(self.text()?, kennzahl, verband, self.nation()?));
        }
        for id in 1..=self.u.int_in_range(0..=3)? {
            let id = if self.frei()? { self.u.arbitrary()? } else { id };
            let verein = self.verein(liste)?;
            let jahrgang = self.vielleicht(|b| b.klein(1950, 2020))?;
            let mut person = Person::new(id, self.text()?, self.geschlecht()?, jahrgang, verein);
            person.dsv_id = self.vielleicht(|b| b.zahl(100_000, 999_999))?;
            person.altersklasse = self.vielleicht(|b| b.klein(20, 90))?;
            person.nationen = self.nationen()?;
            for wettkampf in &liste.wettkaempfe {
                if self.u.ratio(2, 3)? {
                    person.starts.push(self.start(wettkampf)?);
                }
            }
            liste.personen.push(person);
        }
        for id in 1..=self.u.int_in_range(0..=2)? {
            let verein = self.verein(liste)?;
            let mut staffel = Staffel::new(id, self.zahl(1, 2)?, verein);
            if (art == Ergebnisart::Vereinsergebnisliste) != self.frei()? {
                staffel.klasse = Some(self.klasse()?);
            }
            for wettkampf in &liste.wettkaempfe {
                if self.u.ratio(2, 3)? {
                    staffel.starts.push(self.staffelstart(wettkampf)?);
                }
            }
            liste.staffeln.push(staffel);
        }
        Ok(())
    }

    fn verein(&mut self, liste: &Ergebnisliste) -> Result<Vereinsbezug> {
        if self.frei()? {
            return Ok(Vereinsbezug::new(
                self.text()?,
                self.vielleicht(|b| b.klein(0, 9999))?.and_then(Kennzahl::new),
            ));
        }
        let verein = self.u.choose(&liste.vereine)?;
        Ok(Vereinsbezug::new(verein.name.clone(), verein.kennzahl))
    }

    fn nationen(&mut self) -> Result<Vec<String>> {
        (0..self.u.int_in_range(0..=3)?).map(|_| self.nation()).collect()
    }

    fn platzierungen(&mut self, wettkampf: &Wettkampf, gewertet: bool) -> Result<Vec<Platzierung>> {
        let mut platzierungen = Vec::new();
        for wertung in &wettkampf.wertungen {
            if platzierungen.is_empty() || self.u.arbitrary()? {
                let platz = if gewertet != self.frei()? { Some(self.zahl(1, 9)?) } else { None };
                platzierungen.push(Platzierung::new(wertung.id, platz));
            }
        }
        Ok(platzierungen)
    }

    fn nichtwertung(&mut self) -> Result<Option<Nichtwertung>> {
        let grund = self.u.ratio(1, 3)?;
        grund.then(|| self.code(&["DS", "NA", "AB"], Nichtwertung::from_code)).transpose()
    }

    fn enm(&mut self) -> Result<Option<Enm>> {
        self.vielleicht(|b| b.code(&["E", "F", "N"], Enm::from_code))
    }

    fn start(&mut self, wettkampf: &Wettkampf) -> Result<Start> {
        let grund = self.nichtwertung()?;
        let zeit = if grund.is_none() { Some(self.zeit()?) } else { self.vielleicht(Self::zeit)? };
        let platzierungen = self.platzierungen(wettkampf, grund.is_none())?;
        let mut start = Start::new(wettkampf.key(), zeit, platzierungen);
        start.nichtwertung = grund;
        start.bemerkung = self.vielleicht(Self::text)?;
        start.enm = self.enm()?;
        for bahn in 1..=self.u.int_in_range(0..=2)? {
            let meter = if self.frei()? { self.u.arbitrary()? } else { bahn * 50 };
            start.zwischenzeiten.push(Zwischenzeit::new(meter, self.zeit()?));
        }
        start.reaktion = self.vielleicht(|b| Ok(Reaktion::new(b.zeit()?, b.u.arbitrary()?)))?;
        Ok(start)
    }

    fn staffelstart(&mut self, wettkampf: &Wettkampf) -> Result<Staffelstart> {
        let grund = self.nichtwertung()?;
        let zeit = if grund.is_none() { Some(self.zeit()?) } else { self.vielleicht(Self::zeit)? };
        let platzierungen = self.platzierungen(wettkampf, grund.is_none())?;
        let mut start = Staffelstart::new(wettkampf.key(), zeit, platzierungen);
        if grund.is_some() || self.frei()? {
            start.disqualifiziert = self.vielleicht(|b| {
                let staffel = b.u.arbitrary()?;
                Ok(if staffel {
                    Disqualifiziert::Staffel
                } else {
                    Disqualifiziert::Position(b.stelle(4)?)
                })
            })?;
        }
        start.nichtwertung = grund;
        start.bemerkung = self.vielleicht(Self::text)?;
        start.enm = self.enm()?;
        for position in 1..=self.u.int_in_range(0..=4)? {
            let position = if self.frei()? { self.u.arbitrary()? } else { position };
            let jahrgang = self.vielleicht(|b| b.klein(1950, 2020))?;
            let mut person =
                Staffelschwimmer::new(position, self.text()?, self.geschlecht()?, jahrgang);
            person.dsv_id = self.vielleicht(|b| b.zahl(100_000, 999_999))?;
            person.altersklasse = self.vielleicht(|b| b.klein(20, 90))?;
            person.nationen = self.nationen()?;
            start.besetzung.push(person);
            if self.u.arbitrary()? {
                start.zwischenzeiten.push(Staffelzwischenzeit::new(position, 50, self.zeit()?));
            }
            if self.u.arbitrary()? {
                start.abloesen.push(Abloese::new(position, self.zeit()?, self.u.arbitrary()?));
            }
        }
        Ok(start)
    }
}

/// Das Protokoll steht nach Wettkämpfen in der Datei, nicht nach Personen. Die Reihenfolge ist
/// deshalb keine Angabe, die verloren gehen könnte.
fn ordnen(liste: &mut Ergebnisliste) {
    liste.personen.sort_by_key(|p| p.id);
    for person in &mut liste.personen {
        person.starts.sort_by(|a, b| a.wettkampf.cmp(&b.wettkampf));
    }
    liste.staffeln.sort_by_key(|s| s.id);
    for staffel in &mut liste.staffeln {
        staffel.starts.sort_by(|a, b| a.wettkampf.cmp(&b.wettkampf));
    }
}

/// Felder, in denen die Norm für „keine Angabe“ eine Null vorschreibt.
const NULL_HEISST_NICHTS: [&str; 6] =
    ["dsvId", "kennzahl", "landesverband", "platz", "endzeit", "meldezeit"];

/// Das Modell als JSON, ohne Unterschiede, die nichts bedeuten: Leerraum um einen Text, ein
/// leerer Text statt keinem und die Null, die in der Datei für „keine Angabe“ steht.
fn bedeutung(liste: &mut Liste) -> Value {
    if let Liste::Ergebnisliste(liste) = liste {
        ordnen(liste);
    }
    let mut json = serde_json::to_value(&*liste).unwrap();
    vereinfachen(&mut json);
    json
}

/// Der Schreiber nennt den ältesten Jahrgang zuerst; gemeint ist dasselbe.
fn jahrgaenge_ordnen(fields: &mut Map<String, Value>) {
    let grenze = |name: &str| fields.get(name).and_then(Value::as_u64);
    if fields.get("typ").and_then(Value::as_str) == Some("jahrgang")
        && let Some((von, bis)) = grenze("von").zip(grenze("bis"))
        && von > bis
        && von != 9999
    {
        fields.insert("von".into(), bis.into());
        fields.insert("bis".into(), von.into());
    }
}

fn vereinfachen(json: &mut Value) {
    let leer = |value: &Value| value.is_null() || value.as_str() == Some("");
    match json {
        Value::String(text) => {
            *text = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').to_owned();
        }
        Value::Array(items) => {
            items.iter_mut().for_each(vereinfachen);
            items.retain(|item| !leer(item));
        }
        Value::Object(fields) => {
            jahrgaenge_ordnen(fields);
            fields.values_mut().for_each(vereinfachen);
            fields.retain(|name, value| {
                let nichts = NULL_HEISST_NICHTS.contains(&name.as_str())
                    && (*value == 0 || value.as_str() == Some("0"));
                // Ab DSV8 heißt das leere Feld nein.
                let nein = name == "lastschrift" && *value == false;
                !leer(value) && !nichts && !nein
            });
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Der erste Unterschied; zwei ganze Modelle liest niemand.
fn unterschied(pfad: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x.keys().chain(y.keys()).find_map(|key| {
            let pfad = format!("{pfad}.{key}");
            unterschied(
                &pfad,
                x.get(key).unwrap_or(&Value::Null),
                y.get(key).unwrap_or(&Value::Null),
            )
        }),
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(index, (x, y))| unterschied(&format!("{pfad}[{index}]"), x, y)),
        _ => (a != b).then(|| format!("{pfad}: geschrieben {a}, gelesen {b}")),
    }
}

fuzz_target!(|eingabe: Eingabe| {
    let Eingabe { mut liste, version } = eingabe;
    let Ok(datei) = dsv::write(&liste, version) else {
        return;
    };
    let gelesen = dsv::read(datei.text()).unwrap();
    assert!(!gelesen.has_errors(), "{:?}\n{}", gelesen.diagnostics, datei.text());
    assert!(gelesen.is_complete(), "{:?}\n{}", gelesen.diagnostics, datei.text());

    let mut wieder = gelesen.liste;
    if let Some(unterschied) = unterschied("", &bedeutung(&mut liste), &bedeutung(&mut wieder)) {
        panic!("{unterschied}\n{}", datei.text());
    }
});
