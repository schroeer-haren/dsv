//! Codes der Norm mit Klartext und ihrem Namen in JSON und TypeScript.

use alloc::{borrow::ToOwned, string::String};

use super::Version::{self, Dsv8};
use super::{Allowed, FieldType};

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

    /// Wofür ein Meldegeld erhoben wird.
    Meldegeldtyp {
        "Meldegeldpauschale" => PauschaleJeVerein, "pauschale-je-verein", "Pauschale je Verein",
            since Dsv8;
        "Meldegeldpauschale" => PauschaleJeMeldung, "pauschale-je-meldung", "Pauschale je Meldung";
        "Einzelmeldegeld" => Einzelmeldegeld, "einzelmeldegeld", "je Einzelstart";
        "Staffelmeldegeld" => Staffelmeldegeld, "staffelmeldegeld", "je Staffelstart";
        "Wkmeldegeld" => Wettkampfmeldegeld, "wettkampfmeldegeld",
            "für einen bestimmten Wettkampf, geht den anderen vor";
        "Mannschaftmeldegeld" => Mannschaftsmeldegeld, "mannschaftsmeldegeld",
            "für Mannschaftswettkämpfe";
        "Teilnehmermeldegeld" => Teilnehmermeldegeld, "teilnehmermeldegeld",
            "je Person mit mindestens einer Einzelmeldung", since Dsv8;
        "Abschnittspauschale" => Abschnittspauschale, "abschnittspauschale",
            "je Verein und gemeldetem Abschnitt", since Dsv8;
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
        assert_eq!(PauschaleJeMeldung.code(), PauschaleJeVerein.code());
        for (value, dsv7, dsv8) in [
            (PauschaleJeMeldung, true, false),
            (PauschaleJeVerein, false, true),
            (Teilnehmermeldegeld, true, true),
            (Unbekannt("Startgeld".to_owned()), true, true),
        ] {
            assert_eq!(Meldegeldtyp::means_same(&value, Dsv7), dsv7, "{value:?}");
            assert_eq!(Meldegeldtyp::means_same(&value, Dsv8), dsv8, "{value:?}");
        }
    }
}
