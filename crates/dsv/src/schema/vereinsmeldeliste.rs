//! Elemente der Vereinsmeldeliste.
//!
//! Erzeuger, Veranstaltung und Abschnitte stehen in [`common`](super::common). Verein, Wettkampf
//! und Staffelbesetzung haben hier andere Felder als in den Ergebnislisten.

use super::Format::{AbEins, DsvId, Exceptions, Landesverband, Nation, Vierstellig};
use super::Version::Dsv8;
use super::codes::{
    Ausuebung, Geschlecht, Kampfrichtergruppe, Kampfrichterposition, Klassentyp, Startklasse,
    StartklasseBrust, StartklasseLagen, Technik, Wettkampfart,
};
pub(crate) use super::common::{AbschnittRow, ErzeugerRow, VeranstaltungRow};
use super::{
    Allowed, Cell, ElementDef, FieldDef, FieldType, JaNein, JgAk, ListDef, Listenart, Occurrence,
    ReadCells, Row, Text, WriteCells,
};
use crate::value::{Kennzahl, Zeit};

elements! {
    /// Ein Wettkampf, zu dem gemeldet wird; anders als sonst ohne Zuordnung zur Bestenliste.
    "WETTKAMPF" as WettkampfRow, spec "S. 18" {
        /// Nummer des Wettkampfes, maximal dreistellig.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf.gap(), Finale.gap(), Entscheidung,
            Ausschwimmen.gap().warned(), Nachschwimmen.gap().warned()
        ], required;
        /// Nummer des Abschnitts, in dem der Wettkampf stattfindet.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Anzahl der Starter; bei Staffeln die Zahl der Teilnehmenden.
        anzahl_starter: "anzahlStarter" => u16, format(AbEins);
        /// Strecke in Metern, 1 bis 25000, oder 0 für sonstige.
        einzelstrecke: "einzelstrecke" => u16, required, range(0..=25000);
        /// Schwimmart.
        technik: "technik" => Technik, required;
        /// Art der Ausübung.
        ausuebung: "ausuebung" => Ausuebung, required;
        /// Geschlecht der Teilnehmenden.
        geschlecht: "geschlecht" => Geschlecht[
            Maennlich, Weiblich, Divers.since(Dsv8), Gemischt
        ], required;
        /// Nummer des qualifizierenden Wettkampfes.
        qualifikationswettkampfnr: "qualifikationswettkampfnr" => u16, range(0..=999);
        /// Art des qualifizierenden Wettkampfes.
        qualifikationswettkampfart: "qualifikationswettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf, Finale, Entscheidung
        ];
    }
    /// Der meldende Verein.
    "VEREIN" as VereinRow, spec "S. 19" {
        /// Name des Vereins.
        vereinsbezeichnung: "vereinsbezeichnung" => Text, required;
        /// Vierstellige Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen.
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999), format(Vierstellig);
        /// Kennzahl des Landesschwimmverbands; 0 im Ausland, 99 bei Auswahlmannschaften.
        landesschwimmverband: "landesschwimmverband" => u16, required, range(0..=99), format(Landesverband);
        /// WA-Nationenkürzel, dreistellig.
        nationenkuerzel: "nationenkuerzel" => Text, required, format(Nation);
        /// J, wenn der Verein eine Lastschrifterlaubnis erteilt hat.
        lastschrift: "lastschrift" => JaNein, default("N"), since(Dsv8);
    }
    /// Wer die Meldung abgibt und Rückfragen beantwortet.
    "ANSPRECHPARTNER" as AnsprechpartnerRow, spec "S. 19" {
        /// Name und Vorname der Ansprechperson.
        name: "name" => Text, required;
        /// Straße.
        strasse: "strasse" => Text;
        /// Postleitzahl.
        plz: "plz" => Text;
        /// Ort.
        ort: "ort" => Text;
        /// WA-Nationenkürzel, dreistellig.
        land: "land" => Text, format(Nation);
        /// Telefonnummer.
        telefon: "telefon" => Text;
        /// Faxnummer.
        fax: "fax" => Text;
        /// E-Mail-Adresse.
        email: "email" => Text, required;
    }
    /// Eine gemeldete Kampfrichterin oder ein gemeldeter Kampfrichter.
    "KARIMELDUNG" as KarimeldungRow, spec "S. 19" {
        /// Laufende Nummer innerhalb dieser Meldung.
        nummer_kampfrichter: "nummerKampfrichter" => u32, required;
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Gruppe, für die gemeldet wird.
        kampfrichtergruppe: "kampfrichtergruppe" => Kampfrichtergruppe, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], since(Dsv8);
    }
    /// Ein Abschnitt, in dem die gemeldete Person zur Verfügung steht.
    "KARIABSCHNITT" as KariabschnittRow, spec "S. 21" {
        /// Nummer der Person aus `KARIMELDUNG`.
        nummer_kampfrichter: "nummerKampfrichter" => u32, required;
        /// Nummer des Abschnitts.
        abschnittsnummer: "abschnittsnummer" => u8, required, range(0..=99);
        /// Gewünschte Aufgabe im Kampfgericht.
        einsatzwunsch: "einsatzwunsch" => Kampfrichterposition[
            Schiedsrichter, Starter, Zielrichterobmann, Zielrichter, Zeitnehmerobmann, Zeitnehmer,
            Reservezeitnehmer, Schwimmrichter, Wenderichterobmann, Wenderichter, Auswerter,
            Sprecher, Protokollfuehrer, Startordner, AssistenzSchiedsrichter,
            Sicherheitsbeauftragter, Streckenaufsicht, Versorgungsstelle
        ], alias("SPR", "SP");
    }
    /// Eine Trainerin oder ein Trainer.
    "TRAINER" as TrainerRow, spec "S. 21" {
        /// Laufende Nummer innerhalb dieser Meldung.
        nummer_trainer: "nummerTrainer" => u32, required;
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], since(Dsv8);
    }
    /// Eine gemeldete Person; auch wer nur in einer Staffel schwimmt.
    "PNMELDUNG" as PnmeldungRow, spec "S. 22" {
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Sechsstellige DSV-ID; 0 wenn unbekannt.
        dsv_id: "dsvId" => u32, required, none("0"), format(DsvId);
        /// Kennung der Person innerhalb dieser Veranstaltung.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Vierstelliger Jahrgang.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// Nummer der Trainerin oder des Trainers aus `TRAINER`.
        nummer_trainer: "nummerTrainer" => u32;
        /// WA-Nationenkürzel; leer wenn unbekannt.
        nationalitaet_1: "nationalitaet1" => Text, format(Nation);
        /// Zweite Staatsangehörigkeit.
        nationalitaet_2: "nationalitaet2" => Text, format(Nation);
        /// Dritte Staatsangehörigkeit.
        nationalitaet_3: "nationalitaet3" => Text, format(Nation);
    }
    /// Startklassen im Para-Schwimmen.
    "HANDICAP" as HandicapRow, spec "S. 22" {
        /// Kennung der Person aus `PNMELDUNG`.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Kennung beim Deutschen Behindertensportverband.
        dbs_id: "dbsId" => Text;
        /// Kennung beim Internationalen Paralympischen Komitee.
        ipc_id: "ipcId" => Text;
        /// Startklasse für Freistil, Rücken und Schmetterling.
        startklasse: "startklasse" => Startklasse, required;
        /// Startklasse für Brust.
        startklasse_brust: "startklasseBrust" => StartklasseBrust[
            Ohne, Sb1, Sb2, Sb3, Sb4, Sb5, Sb6, Sb7, Sb8, Sb9, Sb10.tolerated(), Sb11, Sb12, Sb13, Sb14
        ], required;
        /// Startklasse für Lagen.
        startklasse_lagen: "startklasseLagen" => StartklasseLagen, required;
        /// Ausnahmen der Klassifizierung nach der Liste des DBS, getrennt durch Leerzeichen.
        exceptions: "exceptions" => Text, format(Exceptions);
    }
    /// Meldung einer Person zu einem Wettkampf.
    "STARTPN" as StartpnRow, spec "S. 23" {
        /// Kennung der Person aus `PNMELDUNG`.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnummer: "wettkampfnummer" => u16, required, range(0..=999);
        /// Gemeldete Zeit; 00:00:00,00 oder leer heißt ohne Meldezeit.
        meldezeit: "meldezeit" => Zeit, none("00:00:00,00");
    }
    /// Eine gemeldete Staffel.
    "STMELDUNG" as StmeldungRow, spec "S. 23" {
        /// Laufende Nummer der Mannschaft des Vereins.
        nummer_der_mannschaft: "nummerDerMannschaft" => u32, required;
        /// Kennung der Staffel innerhalb dieser Veranstaltung.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Art der Wertungsklasse.
        wertungsklasse_typ: "wertungsklasseTyp" => Klassentyp, required;
        /// Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.
        mindest_jg_ak: "mindestJgAk" => JgAk, required;
        /// Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk.
        maximal_jg_ak: "maximalJgAk" => JgAk;
        /// Bezeichnung der Staffel.
        name_der_staffel: "nameDerStaffel" => Text;
    }
    /// Meldung einer Staffel zu einem Wettkampf.
    "STARTST" as StartstRow, spec "S. 24" {
        /// Kennung der Staffel aus `STMELDUNG`.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnummer: "wettkampfnummer" => u16, required, range(0..=999);
        /// Gemeldete Zeit; 00:00:00,00 oder leer heißt ohne Meldezeit.
        meldezeit: "meldezeit" => Zeit, none("00:00:00,00");
    }
    /// Ein Mitglied einer gemeldeten Staffel; die Angaben zur Person stehen in `PNMELDUNG`.
    "STAFFELPERSON" as StaffelpersonRow, spec "S. 24" {
        /// Kennung der Staffel aus `STMELDUNG`.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnummer: "wettkampfnummer" => u16, required, range(0..=999);
        /// Kennung der Person aus `PNMELDUNG`.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
    }
}

