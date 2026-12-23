//! Frei gebaute Vereinsmeldelisten für das Ziel `modell`.

use arbitrary::Result;
use dsv::vereinsmeldeliste::{
    Abschnitt, Einsatz, Handicap, Kampfrichter, Person, Staffel, Staffelschwimmer, Staffelstart,
    Start, Trainer, Verein, Wettkampf,
};
use dsv::{
    Ausuebung, Bahnlaenge, Datum, Erzeuger, Geschlecht, Kampfrichtergruppe, Kampfrichterposition,
    Kennzahl, Qualifikation, Startklasse, StartklasseBrust, StartklasseLagen, Strecke, Technik,
    Uhrzeit, Veranstaltung, Vereinsmeldeliste, Version, Wettkampfart, Zeitmessung,
};

use super::Bauer;

/// Einzel, einzeln mit ausdrücklicher 1, Staffel.
const STARTER: [Option<u16>; 3] = [None, Some(1), Some(4)];

impl Bauer<'_, '_> {
    pub(super) fn meldung(&mut self) -> Result<Vereinsmeldeliste> {
        let erzeuger = Erzeuger::new(self.text()?, self.text()?, self.text()?);
        let bahn = self.code(&["25", "50", "FW", "X"], Bahnlaenge::from_code)?;
        let messung = self.code(&["HANDZEIT", "AUTOMATISCH"], Zeitmessung::from_code)?;
        let ort = if self.frei()? { self.text()? } else { "Haren".into() };
        let veranstaltung = Veranstaltung::new(self.text()?, ort, bahn, messung);
        let name = if self.frei()? { self.text()? } else { "SV Muster".into() };
        let mut verein =
            Verein::new(name, if self.frei()? { self.nation()? } else { "GER".into() });
        verein.kennzahl = self.vielleicht(|b| b.klein(0, 9999))?.and_then(Kennzahl::new);
        verein.landesverband = Some(self.klein(1, 18)?);
        if self.version == Version::Dsv8 || self.frei()? {
            verein.lastschrift = self.u.arbitrary()?;
        }
        let kontakt = self.kontakt()?;
        let mut liste = Vereinsmeldeliste::new(erzeuger, veranstaltung, verein, kontakt);

        for nummer in 1..=self.u.int_in_range(1..=2)? {
            let datum = Datum::new(self.klein(2021, 2030)?, 1, self.u.int_in_range(1..=31)?);
            let uhrzeit = Uhrzeit::new(self.u.int_in_range(0..=23)?, 30);
            if let (Some(datum), Some(uhrzeit)) = (datum, uhrzeit) {
                let abschnitt = Abschnitt::new(nummer, datum, uhrzeit);
                liste.abschnitte.push(abschnitt.relativ(self.u.arbitrary()?));
            }
        }
        for (nummer, starter) in (1..).zip(STARTER) {
            let starter = if self.frei()? { self.u.arbitrary()? } else { starter };
            liste.wettkaempfe.push(self.meldewettkampf(nummer, starter)?);
        }
        self.helfer(&mut liste)?;
        for id in 1..=self.u.int_in_range(0..=3)? {
            liste.personen.push(self.gemeldete_person(id, liste.trainer.len())?);
        }
        for id in 1..=self.u.int_in_range(0..=2)? {
            let personen = u32::try_from(liste.personen.len()).unwrap();
            liste.staffeln.push(self.gemeldete_staffel(id, personen)?);
        }
        Ok(liste)
    }

    fn meldewettkampf(&mut self, nummer: u16, starter: Option<u16>) -> Result<Wettkampf> {
        let art = self.code(&["V", "E", "V", "E", "V", "E", "F"], Wettkampfart::from_code)?;
        let mut strecke = Strecke::einzel(self.klein(0, 400)?);
        strecke.starter = starter;
        let technik = self.code(&["F", "S", "X"], Technik::from_code)?;
        let geschlecht = self.code(&["M", "W", "M", "W", "X", "D"], Geschlecht::from_code)?;
        let abschnitt = self.stelle(1)?;
        let mut wettkampf = Wettkampf::new(nummer, art, abschnitt, strecke, technik, geschlecht);
        wettkampf.ausuebung = self.code(&["GL", "BE", "AR"], Ausuebung::from_code)?;
        if self.frei()? {
            let mut qualifikation = Qualifikation::new(self.klein(1, 3)?);
            qualifikation.art =
                self.vielleicht(|b| b.code(&["V", "Z"], Wettkampfart::from_code))?;
            wettkampf.qualifikation = Some(qualifikation);
        }
        if self.u.ratio(1, 8)? {
            wettkampf.kommentar = Some(self.text()?);
        }
        Ok(wettkampf)
    }

