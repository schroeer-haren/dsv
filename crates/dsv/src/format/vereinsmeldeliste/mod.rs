//! Vereinsmeldeliste: Zeilen ↔ [`Vereinsmeldeliste`](crate::Vereinsmeldeliste).

mod read;
mod write;

pub(crate) use read::read;
pub(crate) use write::write;

/// Feldname im Modell zu einem Feld der Norm. `^` meint den Besitzer der Stelle, die zur
/// Zeile gehört.
pub(crate) fn model_field(element: &str, field: &str) -> Option<&'static str> {
    Some(match (element, field) {
        ("ERZEUGER", "software") => "software",
        ("ERZEUGER", "version") => "version",
        ("ERZEUGER", "kontakt") => "kontakt",
        ("VERANSTALTUNG", "veranstaltungsbezeichnung") => "bezeichnung",
        ("VERANSTALTUNG", "veranstaltungsort") | ("ANSPRECHPARTNER", "ort") => "ort",
        ("VERANSTALTUNG", "bahnlaenge") => "bahnlaenge",
        ("VERANSTALTUNG", "zeitmessung") => "zeitmessung",
        ("ABSCHNITT", "abschnittsnr")
        | ("WETTKAMPF", "wettkampfnr")
        | ("KARIMELDUNG", "nummerKampfrichter")
        | ("TRAINER", "nummerTrainer") => "nummer",
        ("ABSCHNITT", "abschnittsdatum") => "datum",
        ("ABSCHNITT", "anfangszeit") => "anfangszeit",
        ("ABSCHNITT", "relativeAngabe") => "relativ",
        ("WETTKAMPF", "wettkampfart") => "art",
        ("WETTKAMPF", "abschnittsnr") | ("KARIABSCHNITT", "abschnittsnummer") => "abschnitt",
        ("WETTKAMPF", "anzahlStarter") => "strecke.starter",
        ("WETTKAMPF", "einzelstrecke") => "strecke.meter",
        ("WETTKAMPF", "technik") => "technik",
        ("WETTKAMPF", "ausuebung") => "ausuebung",
        ("WETTKAMPF" | "KARIMELDUNG" | "TRAINER" | "PNMELDUNG", "geschlecht") => "geschlecht",
        ("WETTKAMPF", "qualifikationswettkampfnr") => "qualifikation.nummer",
        ("WETTKAMPF", "qualifikationswettkampfart") => "qualifikation.art",
        ("VEREIN", "vereinsbezeichnung")
        | ("ANSPRECHPARTNER" | "KARIMELDUNG" | "TRAINER" | "PNMELDUNG", "name")
        | ("STMELDUNG", "nameDerStaffel") => "name",
        ("VEREIN", "vereinskennzahl") => "kennzahl",
        ("VEREIN", "landesschwimmverband") => "landesverband",
        ("VEREIN", "nationenkuerzel") => "nation",
        ("VEREIN", "lastschrift") => "lastschrift",
        ("ANSPRECHPARTNER", "strasse") => "strasse",
        ("ANSPRECHPARTNER", "plz") => "plz",
        ("ANSPRECHPARTNER", "land") => "land",
        ("ANSPRECHPARTNER", "telefon") => "telefon",
        ("ANSPRECHPARTNER", "fax") => "fax",
        ("ANSPRECHPARTNER", "email") => "email",
        ("KARIMELDUNG", "kampfrichtergruppe") => "gruppe",
        ("KARIABSCHNITT", "nummerKampfrichter") => "^nummer",
        ("KARIABSCHNITT", "einsatzwunsch") => "wunsch",
        ("PNMELDUNG", "dsvId") => "dsvId",
        ("PNMELDUNG", "veranstaltungsId") | ("STMELDUNG", "veranstaltungsIdStaffel") => "id",
        ("PNMELDUNG", "jahrgang") => "jahrgang",
        ("PNMELDUNG", "altersklasse") => "altersklasse",
        ("PNMELDUNG", "nummerTrainer") => "trainer",
        ("PNMELDUNG", "nationalitaet1" | "nationalitaet2" | "nationalitaet3") => "nationen",
        ("HANDICAP" | "STARTPN", "veranstaltungsId") | ("STARTST", "veranstaltungsIdStaffel") => {
            "^id"
        }
        ("HANDICAP", "dbsId") => "dbsId",
        ("HANDICAP", "ipcId") => "ipcId",
        ("HANDICAP", "startklasse") => "startklasse",
        ("HANDICAP", "startklasseBrust") => "brust",
        ("HANDICAP", "startklasseLagen") => "lagen",
        ("HANDICAP", "exceptions") => "exceptions",
        ("STARTPN" | "STARTST", "wettkampfnummer") => "wettkampf",
        ("STARTPN" | "STARTST", "meldezeit") => "meldezeit",
        ("STMELDUNG", "nummerDerMannschaft") => "mannschaft",
        ("STMELDUNG", "wertungsklasseTyp") => "klasse.typ",
        ("STMELDUNG", "mindestJgAk") => "klasse.von",
        ("STMELDUNG", "maximalJgAk") => "klasse.bis",
        ("STAFFELPERSON", "veranstaltungsIdStaffel") => "^^id",
        ("STAFFELPERSON", "wettkampfnummer") => "^wettkampf",
        ("STAFFELPERSON", "veranstaltungsId") => "person",
        ("STAFFELPERSON", "startnummer") => "position",
        _ => return None,
    })
}
