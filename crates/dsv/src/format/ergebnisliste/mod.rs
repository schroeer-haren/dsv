//! Beide Ergebnislisten: Zeilen ↔ [`Ergebnisliste`](crate::Ergebnisliste).

mod read;
mod write;

pub(crate) use read::read;
pub(crate) use write::write;

use alloc::vec::Vec;

use super::common::{self, MitWertungen};
use crate::model::ergebnisliste::Wettkampf;
use crate::model::{Wertung, WettkampfKey};
use crate::schema::codes::Geschlecht;

impl MitWertungen for Wettkampf {
    fn key(&self) -> WettkampfKey {
        self.key()
    }

    fn geschlecht(&self) -> &Geschlecht {
        &self.geschlecht
    }

    fn wertungen(&self) -> &[Wertung] {
        &self.wertungen
    }

    fn wertungen_mut(&mut self) -> &mut Vec<Wertung> {
        &mut self.wertungen
    }
}

/// Die Elemente, die ein Ergebnis je Wertung wiederholen.
macro_rules! result_rows {
    () => {
        "PNERGEBNIS" | "STERGEBNIS" | "PERSONENERGEBNIS" | "STAFFELERGEBNIS"
    };
}

/// Feldname im Modell zu einem Feld der Norm. `^` meint den Besitzer der Stelle, die zur
/// Zeile gehört; `None`, wenn das Feld nur ein Verweis auf diese Stelle ist.
pub(crate) fn model_field(element: &str, field: &str) -> Option<&'static str> {
    Some(match (element, field) {
        ("KAMPFGERICHT", "abschnittsnr") => "abschnitt",
        ("KAMPFGERICHT", "nameKampfrichter") => "name",
        ("KAMPFGERICHT", "vereinDesKampfrichters") => "verein",
        ("STAFFEL", "wertungsklasseTyp") => "klasse.typ",
        ("STAFFEL", "mindestJgAk") => "klasse.von",
        ("STAFFEL", "maximalJgAk") => "klasse.bis",
        ("VEREIN", "vereinsbezeichnung") => "name",
        ("VEREIN", "vereinskennzahl") => "kennzahl",
        ("VEREIN", "landesschwimmverband") => "landesverband",
        ("VEREIN", "nationenkuerzel") => "nation",

        // Die Ergebniszeilen stehen für eine Platzierung; Start und Person liegen darüber.
        (result_rows!(), "wertungsId") => "wertung",
        (result_rows!(), "platz") => "platz",
        (result_rows!(), "endzeit") => "^endzeit",
        (result_rows!(), "grundDerNichtwertung") => "^nichtwertung",
        (result_rows!(), "disqualifikationsbemerkung") => "^bemerkung",
        (result_rows!(), "erhoehtesNachtraeglichesMeldegeld") => "^enm",
        (result_rows!(), "startnummerDisqualifiziert") => "^disqualifiziert",
        (result_rows!(), "wettkampfnr") => "^wettkampf.nummer",
        (result_rows!(), "wettkampfart") => "^wettkampf.art",
        ("PNERGEBNIS", "name") => "^^name",
        ("PNERGEBNIS", "dsvId") => "^^dsvId",
        ("PNERGEBNIS", "geschlecht") => "^^geschlecht",
        ("PNERGEBNIS", "jahrgang") => "^^jahrgang",
        ("PNERGEBNIS", "altersklasse") => "^^altersklasse",
        ("PNERGEBNIS", "nationalitaet1" | "nationalitaet2" | "nationalitaet3") => "^^nationen",
        ("STERGEBNIS", "nummerDerMannschaft") => "^^mannschaft",
        ("PNERGEBNIS" | "PERSONENERGEBNIS" | "STERGEBNIS", "veranstaltungsId")
        | ("STAFFELERGEBNIS", "veranstaltungsIdStaffel") => "^^id",
        ("PNERGEBNIS" | "STERGEBNIS", "verein") => "^^verein.name",
        ("PNERGEBNIS" | "STERGEBNIS", "vereinskennzahl") => "^^verein.kennzahl",
        ("PERSON", "veranstaltungsId") | ("STAFFEL", "veranstaltungsIdStaffel") => "id",
        ("STAFFEL", "nummerDerMannschaft") => "mannschaft",
        ("PERSON" | "STAFFELPERSON", "name") => "name",
        ("PERSON" | "STAFFELPERSON", "dsvId") => "dsvId",
        ("PERSON" | "STAFFELPERSON", "jahrgang") => "jahrgang",
        ("PERSON" | "STAFFELPERSON", "altersklasse") => "altersklasse",
        ("PERSON" | "STAFFELPERSON", "nationalitaet1" | "nationalitaet2" | "nationalitaet3") => {
            "nationen"
        }
        ("PERSON" | "STAFFELPERSON", "geschlecht") => "geschlecht",
        ("STAFFELPERSON" | "STZWISCHENZEIT" | "STABLOESE", "startnummer")
        | ("KAMPFGERICHT", "position") => "position",
        ("PNZWISCHENZEIT" | "STZWISCHENZEIT", "distanz") => "meter",
        ("PNZWISCHENZEIT" | "STZWISCHENZEIT", "zwischenzeit")
        | ("PNREAKTION" | "STABLOESE", "reaktionszeit") => "zeit",
        ("PNREAKTION" | "STABLOESE", "art") => "vorSignal",
        _ => return common::model_field(element, field),
    })
}
