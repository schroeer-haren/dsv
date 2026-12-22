//! Codes der Norm mit Klartext und ihrem Namen in JSON und TypeScript.

use alloc::{borrow::ToOwned, string::String};

use super::Version::{self, Dsv8};
use super::{Allowed, FieldType};
use crate::diagnostic::DiagnosticCode;

codes! {
    /// Bahnlänge des Wettkampfbeckens.
    Bahnlaenge {
        "16" => Meter16, "16", "16⅔ m";
        "20" => Meter20, "20", "20 m";
        "25" => Meter25, "25", "25 m";
        "33" => Meter33, "33", "33⅓ m";
        "50" => Meter50, "50", "50 m";
        "FW" => Freiwasser, "freiwasser", "Freiwasser";
        "X" => Sonstige, "sonstige", "sonstige Bahnlänge";
    }

    /// Art der Zeitmessung.
    Zeitmessung {
        "HANDZEIT" => Handzeit, "handzeit", "Handzeit";
        "AUTOMATISCH" => Automatisch, "automatisch", "automatische Zeitmessung";
        "HALBAUTOMATISCH" => Halbautomatisch, "halbautomatisch", "halbautomatische Zeitmessung";
    }

    /// Schwimmart.
    Technik {
        "F" => Freistil, "freistil", "Freistil";
        "R" => Ruecken, "ruecken", "Rücken";
        "B" => Brust, "brust", "Brust";
        "S" => Schmetterling, "schmetterling", "Schmetterling";
        "L" => Lagen, "lagen", "Lagen";
        "X" => Sonderform, "sonderform", "beliebige Sonderform";
    }

    /// Welcher Teil der Schwimmart geschwommen wird.
    Ausuebung {
        "GL" => GanzeLage, "ganze-lage", "ganze Lage";
        "BE" => Beine, "beine", "Beine";
        "AR" => Arme, "arme", "Arme";
        "ST" => Start, "start", "Start";
        "WE" => Wende, "wende", "Wende";
        "GB" => Gleituebung, "gleituebung", "Gleitübung";
        "KB" => KicksBauchlage, "kicks-bauchlage", "Kicks Bauchlage", since Dsv8;
        "KR" => KicksRueckenlage, "kicks-rueckenlage", "Kicks Rückenlage", since Dsv8;
        "X" => Sonderform, "sonderform", "beliebige Sonderform";
    }

    /// Art eines Wettkampfs.
    Wettkampfart {
        "V" => Vorlauf, "vorlauf", "Vorlauf";
        "Z" => Zwischenlauf, "zwischenlauf", "Zwischenlauf";
        "F" => Finale, "finale", "Finale";
        "E" => Entscheidung, "entscheidung", "Entscheidung";
        "A" => Ausschwimmen, "ausschwimmen", "Ausschwimmen";
        "N" => Nachschwimmen, "nachschwimmen", "Nachschwimmen";
    }

    /// Geschlecht einer Person, eines Wettkampfs oder einer Wertung.
    Geschlecht {
        "M" => Maennlich, "maennlich", "männlich";
        "W" => Weiblich, "weiblich", "weiblich";
        "D" => Divers, "divers", "divers";
        "X" => Gemischt, "gemischt", "gemischt";
    }

    /// Zuordnung für die Auswertung der Bestenlisten.
    Bestenliste {
        "SW" => Standard, "standard", "Jugend und offene Klasse";
        "EW" => Vereinfacht, "vereinfacht", "vereinfachter Wettkampf";
        "PA" => Para, "para", "Para-Schwimmen";
        "MS" => Masters, "masters", "Masters";
        "KG" => Kindgerecht, "kindgerecht", "kindgerechter Wettkampf";
        "XX" => Andere, "andere", "andere";
    }

    /// Grund, aus dem ein Ergebnis nicht gewertet wird.
    Nichtwertung {
        "DS" => Disqualifikation, "disqualifikation", "Disqualifikation";
        "NA" => NichtAmStart, "nicht-am-start", "nicht am Start";
        "AB" => Abgemeldet, "abgemeldet", "vom Wettkampf abgemeldet";
        "AU" => Aufgegeben, "aufgegeben", "aufgegeben";
        "ZU" => Zeitueberschreitung, "zeitueberschreitung", "Zeitüberschreitung";
    }

    /// Kennzeichen zum erhöhten nachträglichen Meldegeld.
    Enm {
        "E" => NormErreicht, "norm-erreicht", "Norm erreicht";
        "F" => Faellig, "faellig", "erhöhtes Meldegeld fällig";
        "N" => Nachgewiesen, "nachgewiesen", "Norm nicht erreicht, aber nachgewiesen";
    }

    /// Aufgabe im Kampfgericht.
    Kampfrichterposition {
        "SCH" => Schiedsrichter, "schiedsrichter", "Schiedsrichter*in";
        "STA" => Starter, "starter", "Starter*in";
        "ZRO" => Zielrichterobmann, "zielrichterobmann", "Zielrichterobmann";
        "ZR" => Zielrichter, "zielrichter", "Zielrichter*in";
        "ZNO" => Zeitnehmerobmann, "zeitnehmerobmann", "Zeitnehmerobmann";
        "ZN" => Zeitnehmer, "zeitnehmer", "Zeitnehmer*in";
        "RZN" => Reservezeitnehmer, "reservezeitnehmer", "Reservezeitnehmer*in";
        "SR" => Schwimmrichter, "schwimmrichter", "Schwimmrichter*in";
        "WRO" => Wenderichterobmann, "wenderichterobmann", "Wenderichterobmann";
        "WR" => Wenderichter, "wenderichter", "Wenderichter*in";
        "AUS" => Auswerter, "auswerter", "Auswerter*in";
        "SP" => Sprecher, "sprecher", "Sprecher*in";
        "PKF" => Protokollfuehrer, "protokollfuehrer", "Protokollführer*in";
        "STO" => Startordner, "startordner", "Startordner*in";
        "WKH" => Wettkampfhelfer, "wettkampfhelfer", "Wettkampfhelfer*in";
        "ASCH" => AssistenzSchiedsrichter, "assistenz-schiedsrichter", "Assistenz-Schiedsrichter*in";
        "SIB" => Sicherheitsbeauftragter, "sicherheitsbeauftragter", "Sicherheitsbeauftragte*r";
        "SAUF" => Streckenaufsicht, "streckenaufsicht", "Streckenaufsicht";
        "VER" => Versorgungsstelle, "versorgungsstelle", "Ordner Versorgungsstelle";
        "ZBV" => Sonstige, "sonstige", "sonstige Kampfrichter*innen";
        tolerated "SPR" => Sprecher;
    }

    /// Gruppe, für die sich jemand als Kampfrichterin oder Kampfrichter meldet.
    Kampfrichtergruppe {
        "WKR" => Wettkampfrichter, "wettkampfrichter", "Wettkampfrichter*in";
        "AUS" => Auswerter, "auswerter", "Auswerter*in";
        "SCH" => Schiedsrichter, "schiedsrichter", "Schiedsrichter*in";
        "SPR" => Sprecher, "sprecher", "Sprecher*in";
    }

    /// Wofür ein Meldegeld erhoben wird.
    Meldegeldtyp {
        "Meldegeldpauschale" => PauschaleJeVerein, "pauschale-je-verein", "Pauschale je Verein",
            since Dsv8;
        "Meldegeldpauschale" => PauschaleJeMeldung, "pauschale-je-meldung", "Pauschale je Meldung";
        "Einzelmeldegeld" => Einzelmeldegeld, "einzelmeldegeld", "je Einzelwettkampf";
        "Staffelmeldegeld" => Staffelmeldegeld, "staffelmeldegeld", "je Staffelwettkampf";
        "Wkmeldegeld" => Wettkampfmeldegeld, "wettkampfmeldegeld",
            "für einen bestimmten Wettkampf, geht den anderen vor";
        "Mannschaftmeldegeld" => Mannschaftsmeldegeld, "mannschaftsmeldegeld",
            "für Mannschaftswettkämpfe";
        "Teilnehmermeldegeld" => Teilnehmermeldegeld, "teilnehmermeldegeld",
            "je Person mit mindestens einer Einzelmeldung", since Dsv8;
        "Abschnittspauschale" => Abschnittspauschale, "abschnittspauschale",
            "je Verein und gemeldetem Abschnitt", since Dsv8;
    }

    /// Bahnlänge, auf der eine Pflichtzeit nachzuweisen ist.
    Nachweisbahn {
        "25" => Meter25, "25", "nur 25 m";
        "50" => Meter50, "50", "nur 50 m";
        "FW" => Freiwasser, "freiwasser", "Freiwasser";
        "AL" => Alle, "alle", "alle Bahnlängen";
    }

    /// Startklasse im Para-Schwimmen für Freistil, Rücken und Schmetterling.
    Startklasse {
        "AB" => Ohne, "ohne", "ohne Startklasse";
        "S1" => S1, "S1", "S1";
        "S2" => S2, "S2", "S2";
        "S3" => S3, "S3", "S3";
        "S4" => S4, "S4", "S4";
        "S5" => S5, "S5", "S5";
        "S6" => S6, "S6", "S6";
        "S7" => S7, "S7", "S7";
        "S8" => S8, "S8", "S8";
        "S9" => S9, "S9", "S9";
        "S10" => S10, "S10", "S10";
        "S11" => S11, "S11", "S11";
        "S12" => S12, "S12", "S12";
        "S13" => S13, "S13", "S13";
        "S14" => S14, "S14", "S14";
    }

    /// Startklasse im Para-Schwimmen für Brust.
    StartklasseBrust {
        "AB" => Ohne, "ohne", "ohne Startklasse";
        "SB1" => Sb1, "SB1", "SB1";
        "SB2" => Sb2, "SB2", "SB2";
        "SB3" => Sb3, "SB3", "SB3";
        "SB4" => Sb4, "SB4", "SB4";
        "SB5" => Sb5, "SB5", "SB5";
        "SB6" => Sb6, "SB6", "SB6";
        "SB7" => Sb7, "SB7", "SB7";
        "SB8" => Sb8, "SB8", "SB8";
        "SB9" => Sb9, "SB9", "SB9";
        "SB10" => Sb10, "SB10", "SB10";
        "SB11" => Sb11, "SB11", "SB11";
        "SB12" => Sb12, "SB12", "SB12";
        "SB13" => Sb13, "SB13", "SB13";
        "SB14" => Sb14, "SB14", "SB14";
    }

    /// Startklasse im Para-Schwimmen für Lagen.
    StartklasseLagen {
        "AB" => Ohne, "ohne", "ohne Startklasse";
        "SM1" => Sm1, "SM1", "SM1";
        "SM2" => Sm2, "SM2", "SM2";
        "SM3" => Sm3, "SM3", "SM3";
        "SM4" => Sm4, "SM4", "SM4";
        "SM5" => Sm5, "SM5", "SM5";
        "SM6" => Sm6, "SM6", "SM6";
        "SM7" => Sm7, "SM7", "SM7";
        "SM8" => Sm8, "SM8", "SM8";
        "SM9" => Sm9, "SM9", "SM9";
        "SM10" => Sm10, "SM10", "SM10";
        "SM11" => Sm11, "SM11", "SM11";
        "SM12" => Sm12, "SM12", "SM12";
        "SM13" => Sm13, "SM13", "SM13";
        "SM14" => Sm14, "SM14", "SM14";
    }

    /// Art der Grenzen einer Wertungsklasse; im Modell steht sie in `Wertungsklasse`.
    Klassentyp {
        "JG" => Jahrgang, "jahrgang", "Jahrgang";
        "AK" => Altersklasse, "altersklasse", "Altersklasse";
    }
}

