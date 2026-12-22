use alloc::{borrow::ToOwned, string::String, vec::Vec};

use super::{DiagnosticCode, Diagnostic, Loss, Place, Severity};
use crate::schema::{Listenart, Version};

/// Höchstzahl der Befunde je Stufe und der Verluste. Eine feindliche Datei soll nicht
/// ein Vielfaches ihrer Größe an Befunden erzeugen.
const LIMIT: usize = 1000;

/// Ob gelesen oder geschrieben wird; davon hängt die Schwere eines Befunds ab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Direction {
    Read,
    Write,
}

/// Ein Befund, bevor Schwere, Zeile und Pfad feststehen.
#[derive(Debug, Clone)]
pub(crate) struct Finding {
    code: DiagnosticCode,
    severity: Option<Severity>,
    line: Option<u32>,
    place: Option<Place>,
    element: Option<&'static str>,
    field: Option<&'static str>,
    value: Option<String>,
    expected: Option<String>,
}

impl Finding {
    pub(crate) const fn new(code: DiagnosticCode) -> Self {
        Self {
            code,
            severity: None,
            line: None,
            place: None,
            element: None,
            field: None,
            value: None,
            expected: None,
        }
    }

    /// Weicht von der Schwere des Codes ab.
    pub(crate) const fn severity(mut self, severity: Severity) -> Self {
        self.severity = Some(severity);
        self
    }

    pub(crate) const fn line(mut self, line: u32) -> Self {
        self.line = Some(line);
        self
    }

    pub(crate) const fn place(mut self, place: Place) -> Self {
        self.place = Some(place);
        self
    }

    pub(crate) const fn element(mut self, element: &'static str) -> Self {
        self.element = Some(element);
        self
    }

    pub(crate) const fn field(mut self, field: &'static str) -> Self {
        self.field = Some(field);
        self
    }

    pub(crate) fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub(crate) fn expected(mut self, expected: impl Into<String>) -> Self {
        self.expected = Some(expected.into());
        self
    }
}

/// Übersetzt Element und Feld der Norm in den Feldnamen im Modell.
pub(crate) type ModelField = fn(element: &str, field: &str) -> Option<&'static str>;

/// Sammelt Befunde und Verluste eines Durchgangs.
pub(crate) struct Report {
    direction: Direction,
    pub(crate) version: Version,
    pub(crate) listenart: Listenart,
    model_field: ModelField,
    diagnostics: Vec<Diagnostic>,
    /// Gemeldete Befunde je Stufe, auch die nicht aufgeführten.
    counts: [usize; 3],
    losses: Vec<Loss>,
    lost: usize,
    /// Je Zeile ihre Stelle im Modell; nur beim Lesen gefüllt.
    places: Vec<Option<Place>>,
}

impl Report {
    pub(crate) const fn new(
        direction: Direction,
        version: Version,
        listenart: Listenart,
        model_field: ModelField,
    ) -> Self {
        Self {
            direction,
            version,
            listenart,
            model_field,
            diagnostics: Vec::new(),
            counts: [0; 3],
            losses: Vec::new(),
            lost: 0,
            places: Vec::new(),
        }
    }

    pub(crate) const fn is_reading(&self) -> bool {
        matches!(self.direction, Direction::Read)
    }

    /// Merkt sich, wo eine Zeile im Modell steht.
    pub(crate) fn locate(&mut self, line: u32, place: Place) {
        let index = line as usize;
        if self.places.len() <= index {
            self.places.resize(index + 1, None);
        }
        if let Some(slot) = self.places.get_mut(index) {
            *slot = Some(place);
        }
    }

    pub(crate) fn push(&mut self, finding: Finding) {
        let severity = finding.severity.unwrap_or_else(|| finding.code.severity(self.direction));
        let [infos, warnings, errors] = &mut self.counts;
        let count = match severity {
            Severity::Info => infos,
            Severity::Warning => warnings,
            Severity::Error => errors,
        };
        *count += 1;
        if *count > LIMIT {
            return;
        }

        let path = finding.place.and_then(|place| self.path(place, finding.element, finding.field));
        let line = finding.line.or_else(|| self.line_of(finding.place?));
        self.diagnostics.push(Diagnostic {
            code: finding.code,
            severity,
            data_lost: finding.code == DiagnosticCode::DataLost,
            line,
            path,
            element: finding.element.map(ToOwned::to_owned),
            field: finding.field.map(ToOwned::to_owned),
            value: finding.value,
            expected: finding.expected,
        });
    }

