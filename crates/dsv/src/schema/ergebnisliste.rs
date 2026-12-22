//! Elemente der beiden Ergebnislisten.
//!
//! Die Kopfelemente und die Zeiten sind in beiden gleich gebaut und stehen nur
//! einmal hier. Verschieden sind die Ergebniszeilen: Das Protokoll wiederholt
//! Person und Verein in jeder Zeile, die Vereinsliste führt sie einmal.

use super::Listenart::Wettkampfergebnisliste;
use super::Version::Dsv8;
use super::codes::{
    Ausuebung, Bahnlaenge, Bestenliste, Enm, Geschlecht, Kampfrichterposition, Klassentyp,
    Nichtwertung, Technik, Wettkampfart, Zeitmessung,
};
use super::{
    Allowed, Cell, ElementDef, FieldDef, FieldType, JaNein, JgAk, Kennzahl, ListDef, Listenart,
    Occurrence, ReadCells, Row, Text, Vorzeichen, WriteCells,
};
use crate::value::{Datum, Uhrzeit, Zeit};

elements! {
    /// Eine Zeile einer der beiden Ergebnislisten.
    #[allow(clippy::large_enum_variant, reason = "lebt nur für die Dauer einer Zeile")]
    enum ErgebnisRow;

    /// Software, die die Datei geschrieben hat.
    "ERZEUGER" as ErzeugerRow, spec "S. 39" {
        /// Name der erzeugenden Software.
        software: "software" => Text, required;
        /// Versionskennung der Software.
        version: "version" => Text, required;
        /// E-Mail-Adresse des Software-Herstellers.
        kontakt: "kontakt" => Text, required;
    }
    /// Eckdaten der Veranstaltung.
    "VERANSTALTUNG" as VeranstaltungRow, spec "S. 39" {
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
    "VERANSTALTER" as VeranstalterRow, spec "S. 39" {
        /// Name des Veranstalters.
        name_des_veranstalters: "nameDesVeranstalters" => Text, required;
    }
    /// Ausrichter mit Ansprechperson.
    "AUSRICHTER" as AusrichterRow, spec "S. 40" {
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
        land: "land" => Text;
        /// Telefonnummer.
        telefon: "telefon" => Text;
        /// Faxnummer.
        fax: "fax" => Text;
        /// E-Mail-Adresse.
        email: "email" => Text, required;
    }
    /// Ein Wettkampfabschnitt.
    "ABSCHNITT" as AbschnittRow, spec "S. 40" {
        /// Nummer des Abschnitts, maximal zweistellig.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Datum, an dem der Abschnitt stattfindet.
        abschnittsdatum: "abschnittsdatum" => Datum, required;
        /// Uhrzeit, zu der der Abschnitt beginnt.
        anfangszeit: "anfangszeit" => Uhrzeit, required;
        /// J, wenn die Zeit relativ zum Ende des Vorabschnitts zu verstehen ist.
        relative_angabe: "relativeAngabe" => JaNein, default("N");
    }
    /// Ein Einsatz im Kampfgericht.
    "KAMPFGERICHT" as KampfgerichtRow, spec "S. 40" {
        /// Nummer des Abschnitts.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Funktion im Kampfgericht.
        position: "position" => Kampfrichterposition, required;
        /// Name und Vorname.
        name_kampfrichter: "nameKampfrichter" => Text, required;
        /// Verein der Kampfrichterin oder des Kampfrichters.
        verein_des_kampfrichters: "vereinDesKampfrichters" => Text, required;
    }
    /// Ein Wettkampf.
    "WETTKAMPF" as WettkampfRow, spec "S. 42" {
        /// Nummer des Wettkampfes, maximal dreistellig.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Nummer des Abschnitts.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Anzahl der Starter; bei Staffeln die Zahl der Teilnehmenden.
        anzahl_starter: "anzahlStarter" => u16;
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
    "WERTUNG" as WertungRow, spec "S. 43" {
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
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers.since(Dsv8), Gemischt];
        /// Textliche Bezeichnung der Wertung.
        wertungsname: "wertungsname" => Text, required;
    }
    /// Ein teilnehmender Verein.
    "VEREIN" as VereinRow, spec "S. 43" {
        /// Name des Vereins.
        vereinsbezeichnung: "vereinsbezeichnung" => Text, required;
        /// Vierstellige Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen.
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999);
        /// Kennzahl des Landesschwimmverbands; 0 bei ausländischen Vereinen, 99 bei Auswahlmannschaften.
        landesschwimmverband: "landesschwimmverband" => u16, required, range(0..=99);
        /// WA-Nationenkürzel, dreistellig.
        nationenkuerzel: "nationenkuerzel" => Text, required;
    }
    /// Einzelergebnis im Protokoll, je Wertung eine Zeile.
    "PNERGEBNIS" as PnergebnisRow, spec "S. 45" {
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Kennung der Wertung.
        wertungs_id: "wertungsId" => u32, required;
        /// Erreichte Platzierung; bei gesetztem Grund der Nichtwertung muss hier 0 stehen.
        platz: "platz" => u32, required, none("0");
        /// Grund, warum das Ergebnis nicht gewertet wird.
        grund_der_nichtwertung: "grundDerNichtwertung" => Nichtwertung;
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Sechsstellige DSV-ID; 0 wenn unbekannt.
        dsv_id: "dsvId" => u32, required, none("0");
        /// Veranstaltungsweit eindeutige Kennung der Person.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Vierstelliger Jahrgang.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// Name des Vereins.
        verein: "verein" => Text, required;
        /// Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen.
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999);
        /// Erreichte Endzeit; bei Nichtwertung 00:00:00,00.
        endzeit: "endzeit" => Zeit, required, none("00:00:00,00");
        /// Erläuterung zur Disqualifikation.
        disqualifikationsbemerkung: "disqualifikationsbemerkung" => Text;
        /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
        erhoehtes_nachtraegliches_meldegeld: "erhoehtesNachtraeglichesMeldegeld" => Enm;
        /// WA-Nationenkürzel; leer wenn unbekannt.
        nationalitaet_1: "nationalitaet1" => Text;
        /// Zweite Staatsangehörigkeit.
        nationalitaet_2: "nationalitaet2" => Text;
        /// Dritte Staatsangehörigkeit.
        nationalitaet_3: "nationalitaet3" => Text;
    }
    /// Zwischenzeit eines Einzelstarts.
    "PNZWISCHENZEIT" as PnzwischenzeitRow, spec "S. 46" {
        /// Kennung der Person, definiert in PNERGEBNIS.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Zurückgelegte Strecke in Metern.
        distanz: "distanz" => u32, required;
        /// Zwischenzeit bei dieser Distanz.
        zwischenzeit: "zwischenzeit" => Zeit, required;
    }
    /// Reaktionszeit eines Einzelstarts.
    "PNREAKTION" as PnreaktionRow, spec "S. 46" {
        /// Kennung der Person, definiert in PNERGEBNIS.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Vorzeichen der Reaktionszeit.
        art: "art" => Vorzeichen, default("+");
        /// Gemessene Reaktionszeit.
        reaktionszeit: "reaktionszeit" => Zeit, required;
    }
    /// Staffelergebnis im Protokoll, je Wertung eine Zeile.
    "STERGEBNIS" as StergebnisRow, spec "S. 47" {
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Kennung der Wertung.
        wertungs_id: "wertungsId" => u32, required;
        /// Erreichte Platzierung; bei gesetztem Grund der Nichtwertung muss hier 0 stehen.
        platz: "platz" => u32, required, none("0");
        /// Grund, warum das Ergebnis nicht gewertet wird.
        grund_der_nichtwertung: "grundDerNichtwertung" => Nichtwertung;
        /// Laufende Nummer der Mannschaft des Vereins.
        nummer_der_mannschaft: "nummerDerMannschaft" => u32, required;
        /// Veranstaltungsweit eindeutige Kennung der Staffel.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Name des Vereins.
        verein: "verein" => Text, required;
        /// Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen.
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999);
        /// Erreichte Endzeit; bei Nichtwertung 00:00:00,00.
        endzeit: "endzeit" => Zeit, required, none("00:00:00,00");
        /// Startnummer der disqualifizierten Person innerhalb der Staffel.
        startnummer_disqualifiziert: "startnummerDisqualifiziert" => u8;
        /// Erläuterung zur Disqualifikation.
        disqualifikationsbemerkung: "disqualifikationsbemerkung" => Text;
        /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
        erhoehtes_nachtraegliches_meldegeld: "erhoehtesNachtraeglichesMeldegeld" => Enm;
    }
    /// Ein Mitglied einer Staffel.
    "STAFFELPERSON" as StaffelpersonRow, spec "S. 48" {
        /// Kennung der Staffel, definiert in STERGEBNIS.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Sechsstellige DSV-ID; 0 wenn unbekannt.
        dsv_id: "dsvId" => u32, required, none("0");
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Vierstelliger Jahrgang.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// WA-Nationenkürzel.
        nationalitaet_1: "nationalitaet1" => Text;
        /// Zweite Staatsangehörigkeit.
        nationalitaet_2: "nationalitaet2" => Text;
        /// Dritte Staatsangehörigkeit.
        nationalitaet_3: "nationalitaet3" => Text;
    }
    /// Zwischenzeit einer Staffel.
    "STZWISCHENZEIT" as StzwischenzeitRow, spec "S. 49" {
        /// Kennung der Staffel.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
        /// Zurückgelegte Strecke in Metern.
        distanz: "distanz" => u32, required;
        /// Zwischenzeit bei dieser Distanz.
        zwischenzeit: "zwischenzeit" => Zeit, required;
    }
    /// Ablösezeit in einer Staffel.
    "STABLOESE" as StabloeseRow, spec "S. 49" {
        /// Kennung der Staffel.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
        /// Vorzeichen der Ablösezeit.
        art: "art" => Vorzeichen, default("+");
        /// Gemessene Ablösezeit.
        reaktionszeit: "reaktionszeit" => Zeit, required;
    }
    /// Eine Person des Vereins.
    "PERSON" as PersonRow, spec "S. 32" {
        /// Name und Vorname.
        name: "name" => Text, required;
        /// DSV-Identifikationsnummer.
        dsv_id: "dsvId" => u32, required, none("0");
        /// Kennung der Person innerhalb dieser Veranstaltung.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Geschlecht.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Geburtsjahrgang, vierstellig.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// Erste Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_1: "nationalitaet1" => Text;
        /// Zweite Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_2: "nationalitaet2" => Text;
        /// Dritte Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_3: "nationalitaet3" => Text;
    }
    /// Einzelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile.
    "PERSONENERGEBNIS" as PersonenergebnisRow, spec "S. 32" {
        /// Kennung der Person innerhalb dieser Veranstaltung.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Kennung der Wertung innerhalb dieser Veranstaltung.
        wertungs_id: "wertungsId" => u32, required;
        /// Erreichter Platz; bei gesetztem Grund der Nichtwertung muss hier 0 stehen.
        platz: "platz" => u32, required, none("0");
        /// Geschwommene Endzeit.
        endzeit: "endzeit" => Zeit, required, none("00:00:00,00");
        /// Grund, aus dem das Ergebnis nicht gewertet wird.
        grund_der_nichtwertung: "grundDerNichtwertung" => Nichtwertung;
        /// Erläuterung zur Disqualifikation.
        disqualifikationsbemerkung: "disqualifikationsbemerkung" => Text;
        /// Kennzeichen für erhöhtes oder nachträgliches Meldegeld.
        erhoehtes_nachtraegliches_meldegeld: "erhoehtesNachtraeglichesMeldegeld" => Enm;
    }
    /// Eine Staffel des Vereins.
    "STAFFEL" as StaffelRow, spec "S. 34" {
        /// Nummer der Mannschaft innerhalb des Vereins.
        nummer_der_mannschaft: "nummerDerMannschaft" => u32, required;
        /// Kennung der Staffel innerhalb dieser Veranstaltung.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Art der Wertungsklasse.
        wertungsklasse_typ: "wertungsklasseTyp" => Klassentyp, required;
        /// Untere Grenze des Jahrgangs oder der Altersklasse.
        mindest_jg_ak: "mindestJgAk" => JgAk, required;
        /// Obere Grenze; ohne Angabe gilt der Wert von mindestJgAk.
        maximal_jg_ak: "maximalJgAk" => JgAk;
    }
    /// Staffelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile.
    "STAFFELERGEBNIS" as StaffelergebnisRow, spec "S. 35" {
        /// Kennung der Staffel innerhalb dieser Veranstaltung.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Kennung der Wertung innerhalb dieser Veranstaltung.
        wertungs_id: "wertungsId" => u32, required;
        /// Erreichter Platz; bei gesetztem Grund der Nichtwertung muss hier 0 stehen.
        platz: "platz" => u32, required, none("0");
        /// Geschwommene Endzeit.
        endzeit: "endzeit" => Zeit, required, none("00:00:00,00");
        /// Grund, aus dem das Ergebnis nicht gewertet wird.
        grund_der_nichtwertung: "grundDerNichtwertung" => Nichtwertung;
        /// Startnummer der disqualifizierten Person; 0 bei allgemeinem Disqualifikationsgrund.
        startnummer_disqualifiziert: "startnummerDisqualifiziert" => u8;
        /// Erläuterung zur Disqualifikation.
        disqualifikationsbemerkung: "disqualifikationsbemerkung" => Text;
        /// Kennzeichen für erhöhtes oder nachträgliches Meldegeld.
        erhoehtes_nachtraegliches_meldegeld: "erhoehtesNachtraeglichesMeldegeld" => Enm;
    }
}

