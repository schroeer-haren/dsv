//! Erzeuger für die Ausschreibung.

use arbitrary::Result;
use dsv::wettkampfdefinitionsliste::{
    Abschnitt, Bankverbindung, Meldegeld, Meldeschluss, Nachweis, Pflichtzeit, Schwimmhalle,
    Wettkampf,
};
use dsv::{
    Ausrichter, Ausuebung, Bahnlaenge, Bestenliste, Betrag, Datum, Erzeuger, Geschlecht,
    Meldegeldtyp, Nachweisbahn, Qualifikation, Strecke, Technik, Uhrzeit, Veranstaltung, Wertung,
    Wettkampfart, Wettkampfdefinitionsliste, Zeitmessung,
};

use crate::Bauer;

const MELDEGELDTYPEN: [&str; 7] = [
    "Meldegeldpauschale",
    "Einzelmeldegeld",
    "Staffelmeldegeld",
    "Wkmeldegeld",
    "Mannschaftmeldegeld",
    "Teilnehmermeldegeld",
    "Abschnittspauschale",
];

impl Bauer<'_, '_> {
    pub(crate) fn ausschreibung(&mut self) -> Result<Wettkampfdefinitionsliste> {
        let erzeuger = Erzeuger::new(self.text()?, self.text()?, self.text()?);
        let bahn = self.code(&["25", "50", "FW", "X"], Bahnlaenge::from_code)?;
        let messung = self.code(&["HANDZEIT", "AUTOMATISCH"], Zeitmessung::from_code)?;
        let ort = if self.frei()? { self.text()? } else { "Haren".into() };
        let veranstaltung = Veranstaltung::new(self.text()?, ort, bahn, messung);
        let mut liste = Wettkampfdefinitionsliste::new(erzeuger, veranstaltung, self.text()?);

        if !self.frei()? {
            let mut halle = Schwimmhalle::new(self.text()?, self.text()?, self.nation()?);
            halle.strasse = self.vielleicht(Self::text)?;
            halle.plz = self.vielleicht(Self::text)?;
            halle.telefon = self.vielleicht(Self::text)?;
            halle.fax = self.vielleicht(Self::text)?;
            halle.email = self.vielleicht(Self::text)?;
            liste.schwimmhalle = Some(halle);
        }
        liste.ausschreibung_im_netz = self.vielleicht(Self::text)?;
        if !self.frei()? {
            liste.ausrichter = Some(Ausrichter::new(self.text()?, self.kontakt()?));
            liste.meldeadresse = Some(self.kontakt()?);
            liste.meldeschluss = self
                .datum()?
                .zip(self.uhrzeit()?)
                .map(|(datum, uhrzeit)| Meldeschluss::new(datum, uhrzeit));
            if self.frei()?
                && let Some(schluss) = &mut liste.meldeschluss
            {
                schluss.uhrzeit = None;
            }
        }
        if self.u.arbitrary()? {
            let mut bank = Bankverbindung::new(self.text()?);
            bank.bank = self.vielleicht(Self::text)?;
            bank.bic = self.vielleicht(Self::text)?;
            let ab_dsv8 = self.version == dsv::Version::Dsv8;
            bank.kontoinhaber = if ab_dsv8 != self.frei()? { Some(self.text()?) } else { None };
            liste.bankverbindung = Some(bank);
        }
        if liste.bankverbindung.is_none() || self.frei()? {
            liste.lastschrift = self.vielleicht(|b| b.u.arbitrary())?;
        }
        liste.besonderes = self.vielleicht(Self::text)?;
        liste.nachweis = self.vielleicht(|b| {
            let bahn = b.code(&["25", "50", "FW", "AL"], Nachweisbahn::from_code)?;
            let mut nachweis = Nachweis::new(b.datum()?, bahn);
            nachweis.bis = b.datum()?;
            Ok(nachweis)
        })?;
        for nummer in 1..=self.u.int_in_range(1..=2)? {
            let mut abschnitt =
                Abschnitt::new(nummer, self.datum()?, self.uhrzeit()?, self.u.arbitrary()?);
            abschnitt.einlass = self.vielleicht(Self::uhrzeit)?.flatten();
            abschnitt.kampfrichtersitzung = self.vielleicht(Self::uhrzeit)?.flatten();
            liste.abschnitte.push(abschnitt);
        }
        let mut id = 0;
        for nummer in 1..=self.u.int_in_range(1..=3)? {
            liste.wettkaempfe.push(self.wettkampf(nummer, &mut id)?);
        }
        for _ in 0..self.u.int_in_range(1..=3)? {
            let art = self.code(&MELDEGELDTYPEN, Meldegeldtyp::from_code)?;
            let mut meldegeld = Meldegeld::new(art, Betrag::from_cents(self.zahl(0, 5000)?));
            meldegeld.wettkampf = self.vielleicht(|b| b.klein(1, 3))?;
            liste.meldegelder.push(meldegeld);
        }
        Ok(liste)
    }

    fn datum(&mut self) -> Result<Option<Datum>> {
        let (monat, tag) = (self.u.int_in_range(1..=12)?, self.u.int_in_range(1..=28)?);
        Ok(Datum::new(self.klein(1990, 2030)?, monat, tag))
    }

    fn uhrzeit(&mut self) -> Result<Option<Uhrzeit>> {
        Ok(Uhrzeit::new(self.u.int_in_range(0..=24)?, 30))
    }

    fn wettkampf(&mut self, nummer: u16, id: &mut u32) -> Result<Wettkampf> {
        let art = self.code(&["V", "E", "Z", "F"], Wettkampfart::from_code)?;
        let mut strecke = Strecke::einzel(self.klein(0, 400)?);
        strecke.starter = self.vielleicht(|b| b.klein(1, 4))?;
        let technik = self.code(&["F", "S", "X"], Technik::from_code)?;
        let geschlecht = self.code(&["M", "W", "X", "D"], Geschlecht::from_code)?;
        let bestenliste = self.code(&["SW", "MS"], Bestenliste::from_code)?;
        let abschnitt = self.stelle(1)?;
        let mut wettkampf =
            Wettkampf::new(nummer, art, abschnitt, strecke, technik, geschlecht, bestenliste);
        if self.u.ratio(1, 8)? {
            wettkampf.kommentar = Some(self.text()?);
        }
        wettkampf.ausuebung = self.code(&["GL", "BE", "KB"], Ausuebung::from_code)?;
        wettkampf.qualifikation = self.vielleicht(|b| {
            let mut qualifikation = Qualifikation::new(b.klein(1, 3)?);
            qualifikation.art = b.vielleicht(|b| b.code(&["V", "Z"], Wettkampfart::from_code))?;
            Ok(qualifikation)
        })?;
        for _ in 0..self.u.int_in_range(1..=2)? {
            *id += 1;
            let id = if self.frei()? { self.u.arbitrary()? } else { *id };
            let klasse = self.klasse()?;
            let geschlecht = self.code(&["M", "W", "X", "D"], Geschlecht::from_code)?;
            wettkampf.wertungen.push(Wertung::new(id, klasse, geschlecht, self.text()?));
        }
        for _ in 0..self.u.int_in_range(0..=2)? {
            let mut pflichtzeit = Pflichtzeit::new(self.klasse()?, self.zeit()?);
            pflichtzeit.geschlecht = self.vielleicht(Self::geschlecht)?;
            wettkampf.pflichtzeiten.push(pflichtzeit);
        }
        Ok(wettkampf)
    }
}
