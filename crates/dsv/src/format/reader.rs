use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::{check_cell, check_format};
use crate::check::rows::{Origin, RowRules};
use crate::diagnostic::{
    DiagnosticCode, Finding, MAX_VALUE, Place, ReadError, Report, Severity, shorten,
};
use crate::document::edit::forbidden_character;
use crate::document::lexer::{self, BOM, Fields, Lexed, RawElement};
use crate::document::trim;
use crate::schema::{
    Cell, ElementDef, FieldDef, FieldType, ListDef, Listenart, ReadCells, Version, list_def,
};

/// Listenart und Version aus dem Element `FORMAT`.
pub(crate) struct Header {
    pub(crate) version: Version,
    pub(crate) listenart: Listenart,
}

/// Liest das Element `FORMAT`; ohne es bliebe jede weitere Zuordnung geraten.
pub(crate) fn header(text: &str) -> Result<Header, ReadError> {
    let format = lexer::find_format(text).ok_or(ReadError::NotDsv)?;
    let mut fields = format.fields();
    let listenart = fields.next().unwrap_or_default();
    let version = fields.next().unwrap_or_default();
    // Die Version zuerst: Eine DSV6-Datei soll an ihrer Version scheitern.
    let version = version.parse().ok().and_then(Version::from_number).ok_or_else(|| {
        ReadError::UnsupportedVersion { found: shorten(version, MAX_VALUE).into() }
    })?;
    let listenart = Listenart::from_name(listenart).ok_or_else(|| ReadError::UnknownListenart {
        found: shorten(listenart, MAX_VALUE).into(),
    })?;
    Ok(Header { version, listenart })
}

/// Eine Elementzeile, die zur Listenart gehört.
#[derive(Clone, Copy)]
pub(crate) struct SourceRow<'a> {
    pub(crate) line: u32,
    pub(crate) def: &'static ElementDef,
    /// Die ganze Zeile, für den Fall, dass sie nicht ins Modell passt.
    pub(crate) text: &'a str,
    raw: RawElement<'a>,
}

impl<'a> SourceRow<'a> {
    /// Der Text des Kommentars hinter dem letzten Feld, ohne seine Klammern. `place` ist der
    /// Eintrag im Modell, zu dem er gehört.
    ///
    /// Was der Schreiber in einem Kommentar nicht annimmt, wird mit einer Warnung ersetzt: An einer
    /// Bemerkung soll das Schreiben einer gelesenen Liste nicht scheitern.
    pub(crate) fn kommentar(&self, place: Place, report: &mut Report) -> Option<String> {
        let inside = trim(self.raw.comment?.strip_prefix("(*")?.strip_suffix("*)")?);
        let bracket = ["(*", "*)"].into_iter().find(|bracket| inside.contains(bracket));
        let found = bracket
            .map(ToOwned::to_owned)
            .or_else(|| forbidden_character(inside).map(|c| format!("U+{:04X}", u32::from(c))));
        let Some(found) = found else {
            return (!inside.is_empty()).then(|| inside.to_owned());
        };
        report.push(
            Finding::new(DiagnosticCode::ForbiddenCharacter)
                .line(self.line)
                .place(place.field("kommentar"))
                .element(self.def.name)
                .value(found),
        );
        let mut text = inside.replace(';', ",");
        // Einzeln ersetzt, können neue Klammern entstehen, etwa aus `(*)*)`.
        while text.contains("(*") || text.contains("*)") {
            text = text.replace("(*", " ").replace("*)", " ");
        }
        let text =
            text.replace(|c: char| forbidden_character(c.encode_utf8(&mut [0; 4])).is_some(), " ");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = trim(&text);
        (!text.is_empty()).then(|| text.to_owned())
    }

    /// Liest die Felder und meldet jeden Mangel daran.
    pub(crate) fn read<T>(
        &self,
        report: &mut Report,
        read: impl FnOnce(&str, &mut CellReader<'a, '_>) -> T,
    ) -> T {
        let mut cells = CellReader {
            line: self.line,
            def: self.def,
            fields: self.raw.fields(),
            defs: self.def.fields.iter(),
            missing: 0,
            report,
        };
        let row = read(self.def.name, &mut cells);
        cells.finish();
        row
    }
}