rows! {
    /// Eine Zeile der Vereinsmeldeliste.
    #[allow(clippy::large_enum_variant, reason = "lebt nur für die Dauer einer Zeile")]
    enum MeldungRow {
        ErzeugerRow, VeranstaltungRow, AbschnittRow, WettkampfRow, VereinRow, AnsprechpartnerRow,
        KarimeldungRow, KariabschnittRow, TrainerRow, PnmeldungRow, HandicapRow, StartpnRow,
        StmeldungRow, StartstRow, StaffelpersonRow,
    }
}

/// Meldung eines Vereins.
pub(crate) static VEREINSMELDELISTE: ListDef = ListDef {
    listenart: Listenart::Vereinsmeldeliste,
    elements: &[
        Occurrence::once::<ErzeugerRow>(),
        Occurrence::once::<VeranstaltungRow>(),
        Occurrence::many::<AbschnittRow>(1),
        Occurrence::many::<WettkampfRow>(1),
        Occurrence::once::<VereinRow>(),
        Occurrence::once::<AnsprechpartnerRow>(),
        Occurrence::many::<KarimeldungRow>(0),
        Occurrence::many::<KariabschnittRow>(0),
        Occurrence::many::<TrainerRow>(0),
        Occurrence::many::<PnmeldungRow>(0),
        Occurrence::many::<HandicapRow>(0),
        Occurrence::many::<StartpnRow>(0),
        Occurrence::many::<StmeldungRow>(0),
        Occurrence::many::<StartstRow>(0),
        Occurrence::many::<StaffelpersonRow>(0),
    ],
};
