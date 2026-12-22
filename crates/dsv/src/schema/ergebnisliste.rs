//! Elemente der beiden Ergebnislisten.
//!
//! Was auch andere Listenarten so benutzen, steht in [`common`](super::common). Die Zeiten sind
//! in beiden Ergebnislisten gleich gebaut und stehen nur einmal hier. Verschieden sind die
//! Ergebniszeilen: Das Protokoll wiederholt Person und Verein in jeder Zeile, die Vereinsliste
//! führt sie einmal.

use super::Format::{DsvId, Landesverband, Nation, Vierstellig};
use super::Listenart::Wettkampfergebnisliste;
use super::codes::{Enm, Geschlecht, Kampfrichterposition, Klassentyp, Nichtwertung, Wettkampfart};
pub(crate) use super::common::{
    AbschnittRow, AusrichterRow, ErzeugerRow, VeranstalterRow, VeranstaltungRow, WertungRow,
    WettkampfRow,
};
use super::{
    Allowed, Cell, ElementDef, FieldDef, FieldType, JgAk, Kennzahl, ListDef, Listenart, Occurrence,
    ReadCells, Row, Sechsstellig, Text, Vorzeichen, WriteCells,
};
use crate::value::Zeit;

elements! {
    /// Ein Einsatz im Kampfgericht.
    "KAMPFGERICHT" as KampfgerichtRow, spec "S. 27, 40" {
        /// Nummer des Abschnitts.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Funktion im Kampfgericht.
        position: "position" => Kampfrichterposition, required;
        /// Name und Vorname.
        name_kampfrichter: "nameKampfrichter" => Text, required;
        /// Verein der Kampfrichterin oder des Kampfrichters.
        verein_des_kampfrichters: "vereinDesKampfrichters" => Text, required;
    }
    /// Ein teilnehmender Verein.
    "VEREIN" as VereinRow, spec "S. 30, 43" {
        /// Name des Vereins.
        vereinsbezeichnung: "vereinsbezeichnung" => Text, required;
        /// Vierstellige Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen.
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999), format(Vierstellig);
        /// Kennzahl des Landesschwimmverbands; 0 bei ausländischen Vereinen, 99 bei Auswahlmannschaften.
        landesschwimmverband: "landesschwimmverband" => u16, required, range(0..=99), format(Landesverband);
        /// WA-Nationenkürzel, dreistellig.
        nationenkuerzel: "nationenkuerzel" => Text, required, format(Nation);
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
        dsv_id: "dsvId" => Sechsstellig, required, none("0"), format(DsvId);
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
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999), format(Vierstellig);
        /// Erreichte Endzeit; bei Nichtwertung 00:00:00,00.
        endzeit: "endzeit" => Zeit, required, none("00:00:00,00");
        /// Erläuterung zur Disqualifikation.
        disqualifikationsbemerkung: "disqualifikationsbemerkung" => Text;
        /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
        erhoehtes_nachtraegliches_meldegeld: "erhoehtesNachtraeglichesMeldegeld" => Enm;
        /// WA-Nationenkürzel; leer wenn unbekannt.
        nationalitaet_1: "nationalitaet1" => Text, format(Nation);
        /// Zweite Staatsangehörigkeit.
        nationalitaet_2: "nationalitaet2" => Text, format(Nation);
        /// Dritte Staatsangehörigkeit.
        nationalitaet_3: "nationalitaet3" => Text, format(Nation);
    }
    /// Zwischenzeit eines Einzelstarts.
    "PNZWISCHENZEIT" as PnzwischenzeitRow, spec "S. 33, 46" {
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
    "PNREAKTION" as PnreaktionRow, spec "S. 33, 46" {
        /// Kennung der Person, definiert in PNERGEBNIS.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// `-` vor dem Startsignal, `+` danach.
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
        vereinskennzahl: "vereinskennzahl" => Kennzahl, required, none("0"), range(0..=9999), format(Vierstellig);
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
    "STAFFELPERSON" as StaffelpersonRow, spec "S. 35, 48" {
        /// Kennung der Staffel, definiert in STERGEBNIS.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Name und Vorname.
        name: "name" => Text, required;
        /// Sechsstellige DSV-ID; 0 wenn unbekannt.
        dsv_id: "dsvId" => Sechsstellig, required, none("0"), format(DsvId);
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
        /// Geschlecht der Person.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Vierstelliger Jahrgang.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// WA-Nationenkürzel.
        nationalitaet_1: "nationalitaet1" => Text, format(Nation);
        /// Zweite Staatsangehörigkeit.
        nationalitaet_2: "nationalitaet2" => Text, format(Nation);
        /// Dritte Staatsangehörigkeit.
        nationalitaet_3: "nationalitaet3" => Text, format(Nation);
    }
    /// Zwischenzeit einer Staffel.
    "STZWISCHENZEIT" as StzwischenzeitRow, spec "S. 36, 49" {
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
    "STABLOESE" as StabloeseRow, spec "S. 37, 49" {
        /// Kennung der Staffel.
        veranstaltungs_id_staffel: "veranstaltungsIdStaffel" => u32, required;
        /// Nummer des Wettkampfes.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart, required;
        /// Startnummer innerhalb der Staffel.
        startnummer: "startnummer" => u8, required;
        /// `-` für eine negative, `+` für eine positive Zeit.
        art: "art" => Vorzeichen, default("+");
        /// Gemessene Ablösezeit.
        reaktionszeit: "reaktionszeit" => Zeit, required;
    }
    /// Eine Person des Vereins.
    "PERSON" as PersonRow, spec "S. 32" {
        /// Name und Vorname.
        name: "name" => Text, required;
        /// DSV-Identifikationsnummer.
        dsv_id: "dsvId" => Sechsstellig, required, none("0"), format(DsvId);
        /// Kennung der Person innerhalb dieser Veranstaltung.
        veranstaltungs_id: "veranstaltungsId" => u32, required;
        /// Geschlecht.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers], required;
        /// Geburtsjahrgang, vierstellig.
        jahrgang: "jahrgang" => u16, required, range(1000..=9999);
        /// Altersklasse; die Norm beschreibt das Feld nicht.
        altersklasse: "altersklasse" => u16;
        /// Erste Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_1: "nationalitaet1" => Text, format(Nation);
        /// Zweite Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_2: "nationalitaet2" => Text, format(Nation);
        /// Dritte Staatsangehörigkeit, WA-Nationenkürzel.
        nationalitaet_3: "nationalitaet3" => Text, format(Nation);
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

rows! {
    /// Eine Zeile einer der beiden Ergebnislisten.
    #[allow(clippy::large_enum_variant, reason = "lebt nur für die Dauer einer Zeile")]
    enum ErgebnisRow {
        ErzeugerRow, VeranstaltungRow, VeranstalterRow, AusrichterRow, AbschnittRow,
        KampfgerichtRow, WettkampfRow, WertungRow, VereinRow, PnergebnisRow, PnzwischenzeitRow,
        PnreaktionRow, StergebnisRow, StaffelpersonRow, StzwischenzeitRow, StabloeseRow, PersonRow,
        PersonenergebnisRow, StaffelRow, StaffelergebnisRow,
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