/// Die Zeilen einer Datei in ihrer Reihenfolge, ohne den Rahmen.
pub(crate) struct RowSource<'a> {
    text: &'a str,
    list: &'static ListDef,
}

impl<'a> RowSource<'a> {
    pub(crate) fn new(text: &'a str, listenart: Listenart) -> Self {
        Self { text, list: list_def(listenart) }
    }

    /// Geht alle Zeilen durch und prüft dabei Rahmen, Zeichen und Häufigkeiten.
    pub(crate) fn for_each(
        &self,
        report: &mut Report,
        mut visit: impl FnMut(SourceRow<'a>, &mut Report),
    ) {
        if self.text.starts_with(BOM) {
            report.push(Finding::new(DiagnosticCode::UnexpectedBom).line(1));
        }
        let mut counts = vec![0_u32; self.list.elements.len()];
        let mut rules = RowRules::new(self.list, report.version);
        let mut frame = Frame::default();
        let mut repeated = Repeated::default();

        let mut wrong_ending = false;
        for line in lexer::lines(self.text) {
            if matches!(line.ending, "\r" | "\r\r\n") && !wrong_ending {
                wrong_ending = true;
                report.push(Finding::new(DiagnosticCode::UnexpectedLineEnding).line(line.number));
            }
            if line.text.contains(char::REPLACEMENT_CHARACTER) {
                report.push(Finding::new(DiagnosticCode::ReplacementCharacter).line(line.number));
            }
            let raw = match lexer::lex(line.text) {
                Lexed::Element(raw) => raw,
                Lexed::Comment { malformed, lost } => {
                    if malformed {
                        let finding = Finding::new(DiagnosticCode::MalformedComment);
                        report.push(finding.line(line.number));
                    }
                    if let Some(name) = lost {
                        report.lose_row(line.number, name, lexer::trim(line.text));
                    }
                    continue;
                }
                Lexed::Blank => continue,
            };
            if raw.leading_comment.is_some() {
                let finding = Finding::new(DiagnosticCode::ElementAfterComment).line(line.number);
                report.push(finding.value(raw.name));
            }
            if frame.element(raw, line.number, report) {
                continue;
            }
            let position =
                self.list.elements.iter().position(|o| o.def.name.eq_ignore_ascii_case(raw.name));
            let found =
                position.and_then(|p| Some((p, self.list.elements.get(p)?, counts.get_mut(p)?)));
            let Some((position, occurrence, count)) = found else {
                report.push(
                    Finding::new(DiagnosticCode::UnknownElement).line(line.number).value(raw.name),
                );
                report.lose_row(line.number, raw.name, lexer::trim(line.text));
                continue;
            };
            *count += 1;
            let def = occurrence.def;
            // Der Inhalt kommt trotzdem ins Modell; verloren geht er so nicht.
            if !occurrence.exists_in(report.version) {
                report.push(
                    Finding::new(DiagnosticCode::NotInVersion).line(line.number).element(def.name),
                );
            }
            if !raw.terminated {
                report.push(
                    Finding::new(DiagnosticCode::UnterminatedFieldList)
                        .line(line.number)
                        .element(def.name),
                );
            }
            let list = raw.list().unwrap_or_default();
            rules.row(position, def, list, Origin::Line(line.number), report);
            let text = lexer::trim(line.text);
            repeated.add(line.number, def.name, text);
            visit(SourceRow { line: line.number, def, text, raw }, report);
        }

        rules.finish(report);
        repeated.finish(report);
        frame.finish(report);
        super::writer::check_counts(self.list, &counts, report);
    }
}

/// Findet Zeilen, die eine frühere wörtlich wiederholen.
///
/// Verglichen werden Prüfsummen, weil Zeilen lange gleich beginnen und das Ordnen der Texte
/// ein Viertel der Lesezeit kostete. Bei gleicher Summe entscheidet der Text.
#[derive(Default)]
struct Repeated<'a> {
    /// Prüfsumme und Stelle in `rows`. Klein, weil sie beim Ordnen wandern.
    sums: Vec<(u64, u32)>,
    rows: Vec<(u32, &'static str, &'a str)>,
}

