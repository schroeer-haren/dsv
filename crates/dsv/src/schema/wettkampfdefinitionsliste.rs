//! Elemente der Wettkampfdefinitionsliste, der Ausschreibung.
//!
//! Kopf, Wettkämpfe und Wertungen stehen in [`common`](super::common).

use super::Format::{Ab1900, Geldbetrag, Nation};
use super::Version::Dsv8;
use super::codes::{Geschlecht, Klassentyp, Meldegeldtyp, Nachweisbahn, Wettkampfart};
pub(crate) use super::common::{
    AusrichterRow, ErzeugerRow, VeranstalterRow, VeranstaltungRow, WertungRow, WettkampfRow,
};
use super::{
    Allowed, Cell, ElementDef, FieldDef, FieldType, JaNein, JgAk, ListDef, Listenart, Occurrence,
    ReadCells, Row, Text, WriteCells,
};
use crate::value::{Betrag, Datum, Uhrzeit, Zeit};

elements! {
    /// Schwimmhalle mit Anschrift.
    "VERANSTALTUNGSORT" as VeranstaltungsortRow, spec "S. 8" {
        /// Name der Schwimmhalle.
        name_schwimmhalle: "nameSchwimmhalle" => Text, required;
        /// Straße.
        strasse: "strasse" => Text;
        /// Postleitzahl.
        plz: "plz" => Text;
        /// Ort.
        ort: "ort" => Text, required;
        /// WA-Nationenkürzel, dreistellig.
        land: "land" => Text, required, format(Nation);
        /// Telefonnummer.
        telefon: "telefon" => Text;
        /// Faxnummer.
        fax: "fax" => Text;
        /// E-Mail-Adresse.
        email: "email" => Text;
    }
    /// Wo die Ausschreibung im Netz steht. Die Zeile muss da sein, auch wenn die Adresse fehlt.
    "AUSSCHREIBUNGIMNETZ" as AusschreibungimnetzRow, spec "S. 9" {
        /// Internetadresse der Ausschreibung.
        internetadresse: "internetadresse" => Text;
    }
    /// Wohin die Meldungen gehen.
    "MELDEADRESSE" as MeldeadresseRow, spec "S. 9" {
        /// Name und Vorname der Person, die die Meldungen annimmt.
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
    /// Ende der Meldefrist.
    "MELDESCHLUSS" as MeldeschlussRow, spec "S. 9" {
        /// Datum des Meldeschlusses.
        datum: "datum" => Datum, required;
        /// Uhrzeit des Meldeschlusses.
        uhrzeit: "uhrzeit" => Uhrzeit, required;
    }
    /// Konto für die Meldegelder. Steht nicht zusammen mit `LASTSCHRIFT`.
    "BANKVERBINDUNG" as BankverbindungRow, spec "S. 10" {
        /// Name der Bank.
        name_der_bank: "nameDerBank" => Text;
        /// IBAN für die Überweisung der Meldegelder.
        iban: "iban" => Text, required;
        /// BIC.
        bic: "bic" => Text;
        /// Name der Person oder des Vereins, dem das Konto gehört.
        kontoinhaber: "kontoinhaber" => Text, required, since(Dsv8);
    }
    /// Einzug der Meldegelder per Lastschrift. Steht nicht zusammen mit `BANKVERBINDUNG`.
    "LASTSCHRIFT" as LastschriftRow, spec "S. 10" {
        /// J, wenn die Meldegelder ausschließlich per Lastschrift eingezogen werden.
        hinweis: "hinweis" => JaNein, default("N");
    }
    /// Hinweise, für die es kein eigenes Element gibt.
    "BESONDERES" as BesonderesRow, spec "S. 10" {
        /// Freier Text, etwa zu besonderen Wertungen.
        anmerkungen: "anmerkungen" => Text, required;
    }
    /// In welchem Zeitraum und auf welcher Bahn Pflichtzeiten erreicht sein müssen.
    "NACHWEIS" as NachweisRow, spec "S. 10" {
        /// Erster Tag, an dem eine nachgewiesene Zeit geschwommen sein darf.
        nachweis_von: "nachweisVon" => Datum, required;
        /// Letzter Tag, an dem eine nachgewiesene Zeit geschwommen sein darf.
        nachweis_bis: "nachweisBis" => Datum;
        /// Bahnlänge, auf der nachgewiesene Zeiten zählen.
        bahnlaenge: "bahnlaenge" => Nachweisbahn, required;
    }
    /// Ein Wettkampfabschnitt, hier auch mit Einlass und Kampfrichtersitzung.
    "ABSCHNITT" as AbschnittRow, spec "S. 10" {
        /// Nummer des Abschnitts, maximal zweistellig.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Datum, an dem der Abschnitt stattfindet.
        abschnittsdatum: "abschnittsdatum" => Datum, required, format(Ab1900);
        /// Uhrzeit des Einlasses.
        einlass: "einlass" => Uhrzeit;
        /// Uhrzeit der Kampfrichtersitzung.
        kampfrichtersitzung: "kampfrichtersitzung" => Uhrzeit;
        /// Uhrzeit, zu der der Abschnitt beginnt.
        anfangszeit: "anfangszeit" => Uhrzeit, required;
        /// J, wenn die drei Uhrzeiten den Abstand zum vorherigen Abschnitt angeben.
        relative_angabe: "relativeAngabe" => JaNein, default("N");
    }
    /// Zeit, die für einen Start in einer Wertungsklasse nachzuweisen ist.
    "PFLICHTZEIT" as PflichtzeitRow, spec "S. 14" {
        /// Nummer des Wettkampfes, maximal dreistellig.
        wettkampfnr: "wettkampfnr" => u16, required, range(0..=999);
        /// Art des Wettkampfes.
        wettkampfart: "wettkampfart" => Wettkampfart[
            Vorlauf, Zwischenlauf, Finale, Entscheidung, Ausschwimmen.gap(), Nachschwimmen.gap()
        ], required;
        /// Art der Wertungsklasse.
        wertungsklasse_typ: "wertungsklasseTyp" => Klassentyp, required;
        /// Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.
        mindest_jg_ak: "mindestJgAk" => JgAk, required;
        /// Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk.
        maximal_jg_ak: "maximalJgAk" => JgAk;
        /// Die nachzuweisende Zeit.
        pflichtzeit: "pflichtzeit" => Zeit, required;
        /// Geschlecht, für das die Pflichtzeit gilt; ohne Angabe gilt sie für alle.
        geschlecht: "geschlecht" => Geschlecht[Maennlich, Weiblich, Divers];
    }
    /// Ein Posten der Meldegelder.
    "MELDEGELD" as MeldegeldRow, spec "S. 15" {
        /// Wofür der Betrag erhoben wird. Die Pauschale gilt in DSV7 je Meldung, ab DSV8 je Verein.
        meldegeld_typ: "meldegeldTyp" => Meldegeldtyp, required, any_case;
        /// Betrag in Euro.
        betrag: "betrag" => Betrag, required, format(Geldbetrag);
        /// Nummer des Wettkampfes; Pflicht beim Meldegeld für einen einzelnen Wettkampf.
        wettkampfnr: "wettkampfnr" => u16, range(0..=999);
    }
}

rows! {
    /// Eine Zeile der Wettkampfdefinitionsliste.
    #[allow(clippy::large_enum_variant, reason = "lebt nur für die Dauer einer Zeile")]
    enum DefinitionRow {
        ErzeugerRow, VeranstaltungRow, VeranstaltungsortRow, AusschreibungimnetzRow,
        VeranstalterRow, AusrichterRow, MeldeadresseRow, MeldeschlussRow, BankverbindungRow,
        LastschriftRow, BesonderesRow, NachweisRow, AbschnittRow, WettkampfRow, WertungRow,
        PflichtzeitRow, MeldegeldRow,
    }
}

/// Ausschreibung einer Veranstaltung.
pub(crate) static WETTKAMPFDEFINITIONSLISTE: ListDef = ListDef {
    listenart: Listenart::Wettkampfdefinitionsliste,
    elements: &[
        Occurrence::once::<ErzeugerRow>(),
        Occurrence::once::<VeranstaltungRow>(),
        Occurrence::once::<VeranstaltungsortRow>(),
        Occurrence::once::<AusschreibungimnetzRow>(),
        Occurrence::once::<VeranstalterRow>(),
        Occurrence::once::<AusrichterRow>(),
        Occurrence::once::<MeldeadresseRow>(),
        Occurrence::once::<MeldeschlussRow>(),
        Occurrence::at_most_once::<BankverbindungRow>(),
        Occurrence::at_most_once::<LastschriftRow>().since(Dsv8),
        Occurrence::at_most_once::<BesonderesRow>(),
        Occurrence::at_most_once::<NachweisRow>(),
        Occurrence::many::<AbschnittRow>(1),
        Occurrence::many::<WettkampfRow>(1),
        Occurrence::many::<WertungRow>(1),
        Occurrence::many::<PflichtzeitRow>(0),
        Occurrence::many::<MeldegeldRow>(1),
    ],
};
