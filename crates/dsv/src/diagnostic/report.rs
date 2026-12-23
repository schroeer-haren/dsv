use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{
    borrow::{Cow, ToOwned},
    string::{String, ToString},
    vec::Vec,
};

use super::{Diagnostic, DiagnosticCode, Loss, MAX_VALUE, Place, Severity, shorten};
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
        let value = value.into();
        let short = match shorten(&value, MAX_VALUE) {
            Cow::Owned(short) => Some(short),
            Cow::Borrowed(_) => None,
        };
        self.value = Some(short.unwrap_or(value));
        self
    }

    pub(crate) fn expected(mut self, expected: impl Into<String>) -> Self {
        self.expected = Some(expected.into()).filter(|text: &String| !text.is_empty());
        self
    }
}

/// Übersetzt Element und Feld der Norm in den Feldnamen im Modell.
pub(crate) type ModelField = fn(Listenart, element: &str, field: &str) -> Option<&'static str>;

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
    /// Verluste jenseits von `LIMIT`: je Zeile Element und Zahl.
    more_losses: BTreeMap<u32, (String, u32)>,
    /// Zeilen, die im Modell ganz fehlen.
    skipped: BTreeSet<u32>,
    /// Zeilen mit ihrer Stelle im Modell; nur beim Lesen gefüllt.
    places: Vec<(u32, Place)>,
    /// Umgekehrt die erste Zeile zu jeder Stelle. Lohnt sich erst bei vielen Befunden.
    lines: Option<BTreeMap<Place, u32>>,
    /// Wie oft schon eine Zeile zu einer Stelle gesucht wurde.
    searches: u32,
    /// Hinweise, die eine Datei hundertfach auslösen kann: je Element ein Befund.
    notes: Vec<Note>,
}