impl<'a> Repeated<'a> {
    fn add(&mut self, line: u32, element: &'static str, text: &'a str) {
        // FNV-1a über je acht Bytes.
        let mix = |sum: u64, word: u64| (sum ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(29);
        let (words, rest) = text.as_bytes().as_chunks::<8>();
        let start = 0xcbf2_9ce4_8422_2325;
        let sum = words.iter().fold(start, |sum, word| mix(sum, u64::from_le_bytes(*word)));
        let sum = rest.iter().fold(sum, |sum, byte| mix(sum, u64::from(*byte)));
        self.sums.push((sum, u32::try_from(self.rows.len()).unwrap_or(u32::MAX)));
        self.rows.push((line, element, text));
    }

    fn finish(mut self, report: &mut Report) {
        self.sums.sort_unstable();
        for pair in self.sums.windows(2) {
            let &[(first, a), (second, b)] = pair else { continue };
            if first == second
                && let (Some((_, _, text)), Some((line, element, again))) =
                    (self.rows.get(a as usize), self.rows.get(b as usize))
                && text == again
            {
                report.note_repeated(*line, element);
            }
        }
    }
}

/// Listenart und Version.
const FORMAT_FIELDS: usize = 2;

/// `FORMAT` und `DATEIENDE` rahmen die Datei ein.
#[derive(Default)]
struct Frame {
    elements: u32,
    formats: u32,
    ends: u32,
    /// Zeile eines `DATEIENDE`, solange kein weiteres Element folgt.
    open_end: Option<u32>,
}

impl Frame {
    /// Zählt ein Element; `true`, wenn es zum Rahmen gehört.
    fn element(&mut self, raw: RawElement<'_>, line: u32, report: &mut Report) -> bool {
        let name = raw.name;
        self.elements += 1;
        if let Some(end) = self.open_end.take() {
            report.push(
                Finding::new(DiagnosticCode::ElementOrderViolation).line(end).element("DATEIENDE"),
            );
        }
        if name.eq_ignore_ascii_case("FORMAT") {
            self.formats += 1;
            if self.formats == 1 {
                check_listenart(raw, line, report);
            }
            check_frame_fields("FORMAT", FORMAT_FIELDS, raw, line, report);
            if self.formats > 1 {
                // Es gilt das erste; ein zweites könnte etwas anderes sagen.
                report.lose_row(line, "FORMAT", &raw.fields().collect::<Vec<_>>().join(";"));
            }
            if self.elements > 1 && self.formats == 1 {
                report.push(
                    Finding::new(DiagnosticCode::ElementOrderViolation)
                        .line(line)
                        .element("FORMAT"),
                );
            }
            return true;
        }
        if name.eq_ignore_ascii_case("DATEIENDE") {
            self.ends += 1;
            check_frame_fields("DATEIENDE", 0, raw, line, report);
            self.open_end = Some(line);
            return true;
        }
        false
    }

    fn finish(&self, report: &mut Report) {
        if self.ends == 0 {
            report.push(Finding::new(DiagnosticCode::MissingElement).element("DATEIENDE"));
        }
        for (name, count) in [("FORMAT", self.formats), ("DATEIENDE", self.ends)] {
            if count > 1 {
                report.push(
                    Finding::new(DiagnosticCode::CardinalityViolation)
                        .element(name)
                        .value(count.to_string())
                        .expected("1"),
                );
            }
        }
    }
}

/// Die Listenart gilt in jeder Schreibweise, die Norm kennt aber nur eine.
fn check_listenart(raw: RawElement<'_>, line: u32, report: &mut Report) {
    let found = raw.fields().next().unwrap_or_default();
    let expected = report.listenart.name();
    if found != expected {
        report.push(
            Finding::new(DiagnosticCode::UnknownCode)
                .severity(Severity::Warning)
                .line(line)
                .element("FORMAT")
                .field("listart")
                .value(found)
                .expected(expected),
        );
    }
}

/// Prüft die Feldliste eines Rahmenelements. Was darin zu viel ist, steht nirgends im Modell.
fn check_frame_fields(
    element: &'static str,
    expected: usize,
    raw: RawElement<'_>,
    line: u32,
    report: &mut Report,
) {
    if !raw.terminated {
        report
            .push(Finding::new(DiagnosticCode::UnterminatedFieldList).line(line).element(element));
    }
    let count = raw.fields().count();
    let surplus: Vec<_> = raw.fields().skip(expected).collect();
    let lost = surplus.iter().any(|value| !value.is_empty());
    // `DATEIENDE:` ohne Inhalt sagt dasselbe wie `DATEIENDE`.
    if lost || (expected > 0 && count != expected) {
        report.push(
            Finding::new(DiagnosticCode::UnexpectedFieldCount)
                .line(line)
                .element(element)
                .value(count.to_string())
                .expected(expected.to_string()),
        );
    }
    if lost {
        report.lose(line, element, None, &surplus.join(";"));
    }
}

/// Liest die Felder einer Zeile der Reihe nach und meldet jeden Mangel.
pub(crate) struct CellReader<'a, 'r> {
    line: u32,
    def: &'static ElementDef,
    fields: Fields<'a>,
    defs: core::slice::Iter<'static, FieldDef>,
    missing: u32,
    report: &'r mut Report,
}

impl CellReader<'_, '_> {
    fn finding(&self, code: DiagnosticCode, field: &'static str) -> Finding {
        Finding::new(code).line(self.line).element(self.def.name).field(field)
    }

