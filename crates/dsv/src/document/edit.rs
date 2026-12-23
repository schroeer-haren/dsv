use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use core::fmt;

use super::lexer::{self, Lexed, RawElement};
use super::{Document, Element, LineKind, field_names};
use crate::diagnostic::Language;

/// Eine Änderung an einem Feld, siehe [`Document::set_fields`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldEdit {
    /// Nummer der Zeile, ab 1.
    pub line: u32,
    /// Name des Felds in der Norm.
    pub field: String,
    /// Der neue Inhalt.
    pub value: String,
}

impl FieldEdit {
    /// Setzt `field` in Zeile `line` auf `value`.
    #[must_use]
    pub fn new(line: u32, field: impl Into<String>, value: impl Into<String>) -> Self {
        Self { line, field: field.into(), value: value.into() }
    }
}

/// Warum sich ein Feld nicht ändern lässt.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditError {
    /// In dieser Zeile steht kein Element.
    NoElement {
        /// Nummer der Zeile.
        line: u32,
    },
    /// Das Element hat kein solches Feld, oder seine Felder sind unbekannt, siehe
    /// [`Element::field_names`](super::Element::field_names).
    UnknownField {
        /// Nummer der Zeile.
        line: u32,
        /// Der verlangte Name.
        field: String,
    },
    /// Der neue Inhalt enthält ein Zeichen, das Feld oder Zeile beendet.
    ForbiddenCharacter {
        /// Nummer der Zeile.
        line: u32,
        /// Das Zeichen.
        character: char,
    },
    /// Vor dem Element steht ein Kommentar, und mit dem neuen Inhalt gälte die ganze Zeile
    /// als Kommentar. Das geschieht, wenn er `*)` enthält.
    NotRepresentable {
        /// Nummer der Zeile.
        line: u32,
    },
}

impl EditError {
    /// Stabile Kennung, etwa `unknown-field`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NoElement { .. } => "no-element",
            Self::UnknownField { .. } => "unknown-field",
            Self::ForbiddenCharacter { .. } => "forbidden-character",
            Self::NotRepresentable { .. } => "not-representable",
        }
    }

    /// Die Meldung als Satz. Der Wortlaut darf sich jederzeit ändern.
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        match (self, language) {
            (Self::NoElement { line }, Language::De) => {
                format!("Zeile {line}: Hier steht kein Element.")
            }
            (Self::NoElement { line }, Language::En) => {
                format!("Line {line}: there is no element.")
            }
            (Self::UnknownField { line, field }, Language::De) => {
                format!("Zeile {line}: Ein Feld „{field}“ ist hier nicht bekannt.")
            }
            (Self::UnknownField { line, field }, Language::En) => {
                format!("Line {line}: no field \"{field}\" is known here.")
            }
            (Self::ForbiddenCharacter { line, character }, Language::De) => {
                format!("Zeile {line}: Das Zeichen {character:?} ist in einem Feld nicht zulässig.")
            }
            (Self::ForbiddenCharacter { line, character }, Language::En) => {
                format!("Line {line}: the character {character:?} is not allowed in a field.")
            }
            (Self::NotRepresentable { line }, Language::De) => format!(
                "Zeile {line}: Mit „*)“ im Feld gälte die Zeile hinter dem Kommentar als gestrichen."
            ),
            (Self::NotRepresentable { line }, Language::En) => format!(
                "Line {line}: with \"*)\" in a field, the line would count as commented out."
            ),
        }
    }
}

/// Der englische Text von [`message`](EditError::message).
impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message(Language::En))
    }
}

impl core::error::Error for EditError {}

/// Das erste Zeichen, das in einem Feld nichts zu suchen hat: das Semikolon, jedes
/// Steuerzeichen und die Zeilentrenner von Unicode. Andere Programme trennen Zeilen auch
/// an einem einzelnen CR, an NEL oder U+2028.
pub(crate) fn forbidden_character(value: &str) -> Option<char> {
    if value.bytes().all(|b| matches!(b, b' '..=b'~') && b != b';') {
        return None;
    }
    value.chars().find(|c| matches!(c, ';' | '\u{2028}' | '\u{2029}') || c.is_control())
}

