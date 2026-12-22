//! Übersetzung zwischen den Zeilen einer Datei und dem Modell.

pub(crate) mod ergebnisliste;
pub(crate) mod reader;
mod writer;

pub(crate) use reader::{RowSource, header};
pub(crate) use writer::RowWriter;

use alloc::{format, string::String, vec::Vec};

use crate::diagnostic::{Code, Severity};
use crate::schema::{FieldDef, Listenart, Note, Version};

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