    fn lose(&mut self, field: &'static str, value: &str) {
        self.report.lose(self.line, self.def.name, Some(field), value);
    }

    /// Meldet fehlende und überzählige Felder.
    fn finish(mut self) {
        let surplus: Vec<_> = self.fields.by_ref().collect();
        if self.missing == 0 && surplus.is_empty() {
            return;
        }
        let version = self.report.version;
        let expected = self.def.fields.iter().filter(|f| f.exists_in(version)).count();
        let found = expected + surplus.len() - self.missing as usize;
        self.report.push(
            Finding::new(DiagnosticCode::UnexpectedFieldCount)
                .line(self.line)
                .element(self.def.name)
                .value(found.to_string())
                .expected(expected.to_string()),
        );
        if surplus.iter().any(|value| !value.is_empty()) {
            self.report.lose(self.line, self.def.name, None, &surplus.join(";"));
        }
    }
}

impl<'a> ReadCells<'a> for CellReader<'a, '_> {
    fn read<T: FieldType>(&mut self) -> Cell<'a, T::Value<'a>> {
        let Some(def) = self.defs.next() else {
            return Cell::Empty;
        };
        let version = self.report.version;
        if !def.exists_in(version) {
            return Cell::Empty;
        }
        let raw = self.fields.next().unwrap_or_else(|| {
            self.missing += 1;
            ""
        });

        if raw.is_empty() {
            if def.required {
                self.report.push(self.finding(DiagnosticCode::MissingRequiredField, def.name));
                // Sonst entstünde beim Schreiben aus dem leeren Feld die gültige
                // Aussage „keine Angabe“.
                if def.none.is_some() {
                    self.lose(def.name, "");
                }
            }
            return def.default.and_then(|text| T::decode(text, version)).into();
        }
        if def.is_none(raw) {
            return Cell::Empty;
        }

        let value = T::decode(def.spelling(raw), version);
        let (listenart, strict) = (self.report.listenart, self.report.rejects_wrong_form());
        let problem = check_cell(def, raw, version, listenart, true);
        let in_range = def.range.is_none() || problem.is_none();
        match value {
            Some(value) if in_range => {
                let problem = problem.or_else(|| check_format(def, raw, strict));
                if let Some(problem) = problem {
                    let mut finding = self.finding(problem.code, def.name).value(raw);
                    if let Some(severity) = problem.severity {
                        finding = finding.severity(severity);
                    }
                    if !problem.expected.is_empty() {
                        finding = finding.expected(problem.expected);
                    }
                    self.report.push(finding);
                }
                Cell::Value(value)
            }
            _ => {
                let (code, expected) = match problem {
                    Some(problem) => (problem.code, problem.expected),
                    None => (DiagnosticCode::InvalidValue, T::expected(raw)),
                };
                self.report.push(self.finding(code, def.name).value(raw).expected(expected));
                self.lose(def.name, raw);
                Cell::Invalid(raw)
            }
        }
    }
}
