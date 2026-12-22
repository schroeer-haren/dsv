use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::{CellProblem, check_cell, check_format};
use crate::check::rows::{RowRules, RowText};
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report};
use crate::document::edit::forbidden_character;
use crate::document::lexer::{Fields, trim};
use crate::schema::{Cell, FieldDef, FieldType, ListDef, Row, WriteCells};

/// Schreibt Zeilen in kanonischer Form und prüft dabei jeden Wert.
///
/// Der Text ist nur zu gebrauchen, wenn `report` am Ende keinen Fehler enthält.
pub(crate) struct RowWriter<'r> {
    text: String,
    list: &'static ListDef,
    counts: Vec<u32>,
    rules: RowRules,
    pub(crate) report: &'r mut Report,
}

impl<'r> RowWriter<'r> {
    pub(crate) fn new(list: &'static ListDef, report: &'r mut Report) -> Self {
        let text = format!("FORMAT:{};{};\r\n", list.listenart, report.version.number());
        let rules = RowRules::new(list, report.version);
        Self { text, list, counts: vec![0; list.elements.len()], rules, report }
    }

    /// Hängt eine Zeile an. `place` sagt, wo ihr Inhalt im Modell steht.
    pub(crate) fn row<'a, R: Row<'a>>(&mut self, place: Place, row: &R) {
        let version = self.report.version;
        let position = self.list.elements.iter().position(|o| o.def.name == R::DEF.name);
        let found = position.and_then(|p| self.list.elements.get(p).zip(self.counts.get_mut(p)));
        if let Some((occurrence, count)) = found {
            *count += 1;
            if !occurrence.exists_in(version) {
                let finding =
                    Finding::new(DiagnosticCode::NotInVersion).place(place).element(R::DEF.name);
                self.report.push(finding);
            }
        }
        self.text.push_str(R::DEF.name);
        self.text.push(':');
        let start = self.text.len();
        row.write(&mut CellWriter {
            place,
            element: R::DEF.name,
            defs: R::DEF.fields.iter(),
            text: &mut self.text,
            report: self.report,
        });
        if let Some((position, list)) = position.zip(self.text.get(start..)) {
            let fields = Fields::new(list.strip_suffix(';').unwrap_or(list));
            let text = RowText { def: R::DEF, fields, line: None, place: Some(place) };
            self.rules.row(position, &text, self.report);
        }
        self.text.push_str("\r\n");
    }

    /// Schließt die Datei ab und prüft die Häufigkeiten.
    pub(crate) fn finish(mut self) -> String {
        self.rules.finish(self.report);
        check_counts(self.list, &self.counts, self.report);
        self.text.push_str("DATEIENDE\r\n");
        self.text
    }
}

/// Prüft, wie oft jedes Element vorkommt.
pub(super) fn check_counts(list: &'static ListDef, counts: &[u32], report: &mut Report) {
    for (occurrence, &count) in list.elements.iter().zip(counts) {
        let element = occurrence.def.name;
        if !occurrence.exists_in(report.version) {
            continue;
        }
        if count < occurrence.min {
            report.push(Finding::new(DiagnosticCode::MissingElement).element(element));
        } else if let Some(max) = occurrence.max.filter(|&max| count > max) {
            report.push(
                Finding::new(DiagnosticCode::CardinalityViolation)
                    .element(element)
                    .value(count.to_string())
                    .expected(max.to_string()),
            );
        }
    }
}

struct CellWriter<'w> {
    place: Place,
    element: &'static str,
    defs: core::slice::Iter<'static, FieldDef>,
    text: &'w mut String,
    report: &'w mut Report,
}

impl CellWriter<'_> {
    fn finding(&self, code: DiagnosticCode, field: &'static str) -> Finding {
        Finding::new(code).place(self.place).element(self.element).field(field)
    }
}

impl WriteCells for CellWriter<'_> {
    fn write<'a, T: FieldType>(&mut self, cell: &Cell<'a, T::Value<'a>>) {
        let Some(def) = self.defs.next() else { return };
        let version = self.report.version;

        let mut value = String::new();
        match cell {
            Cell::Value(content) => T::encode(content, &mut value),
            // Ein freiwilliges Feld bleibt leer: Eine fehlende Meldezeit ist keine Null.
            Cell::Empty if def.required => value.push_str(def.none.unwrap_or_default()),
            Cell::Empty => {}
            Cell::Invalid(raw) => value.push_str(raw),
        }
        // Vor dem Kürzen: Ein Zeilenumbruch am Rand verschwände sonst ohne Befund.
        let forbidden = forbidden_character(&value);
        // Derselbe Leerraum wie beim Lesen; sonst läse sich der Text anders zurück.
        let value = trim(&value);
        if !def.exists_in(version) {
            if !value.is_empty() {
                let finding = self.finding(DiagnosticCode::NotInVersion, def.name).value(value);
                self.report.push(finding);
            }
            return;
        }

        if let Some(character) = forbidden {
            let code_point = format!("U+{:04X}", u32::from(character));
            let finding =
                self.finding(DiagnosticCode::ForbiddenCharacter, def.name).value(code_point);
            self.report.push(finding);
        } else if value.is_empty() {
            if def.required {
                self.report.push(self.finding(DiagnosticCode::MissingRequiredField, def.name));
            } else if matches!(cell, Cell::Value(_)) && !T::CODES.is_empty() {
                // `Unbekannt("")`: Aus „nicht gewertet, Grund unbekannt“ würde „gewertet“.
                self.report.push(self.finding(DiagnosticCode::UnknownCode, def.name).value(""));
            }
        } else if let Cell::Value(content) = cell
            && let Some(code) = T::conflict(content, version)
        {
            let finding = self.finding(code, def.name).value(value);
            self.report.push(finding);
        } else if !def.is_none(value) {
            self.check::<T>(def, value);
        }
        self.text.push_str(value);
        self.text.push(';');
    }
}

impl CellWriter<'_> {
    /// Geschrieben wird nur, was sich auch wieder lesen lässt.
    fn check<T: FieldType>(&mut self, def: &'static FieldDef, value: &str) {
        let (version, listenart) = (self.report.version, self.report.listenart);
        let problem_finding = |problem: CellProblem| {
            let finding = self.finding(problem.code, def.name).value(value);
            let finding = finding.expected(problem.expected);
            match problem.severity {
                Some(severity) => finding.severity(severity),
                None => finding,
            }
        };
        let finding = match check_cell(def, value, version, listenart, false) {
            Some(problem) => problem_finding(problem),
            None if T::decode(value, version).is_none() => self
                .finding(DiagnosticCode::InvalidValue, def.name)
                .value(value)
                .expected(T::expected(value)),
            None => match check_format(def, value, listenart, false) {
                Some(problem) => problem_finding(problem),
                None => return,
            },
        };
        self.report.push(finding);
    }
}