    /// Verzeichnet eine Angabe, die nicht ins Modell passt. Den Pfad ergänzt `finish`.
    pub(crate) fn lose(&mut self, line: u32, element: &str, field: Option<&str>, value: &str) {
        self.lost += 1;
        if self.losses.len() < LIMIT {
            self.losses.push(Loss {
                line,
                element: element.to_owned(),
                field: field.map(ToOwned::to_owned),
                value: value.to_owned(),
                path: None,
            });
        }
    }

    /// Meldet beim Schreiben eine Angabe, die beim Lesen verloren ging.
    pub(crate) fn push_loss(&mut self, loss: &Loss) {
        let before = self.diagnostics.len();
        self.push(Finding::new(DiagnosticCode::DataLost).line(loss.line).value(loss.value.as_str()));
        if let Some(diagnostic) = self.diagnostics.get_mut(before) {
            diagnostic.element = Some(loss.element.clone());
            diagnostic.field = loss.field.clone();
            diagnostic.path = loss.path.clone();
        }
    }

    /// Verwirft eine ganze Zeile. Verluste einzelner Felder gehen darin auf.
    pub(crate) fn skip(&mut self, line: u32, element: &'static str, text: &str, code: DiagnosticCode) {
        self.push(Finding::new(code).line(line).element(element).value(text));
        let before = self.losses.len();
        self.losses.retain(|loss| loss.line != line);
        self.lost -= before - self.losses.len();
        self.lose(line, element, None, text);
    }

    /// Ob ein Fehler gemeldet ist.
    pub(crate) const fn has_errors(&self) -> bool {
        let [_, _, errors] = self.counts;
        errors > 0
    }

    /// Schließt den Durchgang ab: ergänzt Pfade und ordnet nach Zeilen.
    pub(crate) fn finish(mut self) -> (Vec<Diagnostic>, Vec<Loss>) {
        let mut losses = core::mem::take(&mut self.losses);
        for loss in &mut losses {
            if let (Some(place), Some(field)) = (self.place_of(loss.line), loss.field.as_deref()) {
                loss.path = self.path(place, Some(&loss.element), Some(field));
            }
        }

        let mut diagnostics = core::mem::take(&mut self.diagnostics);
        if self.is_reading() {
            for diagnostic in &mut diagnostics {
                let Some(line) = diagnostic.line else {
                    continue;
                };
                diagnostic.data_lost = is_lost(&losses, line, diagnostic.field.as_deref());
                if diagnostic.path.is_none() {
                    diagnostic.path = self.place_of(line).and_then(|place| {
                        self.path(place, diagnostic.element.as_deref(), diagnostic.field.as_deref())
                    });
                }
            }
            // Stabil: Innerhalb einer Zeile bleibt die Reihenfolge der Felder.
            diagnostics.sort_by_key(|d| d.line);
        }

        let hidden = self.counts.iter().any(|&count| count > LIMIT) || self.lost > LIMIT;
        if hidden {
            let [infos, warnings, errors] = self.counts;
            let total = alloc::format!(
                "{errors} errors, {warnings} warnings, {infos} infos, {} losses",
                self.lost
            );
            diagnostics.push(Diagnostic {
                code: DiagnosticCode::TooManyDiagnostics,
                severity: DiagnosticCode::TooManyDiagnostics.severity(self.direction),
                data_lost: false,
                line: None,
                path: None,
                element: None,
                field: None,
                value: Some(total),
                expected: None,
            });
        }
        (diagnostics, losses)
    }

    fn place_of(&self, line: u32) -> Option<Place> {
        self.places.get(line as usize).copied().flatten()
    }

    fn line_of(&self, place: Place) -> Option<u32> {
        let index = self.places.iter().position(|p| *p == Some(place))?;
        u32::try_from(index).ok()
    }

    /// Ein Feld ohne Gegenstück im Modell zeigt auf den Eintrag selbst.
    fn path(&self, place: Place, element: Option<&str>, field: Option<&str>) -> Option<String> {
        let field = element.zip(field).and_then(|(e, f)| (self.model_field)(e, f));
        place.path(field)
    }
}

/// Ob zu Zeile und Feld ein Verlust verzeichnet ist. `losses` ist nicht sortiert, aber
/// durch `LIMIT` begrenzt.
fn is_lost(losses: &[Loss], line: u32, field: Option<&str>) -> bool {
    losses
        .iter()
        .any(|loss| loss.line == line && (loss.field.is_none() || loss.field.as_deref() == field))
}
