//! Deutsche Bezeichnungen der Felder für die Meldungstexte.

/// Wie ein Feld der Norm im Satz heißt; ohne Eintrag sein Name selbst.
#[rustfmt::skip]
pub(super) fn field(name: &str) -> &str {
    match name {
        "abschnittsdatum" => "Datum des Abschnitts",
        "abschnittsnr" => "Nummer des Abschnitts",
        "abschnittsnummer" => "Nummer des Abschnitts",
        "altersklasse" => "Altersklasse",
        "anfangszeit" => "Anfangszeit",
        "anmerkungen" => "Anmerkungen",
        "anzahlStarter" => "Zahl der Teilnehmenden",
        "art" => "Art",
        "ausuebung" => "Ausübung",
        "bahnlaenge" => "Bahnlänge",
        "betrag" => "Betrag",
        "bic" => "BIC",
        "datum" => "Datum",
        "dbsId" => "DBS-ID",
        "disqualifikationsbemerkung" => "Bemerkung zur Disqualifikation",
        "distanz" => "Distanz",
        "dsvId" => "DSV-ID",
        "einlass" => "Einlass",
        "einsatzwunsch" => "Einsatzwunsch",
        "einzelstrecke" => "Strecke",
        "email" => "E-Mail",
        "endzeit" => "Endzeit",
        "erhoehtesNachtraeglichesMeldegeld" => "Erhöhtes nachträgliches Meldegeld",
        "exceptions" => "Exceptions",
        "fax" => "Fax",
        "geschlecht" => "Geschlecht",
        "grundDerNichtwertung" => "Grund der Nichtwertung",
        "hinweis" => "Hinweis",
        "iban" => "IBAN",
        "internetadresse" => "Internetadresse",
        "ipcId" => "IPC-ID",
        "jahrgang" => "Jahrgang",
        "kampfrichtergruppe" => "Kampfrichtergruppe",
        "kampfrichtersitzung" => "Kampfrichtersitzung",
        "kontakt" => "Kontakt",
        "kontoinhaber" => "Kontoinhaber",
        "land" => "Land",
        "landesschwimmverband" => "Landesschwimmverband",
        "lastschrift" => "Lastschrift",
        "listart" => "Listenart",
        "maximalJgAk" => "Obere Grenze der Wertungsklasse",
        "meldegeldTyp" => "Art des Meldegelds",
        "meldezeit" => "Meldezeit",
        "mindestJgAk" => "Untere Grenze der Wertungsklasse",
        "nachweisBis" => "Ende des Nachweiszeitraums",
        "nachweisVon" => "Beginn des Nachweiszeitraums",
        "name" => "Name",
        "nameDerBank" => "Name der Bank",
        "nameDerStaffel" => "Name der Staffel",
        "nameDesAusrichters" => "Name des Ausrichters",
        "nameDesVeranstalters" => "Name des Veranstalters",
        "nameKampfrichter" => "Name",
        "nameSchwimmhalle" => "Name der Schwimmhalle",
        "nationalitaet1" => "Erste Nationalität",
        "nationalitaet2" => "Zweite Nationalität",
        "nationalitaet3" => "Dritte Nationalität",
        "nationenkuerzel" => "Nationenkürzel",
        "nummerDerMannschaft" => "Nummer der Mannschaft",
        "nummerKampfrichter" => "Nummer der Kampfrichtermeldung",
        "nummerTrainer" => "Nummer der Trainermeldung",
        "ort" => "Ort",
        "pflichtzeit" => "Pflichtzeit",
        "platz" => "Platz",
        "plz" => "Postleitzahl",
        "position" => "Position",
        "qualifikationswettkampfart" => "Art des Qualifikationswettkampfs",
        "qualifikationswettkampfnr" => "Nummer des Qualifikationswettkampfs",
        "reaktionszeit" => "Reaktionszeit",
        "relativeAngabe" => "Relative Angabe",
        "software" => "Software",
        "startklasse" => "Startklasse",
        "startklasseBrust" => "Startklasse Brust",
        "startklasseLagen" => "Startklasse Lagen",
        "startnummer" => "Position in der Staffel",
        "startnummerDisqualifiziert" => "Position der disqualifizierten Person",
        "strasse" => "Straße",
        "technik" => "Technik",
        "telefon" => "Telefon",
        "uhrzeit" => "Uhrzeit",
        "veranstaltungsId" => "Kennung der Person",
        "veranstaltungsIdStaffel" => "Kennung der Staffel",
        "veranstaltungsbezeichnung" => "Name der Veranstaltung",
        "veranstaltungsort" => "Ort der Veranstaltung",
        "verein" => "Verein",
        "vereinDesKampfrichters" => "Verein",
        "vereinsbezeichnung" => "Name des Vereins",
        "vereinskennzahl" => "Vereinskennzahl",
        "version" => "Version",
        "wertungsId" => "Kennung der Wertung",
        "wertungsklasseTyp" => "Art der Wertungsklasse",
        "wertungsname" => "Name der Wertung",
        "wettkampfart" => "Wettkampfart",
        "wettkampfnr" => "Wettkampfnummer",
        "wettkampfnummer" => "Wettkampfnummer",
        "zeitmessung" => "Zeitmessung",
        "zuordnungBestenliste" => "Zuordnung zur Bestenliste",
        "zwischenzeit" => "Zwischenzeit",
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Listenart, list_def};

    #[test]
    fn jedes_feld_hat_eine_bezeichnung() {
        for listenart in Listenart::ALL {
            for occurrence in list_def(listenart).map_or(&[][..], |list| list.elements) {
                for def in occurrence.def.fields {
                    assert_ne!(field(def.name), def.name, "{}", occurrence.def.name);
                }
            }
        }
    }
}