    /// Geschlecht, das DSV7 an dieser Stelle nicht kennt.
    fn geschlecht_ab_dsv8(&mut self) -> Result<Option<Geschlecht>> {
        if self.version == Version::Dsv8 || self.frei()? {
            return self.vielleicht(Self::geschlecht);
        }
        Ok(None)
    }

    fn helfer(&mut self, liste: &mut Vereinsmeldeliste) -> Result<()> {
        for nummer in 1..=self.u.int_in_range(0..=2)? {
            let gruppe = self.code(&["WKR", "AUS", "SCH"], Kampfrichtergruppe::from_code)?;
            let nummer = if self.frei()? { self.u.arbitrary()? } else { nummer };
            let mut person = Kampfrichter::new(self.text()?, gruppe).nummer(nummer);
            person.geschlecht = self.geschlecht_ab_dsv8()?;
            if self.u.arbitrary()? {
                let mut einsatz = Einsatz::new(self.stelle(1)?);
                let position =
                    |b: &mut Self| b.code(&["STA", "ZN"], Kampfrichterposition::from_code);
                einsatz.wunsch = self.vielleicht(position)?;
                person.einsaetze.push(einsatz);
            }
            liste.kampfrichter.push(person);
        }
        for nummer in 1..=self.u.int_in_range(0..=2)? {
            let nummer = if self.frei()? { self.u.arbitrary()? } else { nummer };
            let mut trainer = Trainer::new(nummer, self.text()?);
            trainer.geschlecht = self.geschlecht_ab_dsv8()?;
            liste.trainer.push(trainer);
        }
        Ok(())
    }

    fn gemeldete_person(&mut self, id: u32, trainer: usize) -> Result<Person> {
        let id = if self.frei()? { self.u.arbitrary()? } else { id };
        let jahrgang = self.klein(1950, 2020)?;
        let mut person = Person::new(id, self.text()?, self.geschlecht()?, jahrgang);
        person.dsv_id = self.vielleicht(|b| b.zahl(100_000, 999_999))?;
        person.altersklasse = self.vielleicht(|b| b.klein(20, 90))?;
        if trainer > 0 || self.frei()? {
            person.trainer = self.vielleicht(|b| b.zahl(1, 1))?;
        }
        person.nationen = self.nationen()?;
        person.handicap = self.vielleicht(Self::handicap)?;
        for wettkampf in 1..=2 {
            if self.u.arbitrary()? {
                person.starts.push(self.meldestart(wettkampf)?);
            }
        }
        Ok(person)
    }

    fn handicap(&mut self) -> Result<Handicap> {
        let startklasse = self.code(&["AB", "S10"], Startklasse::from_code)?;
        let brust = self.code(&["AB", "SB9"], StartklasseBrust::from_code)?;
        let lagen = self.code(&["AB", "SM10"], StartklasseLagen::from_code)?;
        let mut handicap = Handicap::new(startklasse, brust, lagen);
        handicap.dbs_id = self.vielleicht(Self::text)?;
        handicap.ipc_id = self.vielleicht(Self::text)?;
        handicap.exceptions = self.vielleicht(|b| Ok((*b.u.choose(&["T A", "12+"])?).into()))?;
        Ok(handicap)
    }

    fn meldestart(&mut self, wettkampf: u16) -> Result<Start> {
        let wettkampf = if self.frei()? { self.u.arbitrary()? } else { wettkampf };
        let mut start = Start::new(wettkampf);
        start.meldezeit = self.vielleicht(Self::zeit)?;
        Ok(start)
    }

    fn gemeldete_staffel(&mut self, id: u32, personen: u32) -> Result<Staffel> {
        let id = if self.frei()? { self.u.arbitrary()? } else { id };
        let mut staffel = Staffel::new(id, self.zahl(1, 2)?, self.klasse()?);
        staffel.name = self.vielleicht(Self::text)?;
        let mut start = Staffelstart::new(if self.frei()? { self.u.arbitrary()? } else { 3 });
        start.meldezeit = self.vielleicht(Self::zeit)?;
        for (position, person) in (1..).zip(1..=personen) {
            let position = if self.frei()? { self.u.arbitrary()? } else { position };
            let person = if self.frei()? { self.u.arbitrary()? } else { person };
            start.besetzung.push(Staffelschwimmer::new(position, person));
        }
        staffel.starts.push(start);
        Ok(staffel)
    }
}