/// Protokoll mit den Ergebnissen aller Vereine.
pub(crate) static WETTKAMPFERGEBNISLISTE: ListDef = ListDef {
    listenart: Wettkampfergebnisliste,
    elements: &[
        Occurrence::once::<ErzeugerRow>(),
        Occurrence::once::<VeranstaltungRow>(),
        Occurrence::once::<VeranstalterRow>(),
        Occurrence::once::<AusrichterRow>(),
        Occurrence::many::<AbschnittRow>(1),
        Occurrence::many::<KampfgerichtRow>(0),
        Occurrence::many::<WettkampfRow>(1),
        Occurrence::many::<WertungRow>(1),
        Occurrence::many::<VereinRow>(1),
        Occurrence::many::<PnergebnisRow>(0),
        Occurrence::many::<PnzwischenzeitRow>(0),
        Occurrence::many::<PnreaktionRow>(0),
        Occurrence::many::<StergebnisRow>(0),
        Occurrence::many::<StaffelpersonRow>(0),
        Occurrence::many::<StzwischenzeitRow>(0),
        Occurrence::many::<StabloeseRow>(0),
    ],
};

/// Ergebnisse eines einzelnen Vereins.
pub(crate) static VEREINSERGEBNISLISTE: ListDef = ListDef {
    listenart: Listenart::Vereinsergebnisliste,
    elements: &[
        Occurrence::once::<ErzeugerRow>(),
        Occurrence::once::<VeranstaltungRow>(),
        Occurrence::once::<VeranstalterRow>(),
        Occurrence::once::<AusrichterRow>(),
        Occurrence::many::<AbschnittRow>(1),
        Occurrence::many::<KampfgerichtRow>(0),
        Occurrence::many::<WettkampfRow>(1),
        Occurrence::many::<WertungRow>(1),
        Occurrence::once::<VereinRow>(),
        Occurrence::many::<PersonRow>(0),
        Occurrence::many::<PersonenergebnisRow>(0),
        Occurrence::many::<PnzwischenzeitRow>(0),
        Occurrence::many::<PnreaktionRow>(0),
        Occurrence::many::<StaffelRow>(0),
        Occurrence::many::<StaffelpersonRow>(0),
        Occurrence::many::<StaffelergebnisRow>(0),
        Occurrence::many::<StzwischenzeitRow>(0),
        Occurrence::many::<StabloeseRow>(0),
    ],
};
