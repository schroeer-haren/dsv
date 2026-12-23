//! Übersetzung zwischen den Zeilen einer Datei und dem Modell.

pub(crate) mod common;
pub(crate) mod ergebnisliste;
pub(crate) mod reader;
pub(crate) mod vereinsmeldeliste;
mod writer;

pub(crate) use reader::{RowSource, header};
pub(crate) use writer::RowWriter;

use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Severity};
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
        Listenart::Vereinsmeldeliste => vereinsmeldeliste::model_field(element, field),
        Listenart::Wettkampfdefinitionsliste => None,
    }
}

/// Ein Mangel an einem einzelnen Feldwert.
struct CellProblem {
    code: DiagnosticCode,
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
        return problem(DiagnosticCode::InvalidValue, None, format!("{min}..{max}"));
    }
    if def.codes.is_empty() {
        return None;
    }
    let code = def.spelling(raw);
    let mut matching = def.codes.iter().filter(|allowed| allowed.code == code).peekable();
    if let Some((_, usual)) = def.alias.filter(|&(alias, _)| alias == raw) {
        let severity = reading.then_some(Severity::Warning);
        return problem(DiagnosticCode::UnknownCode, severity, usual.to_owned());
    }
    if matching.peek().is_none() {
        let mut known: Vec<_> = def
            .codes
            .iter()
            .filter(|a| a.note == Note::Regular && a.applies(version, listenart))
            .map(|a| a.code)
            .collect();
        // Ein Code mit zwei Bedeutungen je nach Version steht zweimal in der Tabelle.
        known.dedup();
        return problem(DiagnosticCode::UnknownCode, None, known.join(", "));
    }
    match matching.find(|allowed| allowed.applies(version, listenart)) {
        None => problem(DiagnosticCode::NotInVersion, None, String::new()),
        Some(allowed) => match allowed.note {
            Note::Regular if code == raw => None,
            Note::Gap => problem(DiagnosticCode::UnlistedCode, None, String::new()),
            Note::Regular | Note::Tolerated if reading => {
                problem(DiagnosticCode::UnknownCode, Some(Severity::Warning), String::new())
            }
            Note::Regular | Note::Tolerated => {
                problem(DiagnosticCode::UnknownCode, None, String::new())
            }
        },
    }
}

