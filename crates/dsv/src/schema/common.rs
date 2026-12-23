//! Elemente, die in mehreren Listenarten Feld für Feld gleich gebaut sind.
//!
//! Erlaubt eine Liste andere Codes als die übrigen, sagt es das Feld mit `only_in`. Die
//! Seiten der Norm stehen in der Reihenfolge ihrer Kapitel.

use super::Format::{Ab1900, AbEins, Nation};
use super::Listenart::{Vereinsergebnisliste, Wettkampfdefinitionsliste, Wettkampfergebnisliste};
use super::Version::Dsv8;
use super::codes::{
    Ausuebung, Bahnlaenge, Bestenliste, Geschlecht, Klassentyp, Technik, Wettkampfart, Zeitmessung,
};
use super::{
    Allowed, Cell, ElementDef, FieldDef, FieldType, JaNein, JgAk, ReadCells, Row, Text, WriteCells,
};
use crate::value::{Datum, Uhrzeit};

elements! {
    /// Software, die die Datei geschrieben hat.
    "ERZEUGER" as ErzeugerRow, spec "S. 8, 17, 26, 39" {
        /// Name der erzeugenden Software.
        software: "software" => Text, required;
        /// Versionskennung der Software.
        version: "version" => Text, required;
        /// E-Mail-Adresse des Software-Herstellers.
        kontakt: "kontakt" => Text, required;
    }
    /// Eckdaten der Veranstaltung.
    "VERANSTALTUNG" as VeranstaltungRow, spec "S. 8, 17, 26, 39" {
        /// Name der Veranstaltung.
        veranstaltungsbezeichnung: "veranstaltungsbezeichnung" => Text, required;
        /// Ort der Veranstaltung.
        veranstaltungsort: "veranstaltungsort" => Text, required;
        /// Bahnlänge des Wettkampfbeckens.
        bahnlaenge: "bahnlaenge" => Bahnlaenge, required;
        /// Art der Zeitmessung.
        zeitmessung: "zeitmessung" => Zeitmessung, required;
    }
    /// Veranstalter.
    "VERANSTALTER" as VeranstalterRow, spec "S. 9, 26, 39" {
        /// Name des Veranstalters.
        name_des_veranstalters: "nameDesVeranstalters" => Text, required;
    }
    /// Ausrichter mit Ansprechperson.
    "AUSRICHTER" as AusrichterRow, spec "S. 9, 27, 40" {
        /// Name des Ausrichters.
        name_des_ausrichters: "nameDesAusrichters" => Text, required;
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
    /// Ein Wettkampfabschnitt.
    "ABSCHNITT" as AbschnittRow, spec "S. 17, 27, 40" {
        /// Nummer des Abschnitts, maximal zweistellig.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Datum, an dem der Abschnitt stattfindet.
        abschnittsdatum: "abschnittsdatum" => Datum, required, format(Ab1900);
        /// Uhrzeit, zu der der Abschnitt beginnt.
        anfangszeit: "anfangszeit" => Uhrzeit, required;
        /// J, wenn die Uhrzeit den Abstand zum vorherigen Abschnitt angibt.
        relative_angabe: "relativeAngabe" => JaNein, default("N");
    }
    /// Ein Wettkampf.
    "WETTKAMPF" as WettkampfRow, spec "S. 12, 29, 42" {
        /// Nummer des Wettkampfes, maximal dreistellig.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf, Finale, Entscheidung,
            Ausschwimmen.only_in(Wettkampfergebnisliste),
            Ausschwimmen.only_in(Vereinsergebnisliste), Ausschwimmen.gap(),
            Nachschwimmen.only_in(Wettkampfergebnisliste),
            Nachschwimmen.only_in(Vereinsergebnisliste), Nachschwimmen.gap()
        ], required;
        /// Nummer des Abschnitts.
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
            Maennlich, Weiblich, Divers.only_in(Wettkampfergebnisliste), Divers.since(Dsv8),
            Gemischt
        ], required;
        /// Zuordnung für Bestenlistenauswertungen.
        zuordnung_bestenliste: "zuordnungBestenliste" => Bestenliste, required;
        /// Nummer des qualifizierenden Vor- oder Zwischenlaufs.
        qualifikationswettkampfnr: "qualifikationswettkampfnr" => u16, range(0..=999);
        /// Art des qualifizierenden Wettkampfes.
        qualifikationswettkampfart: "qualifikationswettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf, Finale, Entscheidung
        ];
    }
    /// Eine Wertung eines Wettkampfs.
    "WERTUNG" as WertungRow, spec "S. 14, 30, 43" {
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf, Finale, Entscheidung,
            Ausschwimmen.only_in(Wettkampfergebnisliste),
            Nachschwimmen.only_in(Wettkampfergebnisliste), Ausschwimmen.gap(),
            Nachschwimmen.gap()
        ], required;
        /// Veranstaltungsweit eindeutige Kennung der Wertung.
        wertungs_id: "wertungsId" => u32, required;
        /// Art der Wertungsklasse.
        wertungsklasse_typ: "wertungsklasseTyp" => Klassentyp, required;
        /// Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.
        mindest_jg_ak: "mindestJgAk" => JgAk, required;
        /// Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk.
        maximal_jg_ak: "maximalJgAk" => JgAk;
        /// Geschlecht der Wertung; ohne Angabe gilt das Geschlecht des Wettkampfes.
        geschlecht: "geschlecht" => Geschlecht[
            Maennlich, Weiblich, Divers.only_in(Wettkampfdefinitionsliste), Divers.since(Dsv8),
            Gemischt
        ];
        /// Textliche Bezeichnung der Wertung.
        wertungsname: "wertungsname" => Text, required;
    }
}