/// Ein Hinweis, der seine Fälle zählt, statt jeden zu nennen.
struct Note {
    code: DiagnosticCode,
    element: &'static str,
    /// Das andere Element, falls es eins gibt.
    other: &'static str,
    /// Die erste Zeile.
    line: u32,
    count: u32,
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
            more_losses: BTreeMap::new(),
            skipped: BTreeSet::new(),
            places: Vec::new(),
            lines: None,
            searches: 0,
            notes: Vec::new(),
        }
    }

    pub(crate) const fn is_reading(&self) -> bool {
        matches!(self.direction, Direction::Read)
    }

    /// Ob ein lesbarer Wert, der nicht die Form der Norm hat, ein Fehler ist. Eine Meldeliste
    /// lehnte schon 1.2.0 deswegen beim Schreiben ab, und keine echte Ausschreibung verstößt
    /// dagegen. In den Ergebnislisten sind die Regeln neu, und echte Protokolle verstoßen dagegen.
    pub(crate) const fn rejects_wrong_form(&self) -> bool {
        !self.is_reading()
            && matches!(
                self.listenart,
                Listenart::Vereinsmeldeliste | Listenart::Wettkampfdefinitionsliste
            )
    }

    /// Merkt sich, wo eine Zeile im Modell steht.
    pub(crate) fn locate(&mut self, line: u32, place: Place) {
        self.places.push((line, place));
        self.lines = None;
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
        let line = match (finding.line, finding.place) {
            (None, Some(place)) => self.line_of(place),
            (line, _) => line,
        };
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

    /// Merkt sich, dass eine Zeile eine frühere wörtlich wiederholt.
    pub(crate) fn note_repeated(&mut self, line: u32, element: &'static str) {
        self.note(DiagnosticCode::RepeatedRow, line, element, "");
    }

    /// Merkt sich eine offene Klasse der Art `AK`. Im Modell gibt es nur eine offene Klasse, und
    /// sie wird als `JG` geschrieben.
    pub(crate) fn note_open_age(&mut self, line: u32, element: &'static str) {
        self.note(DiagnosticCode::OpenAgeClass, line, element, "");
    }

    /// Merkt sich, dass eine Zeile auf ein Element verweist, das erst später kommt. Die Norm
    /// empfiehlt die umgekehrte Reihenfolge; eindeutig ist die Datei trotzdem.
    pub(crate) fn note_early(&mut self, line: u32, element: &'static str, target: &'static str) {
        self.note(DiagnosticCode::ReferenceBeforeTarget, line, element, target);
    }

    fn note(
        &mut self,
        code: DiagnosticCode,
        line: u32,
        element: &'static str,
        other: &'static str,
    ) {
        let known = self
            .notes
            .iter_mut()
            .find(|n| n.code == code && n.element == element && n.other == other);
        match known {
            Some(note) => {
                note.line = note.line.min(line);
                note.count += 1;
            }
            None => self.notes.push(Note { code, element, other, line, count: 1 }),
        }
    }

    /// Verzeichnet eine Angabe, die nicht ins Modell passt. Den Pfad ergänzt `finish`.
    pub(crate) fn lose(&mut self, line: u32, element: &str, field: Option<&str>, value: &str) {
        if self.losses.len() < LIMIT {
            self.losses.push(Loss {
                line,
                element: element.to_owned(),
                field: field.map(ToOwned::to_owned),
                value: value.to_owned(),
                path: None,
                further: None,
            });
        } else {
            let (_, count) =
                self.more_losses.entry(line).or_insert_with(|| (element.to_owned(), 0));
            *count += 1;
        }
    }

    /// Verzeichnet eine Zeile, die im Modell ganz fehlt. Verluste einzelner Felder gehen
    /// darin auf.
    pub(crate) fn lose_row(&mut self, line: u32, element: &str, text: &str) {
        self.losses.retain(|loss| loss.line != line);
        self.more_losses.remove(&line);
        self.skipped.insert(line);
        self.lose(line, element, None, text);
    }

    /// Meldet eine Zeile, die sich nicht zuordnen lässt, und verwirft sie.
    pub(crate) fn skip(
        &mut self,
        line: u32,
        element: &'static str,
        text: &str,
        code: DiagnosticCode,
    ) {
        self.push(Finding::new(code).line(line).element(element).value(text));
        self.lose_row(line, element, text);
    }

    /// Meldet beim Schreiben eine Angabe, die beim Lesen verloren ging.
    pub(crate) fn push_loss(&mut self, loss: &Loss) {
        let value = loss.further.map_or_else(|| loss.value.clone(), |count| count.to_string());
        let before = self.diagnostics.len();
        self.push(Finding::new(DiagnosticCode::DataLost).line(loss.line).value(value));
        if let Some(diagnostic) = self.diagnostics.get_mut(before)
            && loss.further.is_none()
        {
            diagnostic.element = Some(loss.element.clone());
            diagnostic.field = loss.field.clone();
            diagnostic.path = loss.path.clone();
        }
    }

    /// Ob ein Fehler gemeldet ist.
    pub(crate) const fn has_errors(&self) -> bool {
        let [_, _, errors] = self.counts;
        errors > 0
    }

    /// Schließt den Durchgang ab: ergänzt Pfade und ordnet nach Zeilen.
    pub(crate) fn finish(mut self) -> (Vec<Diagnostic>, Vec<Loss>) {
        for Note { code, element, other, line, count } in core::mem::take(&mut self.notes) {
            self.push(
                Finding::new(code)
                    .severity(Severity::Info)
                    .line(line)
                    .element(element)
                    .value(count.to_string())
                    .expected(other),
            );
        }
        self.places.sort_by_key(|&(line, _)| line);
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
                diagnostic.data_lost = self.is_lost(&losses, line, diagnostic);
                if diagnostic.path.is_none() {
                    diagnostic.path = self.place_of(line).and_then(|place| {
                        self.path(place, diagnostic.element.as_deref(), diagnostic.field.as_deref())
                    });
                }
            }
            // Stabil: Innerhalb einer Zeile bleibt die Reihenfolge der Felder.
            diagnostics.sort_by_key(|d| d.line);
        }

        let more: u32 = self.more_losses.values().map(|(_, count)| count).sum();
        if let Some((&line, (element, _))) = self.more_losses.first_key_value() {
            // Wer die einzelnen Einträge abarbeitet, soll den Rest nicht übersehen.
            losses.push(Loss {
                line,
                element: element.clone(),
                field: None,
                value: String::new(),
                path: None,
                further: Some(more),
            });
        }

        if more > 0 || self.counts.iter().any(|&count| count > LIMIT) {
            let [infos, warnings, errors] = self.counts;
            let lost = LIMIT.min(losses.len()) + more as usize;
            let total = alloc::format!(
                "{errors} errors, {warnings} warnings, {infos} infos, {lost} losses"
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

    /// Setzt voraus, dass `finish` die Stellen nach Zeilen geordnet hat.
    fn place_of(&self, line: u32) -> Option<Place> {
        let index = self.places.binary_search_by_key(&line, |&(line, _)| line).ok()?;
        self.places.get(index).map(|&(_, place)| place)
    }

    fn line_of(&mut self, place: Place) -> Option<u32> {
        /// So viele Suchen kosten etwa so viel wie ein Verzeichnis.
        const SEARCHES: u32 = 32;

        let lines = |(line, found): &(u32, Place)| (*found == place).then_some(*line);
        if self.searches < SEARCHES {
            self.searches += 1;
            return self.places.iter().filter_map(lines).min();
        }
        let places = &self.places;
        let index = self.lines.get_or_insert_with(|| {
            let mut index = BTreeMap::new();
            for &(line, place) in places {
                index
                    .entry(place)
                    .and_modify(|first: &mut u32| *first = line.min(*first))
                    .or_insert(line);
            }
            index
        });
        index.get(&place).copied()
    }

    /// Ob die beanstandete Angabe im Modell fehlt.
    fn is_lost(&self, losses: &[Loss], line: u32, diagnostic: &Diagnostic) -> bool {
        if self.skipped.contains(&line) {
            return true;
        }
        let mut in_line = losses.iter().filter(|loss| loss.line == line);
        match &diagnostic.field {
            Some(field) => in_line.any(|loss| loss.field.as_ref() == Some(field)),
            // Überzählige Felder haben keinen Namen; nur ihr eigener Befund meint sie.
            None => {
                diagnostic.code == DiagnosticCode::UnexpectedFieldCount
                    && in_line.any(|loss| loss.field.is_none())
            }
        }
    }

    /// Ein Feld ohne Gegenstück im Modell zeigt auf den Eintrag selbst.
    fn path(&self, place: Place, element: Option<&str>, field: Option<&str>) -> Option<String> {
        let field = element.zip(field).and_then(|(e, f)| (self.model_field)(self.listenart, e, f));
        place.path(field)
    }
}