#[cfg(test)]
mod tests {
    use super::Meldegeldtyp::{
        PauschaleJeMeldung, PauschaleJeVerein, Teilnehmermeldegeld, Unbekannt,
    };
    use super::Version::Dsv7;
    use super::*;

    #[test]
    fn meldegeldpauschale_haengt_an_der_version() {
        let read = Meldegeldtyp::from_code;
        assert_eq!(read("Meldegeldpauschale", Dsv7), PauschaleJeMeldung);
        assert_eq!(read("Meldegeldpauschale", Dsv8), PauschaleJeVerein);
        // Ein Code aus DSV8 behält auch in einer DSV7-Datei seinen Namen.
        assert_eq!(read("Teilnehmermeldegeld", Dsv7), Teilnehmermeldegeld);
        assert_eq!(read("Startgeld", Dsv8), Unbekannt("Startgeld".to_owned()));
    }

    /// Beide Pauschalen schreiben sich gleich; nur eine meint in der Version dasselbe.
    #[test]
    fn schreiben_prueft_die_bedeutung_und_nicht_den_text() {
        use DiagnosticCode::{InvalidValue, NotInVersion};
        assert_eq!(PauschaleJeMeldung.code(), PauschaleJeVerein.code());
        for (value, dsv7, dsv8) in [
            (PauschaleJeMeldung, None, Some(NotInVersion)),
            (PauschaleJeVerein, Some(NotInVersion), None),
            (Teilnehmermeldegeld, None, None),
            (Unbekannt("Startgeld".to_owned()), None, None),
            (Unbekannt("Einzelmeldegeld".to_owned()), Some(InvalidValue), Some(InvalidValue)),
        ] {
            assert_eq!(Meldegeldtyp::conflict(&value, Dsv7), dsv7, "{value:?}");
            assert_eq!(Meldegeldtyp::conflict(&value, Dsv8), dsv8, "{value:?}");
        }
    }
}
