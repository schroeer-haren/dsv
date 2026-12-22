//! Übersetzung zwischen den Zeilen einer Datei und dem Modell.

pub(crate) mod ergebnisliste;
pub(crate) mod reader;
mod writer;

pub(crate) use reader::{RowSource, header};
pub(crate) use writer::RowWriter;

use alloc::{format, string::String, vec::Vec};

use crate::diagnostic::{Code, Severity};
use crate::schema::{FieldDef, Listenart, Note, Version};

/// Feldname im Modell zu einem Feld der Norm, siehe `model_field` der Listen.
pub(crate) fn model_field(
    listenart: Listenart,
    element: &str,
    field: &str,
) -> Option<&'static str> {
    match listenart {
        Listenart::Wettkampfergebnisliste | Listenart::Vereinsergebnisliste => {
            ergebnisliste::model_field(element, field)
        }
        Listenart::Wettkampfdefinitionsliste | Listenart::Vereinsmeldeliste => None,
    }
}

/// Ein Mangel an einem einzelnen Feldwert.
struct CellProblem {
    code: Code,
    severity: Option<Severity>,
    expected: String,
}

/// Prüft einen Feldwert gegen Bereich und Werteliste. Ob er überhaupt zum Datentyp passt
/// und ob ein Pflichtfeld leer ist, wissen Leser und Schreiber selbst.
fn check_cell(
    def: &FieldDef,
    raw: &str,
    version: Version,
    listenart: Listenart,
    reading: bool,
) -> Option<CellProblem> {
    let problem = |code, severity, expected| Some(CellProblem { code, severity, expected });

    if let Some((min, max)) = def.range
        && !raw.parse().is_ok_and(|number| (min..=max).contains(&number))
    {
        return problem(Code::InvalidValue, None, format!("{min}..{max}"));
    }
    if def.codes.is_empty() {
        return None;
    }
    let code = def.spelling(raw);
    let mut matching = def.codes.iter().filter(|allowed| allowed.code == code).peekable();
    if matching.peek().is_none() {
        let mut known: Vec<_> = def
            .codes
            .iter()
            .filter(|a| a.note == Note::Regular && a.applies(version, listenart))
            .map(|a| a.code)
            .collect();
        // Ein Code mit zwei Bedeutungen je nach Version steht zweimal in der Tabelle.
        known.dedup();
        return problem(Code::UnknownCode, None, known.join(", "));
    }
    match matching.find(|allowed| allowed.applies(version, listenart)) {
        None => problem(Code::NotInVersion, None, String::new()),
        Some(allowed) => match allowed.note {
            Note::Regular if code == raw => None,
            Note::Gap => problem(Code::UnknownCode, Some(Severity::Info), String::new()),
            Note::Regular | Note::Tolerated if reading => {
                problem(Code::UnknownCode, Some(Severity::Warning), String::new())
            }
            Note::Regular | Note::Tolerated => problem(Code::UnknownCode, None, String::new()),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::schema::list_def;

    /// Listen ohne Modell. Wer eines ergänzt, streicht die Liste hier.
    const PENDING: [Listenart; 2] =
        [Listenart::Wettkampfdefinitionsliste, Listenart::Vereinsmeldeliste];

    /// Bezüge auf den Eintrag, an dem die Zeile im Modell hängt. Der Pfad nennt dann ihn.
    const REFERENCES: &[(&str, &[&str])] = &[
        ("WERTUNG", &["wettkampfnr", "wettkampfart"]),
        ("PNZWISCHENZEIT", &["veranstaltungsId", "wettkampfnr", "wettkampfart"]),
        ("PNREAKTION", &["veranstaltungsId", "wettkampfnr", "wettkampfart"]),
        ("STAFFELPERSON", &["veranstaltungsIdStaffel", "wettkampfnr", "wettkampfart"]),
        ("STZWISCHENZEIT", &["veranstaltungsIdStaffel", "wettkampfnr", "wettkampfart"]),
        ("STABLOESE", &["veranstaltungsIdStaffel", "wettkampfnr", "wettkampfart"]),
    ];

    /// Ohne Pfad nennt ein Befund nur den Eintrag und nicht das Feld.
    #[test]
    fn jedes_feld_hat_einen_pfad_im_modell() {
        let mut without = BTreeSet::new();
        for listenart in Listenart::ALL {
            for occurrence in list_def(listenart).map_or(&[][..], |list| list.elements) {
                let element = occurrence.def.name;
                for field in occurrence.def.fields {
                    let path = model_field(listenart, element, field.name);
                    if PENDING.contains(&listenart) {
                        assert_eq!(path, None, "{listenart} gehört nicht mehr zu PENDING");
                    } else if path.is_none() {
                        without.insert((element, field.name));
                    }
                }
            }
        }
        let expected: BTreeSet<_> = REFERENCES
            .iter()
            .flat_map(|&(element, fields)| fields.iter().map(move |&field| (element, field)))
            .collect();
        assert_eq!(without, expected);
    }
}