/// Prüft die Form eines Werts, der sonst in Ordnung ist. Er bleibt lesbar. `strict` siehe
/// [`Report::rejects_wrong_form`](crate::diagnostic::Report::rejects_wrong_form).
fn check_format(def: &FieldDef, raw: &str, strict: bool) -> Option<CellProblem> {
    let format = def.format.filter(|format| !format.matches(raw))?;
    Some(CellProblem {
        code: DiagnosticCode::ImplausibleValue,
        severity: Some(if strict { Severity::Error } else { Severity::Warning }),
        expected: format.expected().to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::diagnostic::{Diagnostic, Direction, Language, Place, Report};
    use crate::schema::codes::Meldegeldtyp::{self, PauschaleJeMeldung, PauschaleJeVerein};
    use crate::schema::wettkampfdefinitionsliste::{DefinitionRow, LastschriftRow, MeldegeldRow};
    use crate::schema::{Cell, Row, list_def};
    use crate::value::Betrag;
    use Version::{Dsv7, Dsv8};

    /// Listen ohne Modell. Wer eines ergänzt, streicht die Liste hier.
    const PENDING: [Listenart; 1] = [Listenart::Wettkampfdefinitionsliste];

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
    const LISTE: Listenart = Listenart::Wettkampfdefinitionsliste;

    /// Liest eine einzelne Zeile und nennt die Befunde zu ihr.
    fn read_row(
        line: &str,
        version: Version,
    ) -> (DefinitionRow<'_>, Vec<(DiagnosticCode, Severity)>) {
        let (row, found) = read_findings(line, version);
        (row, found.iter().map(|d| (d.code, d.severity)).collect())
    }

    fn read_findings(line: &str, version: Version) -> (DefinitionRow<'_>, Vec<Diagnostic>) {
        let mut report = Report::new(Direction::Read, version, LISTE, model_field);
        let mut rows = Vec::new();
        RowSource::new(line, LISTE).unwrap().for_each(&mut report, |source, report| {
            rows.extend(source.read(report, |name, cells| DefinitionRow::read(name, cells)));
        });
        let (mut found, losses) = report.finish();
        assert!(losses.is_empty(), "{losses:?}");
        found.retain(|d| d.line.is_some());
        (rows.pop().unwrap(), found)
    }

    /// Schreibt eine einzelne Zeile und nennt die Fehler zu ihrem Inhalt.
    fn write_row<'a>(row: &impl Row<'a>, version: Version) -> Vec<DiagnosticCode> {
        write_findings(row, version).into_iter().map(|d| d.code).collect()
    }

    fn write_findings<'a>(row: &impl Row<'a>, version: Version) -> Vec<Diagnostic> {
        let mut report = Report::new(Direction::Write, version, LISTE, model_field);
        let mut writer = RowWriter::new(list_def(LISTE).unwrap(), &mut report);
        writer.row(Place::ROOT, row);
        writer.finish();
        let mut found = report.finish().0;
        found.retain(|d| d.code != DiagnosticCode::MissingElement);
        found
    }

    fn meldegeld(typ: Meldegeldtyp) -> MeldegeldRow<'static> {
        MeldegeldRow {
            meldegeld_typ: Cell::Value(typ),
            betrag: Cell::Value(Betrag::from_cents(500)),
            wettkampfnr: Cell::Empty,
        }
    }

    fn typ(row: DefinitionRow<'_>) -> Option<Meldegeldtyp> {
        match row {
            DefinitionRow::MeldegeldRow(row) => row.meldegeld_typ.value(),
            other => panic!("{other:?}"),
        }
    }

    /// Sonst verlangte eine umgeschriebene Datei still etwas anderes.
    #[test]
    fn eine_pauschale_wechselt_nie_still_ihre_bedeutung() {
        for (version, value) in [(Dsv7, PauschaleJeMeldung), (Dsv8, PauschaleJeVerein)] {
            let (row, found) = read_row("MELDEGELD:Meldegeldpauschale;5,00;;", version);
            assert_eq!((typ(row), found), (Some(value.clone()), Vec::new()));
            assert_eq!(write_row(&meldegeld(value), version), []);
        }
        assert_eq!(write_row(&meldegeld(PauschaleJeMeldung), Dsv8), [DiagnosticCode::NotInVersion]);
        assert_eq!(write_row(&meldegeld(PauschaleJeVerein), Dsv7), [DiagnosticCode::NotInVersion]);
    }

    #[test]
    fn meldegeldtyp_liest_jede_schreibung_und_schreibt_die_der_norm() {
        let (row, found) = read_row("MELDEGELD:WKMELDEGELD;5,00;1;", Dsv8);
        // Den Wettkampf 1 gibt es in dieser einen Zeile nicht.
        let dangling = (DiagnosticCode::DanglingReference, Severity::Warning);
        assert_eq!(found, [(DiagnosticCode::UnknownCode, Severity::Warning), dangling]);
        assert_eq!(typ(row), Some(Meldegeldtyp::Wettkampfmeldegeld));
        let wrong = Meldegeldtyp::Unbekannt("WKMELDEGELD".into());
        let missing = DiagnosticCode::ConditionalFieldRequired;
        assert_eq!(write_row(&meldegeld(wrong), Dsv8), [DiagnosticCode::UnknownCode, missing]);
    }

    #[test]
    fn lastschrift_gibt_es_erst_ab_dsv8() {
        let row = LastschriftRow { hinweis: Cell::Value(true) };
        assert_eq!(write_row(&row, Dsv8), []);
        assert_eq!(write_row(&row, Dsv7), [DiagnosticCode::NotInVersion]);
        // „Nicht ausschließlich per Lastschrift“ gilt auch ohne das Element.
        let row = LastschriftRow { hinweis: Cell::Value(false) };
        for (version, written) in [(Dsv8, "LASTSCHRIFT:N;\r\n"), (Dsv7, "")] {
            let mut report = Report::new(Direction::Write, version, LISTE, model_field);
            let mut writer = RowWriter::new(list_def(LISTE).unwrap(), &mut report);
            let head = writer.text().len();
            writer.row(Place::ROOT, &row);
            assert_eq!(&writer.text()[head..], written);
            assert!(!report.has_errors());
        }

        assert_eq!(read_row("LASTSCHRIFT:J;", Dsv8).1, []);
        let (row, found) = read_row("LASTSCHRIFT:J;", Dsv7);
        assert_eq!(found, [(DiagnosticCode::NotInVersion, Severity::Error)]);
        // Gemeldet, aber nicht verloren.
        let DefinitionRow::LastschriftRow(row) = row else { panic!("{row:?}") };
        assert_eq!(row.hinweis, Cell::Value(true));

        for finding in
            [read_findings("LASTSCHRIFT:J;", Dsv7).1.pop(), write_findings(&row, Dsv7).pop()]
        {
            let finding = finding.unwrap();
            assert_eq!(finding.element.as_deref(), Some("LASTSCHRIFT"));
            let text = finding.message(Language::De);
            assert!(
                text.contains("Das Element LASTSCHRIFT gibt es in dieser Version nicht"),
                "{text}"
            );
        }
    }

    /// Beide Normen zählen die Startklassen für Brust abschließend auf, ohne `SB10`.
    #[test]
    fn sb10_wird_nur_gelesen() {
        let elements = list_def(Listenart::Vereinsmeldeliste).unwrap().elements;
        let handicap = elements.iter().find(|o| o.def.name == "HANDICAP").unwrap().def;
        let field = handicap.fields.iter().find(|f| f.name == "startklasseBrust").unwrap();
        let severity = |reading| {
            let problem =
                check_cell(field, "SB10", Dsv8, Listenart::Vereinsmeldeliste, reading).unwrap();
            assert_eq!(problem.code, DiagnosticCode::UnknownCode);
            problem.severity
        };
        assert_eq!(severity(true), Some(Severity::Warning));
        // Beim Schreiben gilt die Schwere des Codes: Fehler.
        assert_eq!(severity(false), None);
    }
}
