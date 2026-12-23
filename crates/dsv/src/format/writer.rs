use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::{CellProblem, check_cell, check_format};
use crate::check::rows::{Origin, RowRules};
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report};
use crate::document::edit::forbidden_character;
use crate::document::trim;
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
        let mut is_missing = false;
        if let Some((occurrence, count)) = found {
            *count += 1;
            is_missing = !occurrence.exists_in(version);
        }
        let row_start = self.text.len();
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
        if is_missing {
            let list = self.text.get(start..).unwrap_or_default();
            let mut values = R::DEF.fields.iter().zip(list.split(';'));
            if values.all(|(def, value)| def.is_same_as_missing(value)) {
                // Ohne das Element gilt in dieser Version dasselbe.
                self.text.truncate(row_start);
                if let Some(count) = position.and_then(|p| self.counts.get_mut(p)) {
                    *count -= 1;
                }
                return;
            }
            let code = DiagnosticCode::NotInVersion;
            self.report.push(Finding::new(code).place(place).element(R::DEF.name));
        }
        if let Some((position, list)) = position.zip(self.text.get(start..)) {
            self.rules.row(position, R::DEF, list, Origin::Place(place), self.report);
        }
        self.text.push_str("\r\n");
    }

    /// Hängt an die letzte Zeile einen Kommentar an. Die Norm erlaubt ihn überall, solange er
    /// in einer Zeile bleibt.
    pub(crate) fn kommentar(&mut self, place: Place, element: &'static str, text: Option<&String>) {
        let Some(text) = text.map(String::as_str) else { return };
        // Klammern änderten, wo der Kommentar endet. Am Semikolon trennen manche Programme, ohne
        // auf Kommentare zu achten.
        let bracket = ["(*", "*)"].into_iter().find(|bracket| text.contains(bracket));
        let forbidden = bracket
            .map(ToString::to_string)
            .or_else(|| forbidden_character(text).map(|c| format!("U+{:04X}", u32::from(c))));
        if let Some(forbidden) = forbidden {
            self.report.push(
                Finding::new(DiagnosticCode::ForbiddenCharacter)
                    .place(place.field("kommentar"))
                    .element(element)
                    .value(forbidden),
            );
            return;
        }
        let text = trim(text);
        if !text.is_empty() && self.text.ends_with("\r\n") {
            self.text.truncate(self.text.len() - 2);
            self.text.push_str(" (* ");
            self.text.push_str(text);
            self.text.push_str(" *)\r\n");
        }
    }

    #[cfg(test)]
    pub(crate) fn text(&self) -> &str {
        &self.text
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

        let start = self.text.len();
        match cell {
            Cell::Value(content) => T::encode(content, self.text),
            // Ein freiwilliges Feld bleibt leer: Eine fehlende Meldezeit ist keine Null.
            Cell::Empty if def.required => self.text.push_str(def.none.unwrap_or_default()),
            Cell::Empty => {}
            Cell::Invalid(raw) => self.text.push_str(raw),
        }
        let written = self.text.get(start..).unwrap_or_default();
        // Vor dem Kürzen: Ein Zeilenumbruch am Rand verschwände sonst ohne Befund.
        let forbidden = forbidden_character(written);
        // Derselbe Leerraum wie beim Lesen; sonst läse sich der Text anders zurück.
        let value = trim(written);
        if value.len() < written.len() {
            let value = String::from(value);
            self.text.truncate(start);
            self.text.push_str(&value);
        }
        let value = self.text.get(start..).unwrap_or_default();

        if !def.exists_in(version) {
            // Auch `Unbekannt("")` und bloßer Leerraum sind Angaben, die hier verschwänden.
            let empty_code =
                value.is_empty() && matches!(cell, Cell::Value(_)) && !T::CODES.is_empty();
            if empty_code || forbidden.is_some() || !def.is_same_as_missing(value) {
                let finding = self.finding(DiagnosticCode::NotInVersion, def.name).value(value);
                self.report.push(finding);
            }
            self.text.truncate(start);
            return;
        }
        if let Some(finding) = self.problem::<T>(def, cell, value, forbidden) {
            self.report.push(finding);
        }
        self.text.push(';');
    }
}

impl CellWriter<'_> {
    fn problem<'a, T: FieldType>(
        &self,
        def: &'static FieldDef,
        cell: &Cell<'a, T::Value<'a>>,
        value: &str,
        forbidden: Option<char>,
    ) -> Option<Finding> {
        if let Some(character) = forbidden {
            let code_point = format!("U+{:04X}", u32::from(character));
            let finding = self.finding(DiagnosticCode::ForbiddenCharacter, def.name);
            return Some(finding.value(code_point));
        }
        if value.is_empty() {
            if def.required {
                return Some(self.finding(DiagnosticCode::MissingRequiredField, def.name));
            }
            // `Unbekannt("")`: Aus „nicht gewertet, Grund unbekannt“ würde „gewertet“.
            let empty_code = matches!(cell, Cell::Value(_)) && !T::CODES.is_empty();
            return empty_code
                .then(|| self.finding(DiagnosticCode::UnknownCode, def.name).value(""));
        }
        if let Cell::Value(content) = cell
            && let Some(code) = T::conflict(content, self.report.version)
        {
            return Some(self.finding(code, def.name).value(value));
        }
        if def.is_none(value) { None } else { self.check::<T>(def, value) }
    }

    /// Geschrieben wird nur, was sich auch wieder lesen lässt.
    fn check<T: FieldType>(&self, def: &'static FieldDef, value: &str) -> Option<Finding> {
        let (version, listenart) = (self.report.version, self.report.listenart);
        let problem_finding = |problem: CellProblem| {
            let finding = self.finding(problem.code, def.name).value(value);
            let finding = finding.expected(problem.expected);
            match problem.severity {
                Some(severity) => finding.severity(severity),
                None => finding,
            }
        };
        if let Some(problem) = check_cell(def, value, version, listenart, false) {
            return Some(problem_finding(problem));
        }
        if T::decode(value, version).is_none() {
            let finding = self.finding(DiagnosticCode::InvalidValue, def.name);
            return Some(finding.value(value).expected(T::expected(value)));
        }
        check_format(def, value, self.report.rejects_wrong_form()).map(problem_finding)
    }
}