impl Document {
    /// Ändert ein Feld. Alle anderen Bytes bleiben, wie sie sind.
    ///
    /// Wer viele Felder ändert, nimmt [`set_fields`](Self::set_fields): Jeder Aufruf geht
    /// einmal durch die ganze Datei.
    ///
    /// # Errors
    ///
    /// Siehe [`set_fields`](Self::set_fields).
    pub fn set_field(&mut self, line: u32, field: &str, value: &str) -> Result<(), EditError> {
        self.set_fields([FieldEdit::new(line, field, value)])
    }

    /// Ändert mehrere Felder: alle oder, bei einem Fehler, keins.
    ///
    /// Der neue Inhalt ersetzt das Feld mit seinen Leerzeichen. Alle anderen Bytes bleiben,
    /// mit zwei Ausnahmen, ohne die das Feld nicht zu erkennen wäre: Endet die Zeile vor dem
    /// Feld, entstehen dazwischen leere Felder. Und fehlt ihr das Semikolon am Ende, kommt es
    /// nötigenfalls hinzu. Wird ein Feld mehrmals genannt, gilt die letzte Änderung.
    ///
    /// Welche Felder es gibt, richtet sich nach `FORMAT` **vor** dem Aufruf. Wer die Version
    /// umstellt und dann ein Feld der neuen Version setzen will, braucht zwei Aufrufe:
    ///
    /// ```
    /// use dsv::Document;
    ///
    /// let mut document =
    ///     Document::parse("FORMAT:Vereinsmeldeliste;7;\nTRAINER:1;Meier, Anna;\n")?;
    /// document.set_field(1, "version", "8")?;
    /// document.set_field(2, "geschlecht", "W")?;
    /// assert!(document.as_str().ends_with("TRAINER:1;Meier, Anna;W;\n"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Wenn in einer Zeile kein Element steht, das Feld unbekannt ist oder der neue Inhalt
    /// ein Semikolon, einen Zeilenumbruch oder ein anderes Steuerzeichen enthält, siehe
    /// [`EditError`].
    pub fn set_fields(
        &mut self,
        edits: impl IntoIterator<Item = FieldEdit>,
    ) -> Result<(), EditError> {
        let mut by_line = BTreeMap::<u32, Vec<FieldEdit>>::new();
        for edit in edits {
            if let Some(character) = forbidden_character(&edit.value) {
                return Err(EditError::ForbiddenCharacter { line: edit.line, character });
            }
            by_line.entry(edit.line).or_default().push(edit);
        }

        let mut text = String::with_capacity(self.text.len());
        for line in self.lines() {
            match by_line.remove(&line.number) {
                None => text.push_str(line.text),
                Some(edits) => {
                    let LineKind::Element(element) = line.kind else {
                        return Err(EditError::NoElement { line: line.number });
                    };
                    text.push_str(&edit_line(line.text, element, &edits)?);
                }
            }
            text.push_str(line.ending);
        }
        if let Some((&line, _)) = by_line.first_key_value() {
            return Err(EditError::NoElement { line });
        }
        self.text = text;
        Ok(())
    }
}

/// Die Zeile mit geänderten Feldern.
fn edit_line(line: &str, element: Element<'_>, edits: &[FieldEdit]) -> Result<String, EditError> {
    let number = element.line;
    let mut fields: Vec<&str> = element.raw.raw_fields().collect();
    for FieldEdit { field, value, .. } in edits {
        let position = field_names(element.schema, element.raw.name)
            .position(|name| name == field)
            .ok_or_else(|| EditError::UnknownField { line: number, field: field.clone() })?;
        if fields.len() <= position {
            fields.resize(position + 1, "");
        }
        if let Some(slot) = fields.get_mut(position) {
            *slot = value.as_str();
        }
    }

    let list = fields.join(";");
    let (before, after) = element.raw.around_list(line);
    let colon = if element.raw.has_list() { "" } else { ":" };
    ["", ";"]
        .into_iter()
        .map(|end| [before, colon, list.as_str(), end, after].concat())
        .find(|edited| still_means(edited, element.raw, &fields))
        .ok_or(EditError::NotRepresentable { line: number })
}

/// Ob die Zeile noch dasselbe Element mit denselben Kommentaren ist und genau diese Felder hat.
fn still_means(line: &str, original: RawElement<'_>, fields: &[&str]) -> bool {
    let Lexed::Element(edited) = lexer::lex(line) else {
        return false;
    };
    (edited.name, edited.comment, edited.leading_comment)
        == (original.name, original.comment, original.leading_comment)
        && (edited.terminated || !original.terminated)
        && edited.fields().eq(fields.iter().map(|field| lexer::trim(field)))
}
