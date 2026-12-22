use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};
use core::fmt;

use super::{Document, LineKind, lexer};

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
    /// Das Element hat kein solches Feld.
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
}

impl EditError {
    /// Stabile Kennung, etwa `unknown-field`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NoElement { .. } => "no-element",
            Self::UnknownField { .. } => "unknown-field",
            Self::ForbiddenCharacter { .. } => "forbidden-character",
        }
    }
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoElement { line } => write!(f, "line {line}: there is no element"),
            Self::UnknownField { line, field } => {
                write!(f, "line {line}: the element has no field {field}")
            }
            Self::ForbiddenCharacter { line, character } => {
                write!(f, "line {line}: the character {character:?} is not allowed in a field")
            }
        }
    }
}

impl core::error::Error for EditError {}

/// Das erste Zeichen, das in einem Feld nichts zu suchen hat: das Semikolon, jedes
/// Steuerzeichen und die Zeilentrenner von Unicode. Andere Programme trennen Zeilen auch
/// an einem einzelnen CR, an NEL oder U+2028.
pub(crate) fn forbidden_character(value: &str) -> Option<char> {
    value.chars().find(|c| matches!(c, ';' | '\u{2028}' | '\u{2029}') || c.is_control())
}

impl Document {
    /// Ändert ein Feld. Alle anderen Bytes bleiben, wie sie sind.
    ///
    /// # Errors
    ///
    /// Siehe [`set_fields`](Self::set_fields).
    pub fn set_field(&mut self, line: u32, field: &str, value: &str) -> Result<(), EditError> {
        self.set_fields([FieldEdit::new(line, field, value)])
    }

    /// Ändert mehrere Felder: alle oder, bei einem Fehler, keins.
    ///
    /// # Errors
    ///
    /// Wenn in einer Zeile kein Element steht, das Element das Feld nicht hat oder der neue
    /// Inhalt ein Semikolon, einen Zeilenumbruch oder ein anderes Steuerzeichen enthält.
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

        let schema = self.schema();
        let mut text = String::with_capacity(self.text.len());
        for line in self.lines() {
            let Some(edits) = by_line.remove(&line.number) else {
                text.push_str(line.text);
                text.push_str(line.ending);
                continue;
            };
            let LineKind::Element(element) = line.kind else {
                return Err(EditError::NoElement { line: line.number });
            };
            let mut fields: Vec<String> = element.raw.raw_fields().map(ToOwned::to_owned).collect();
            for edit in edits {
                let slot = schema
                    .and_then(|s| s.position(element.name(), &edit.field))
                    .and_then(|position| fields.get_mut(position));
                match slot {
                    Some(slot) => *slot = edit.value,
                    None => {
                        return Err(EditError::UnknownField {
                            line: line.number,
                            field: edit.field,
                        });
                    }
                }
            }
            push_line(&mut text, line.text, &fields);
            text.push_str(line.ending);
        }
        if let Some((&line, _)) = by_line.first_key_value() {
            return Err(EditError::NoElement { line });
        }
        self.text = text;
        Ok(())
    }
}

/// Schreibt eine Zeile mit neuen Feldern. Was vor und hinter der Feldliste steht, bleibt.
fn push_line(text: &mut String, line: &str, fields: &[String]) {
    let Some((name, rest)) = line.split_once(':') else {
        text.push_str(line);
        return;
    };
    let length = match lexer::lex(line) {
        lexer::Lexed::Element(element) => {
            element.raw_fields().map(|f| f.len() + 1).sum::<usize>().saturating_sub(1)
        }
        lexer::Lexed::Blank | lexer::Lexed::Comment { .. } => 0,
    };
    text.push_str(name);
    text.push(':');
    text.push_str(&fields.join(";"));
    text.push_str(rest.get(length..).unwrap_or_default());
}
