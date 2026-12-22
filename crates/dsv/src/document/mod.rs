//! Verlustfreie Ebene: die Datei als Text, Zeile für Zeile.

pub(crate) mod edit;
pub(crate) mod lexer;

use alloc::string::String;

pub use edit::{EditError, FieldEdit};
use lexer::RawElement;

use crate::diagnostic::ReadError;
use crate::schema::{FieldDef, Listenart, Version, list_def};

/// Eine DSV-Datei, wie sie dasteht.
///
/// Der Text bleibt am Stück erhalten, auch Kommentare, Leerzeilen, Zeilenenden und eine
/// Bytereihenfolge-Marke. Unverändert zurückgeschrieben ergibt sich dieselbe Datei. Anders
/// als [`read`](crate::read) nimmt `Document` jede Version und jede Listenart an.
///
/// ```
/// use dsv::Document;
///
/// let bytes = "FORMAT:Vereinsergebnisliste;8;\r\nDATEIENDE\r\n".as_bytes();
/// let document = Document::parse(bytes)?;
/// assert_eq!(document.listenart(), Some("Vereinsergebnisliste"));
/// assert_eq!(document.as_bytes(), bytes);
/// # Ok::<(), dsv::ReadError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    text: String,
}

impl Document {
    /// Nimmt eine Datei an.
    ///
    /// # Errors
    ///
    /// Wenn die Eingabe leer oder nicht in UTF-8 geschrieben ist.
    pub fn parse(data: impl AsRef<[u8]>) -> Result<Self, ReadError> {
        lexer::decode(data.as_ref()).map(|text| Self { text: text.into() })
    }

    /// Der ganze Text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Die Datei als Bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }

    /// Die Listenart, wie sie im Element `FORMAT` steht.
    #[must_use]
    pub fn listenart(&self) -> Option<&str> {
        self.format_field(0)
    }

    /// Die Version, wie sie im Element `FORMAT` steht.
    #[must_use]
    pub fn version(&self) -> Option<&str> {
        self.format_field(1)
    }

    /// Alle Zeilen in ihrer Reihenfolge; zusammen ergeben sie den Text.
    pub fn lines(&self) -> impl Iterator<Item = Line<'_>> {
        let schema = self.schema();
        lexer::lines(&self.text).map(move |line| Line {
            number: line.number,
            text: line.text,
            ending: line.ending,
            kind: match lexer::lex(line.text) {
                lexer::Lexed::Blank => LineKind::Blank,
                lexer::Lexed::Comment { .. } => LineKind::Comment,
                lexer::Lexed::Element(raw) => {
                    LineKind::Element(Element { line: line.number, raw, schema })
                }
            },
        })
    }

    /// Alle Elemente in ihrer Reihenfolge.
    pub fn elements(&self) -> impl Iterator<Item = Element<'_>> {
        self.lines().filter_map(|line| match line.kind {
            LineKind::Element(element) => Some(element),
            LineKind::Comment | LineKind::Blank => None,
        })
    }

    fn format_field(&self, index: usize) -> Option<&str> {
        lexer::find_format(&self.text)?.fields().nth(index)
    }

    fn schema(&self) -> Option<Schema> {
        let listenart = Listenart::from_name(self.listenart()?)?;
        let version = self.version()?.parse().ok().and_then(Version::from_number)?;
        Some(Schema { listenart, version })
    }
}

/// Listenart und Version einer Datei, deren Felder das Schema kennt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Schema {
    listenart: Listenart,
    version: Version,
}

impl Schema {
    /// Die Stelle eines Felds in seinem Element.
    fn position(self, element: &str, field: &str) -> Option<usize> {
        let def = list_def(self.listenart)?.find(element)?;
        def.fields
            .iter()
            .filter(|f: &&FieldDef| f.exists_in(self.version))
            .position(|f| f.name == field)
    }
}

/// Eine Zeile der Datei.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Line<'a> {
    /// Nummer, ab 1.
    pub number: u32,
    /// Inhalt ohne Zeilenende.
    pub text: &'a str,
    /// `\r\n`, `\n` oder leer am Ende der Datei.
    pub ending: &'a str,
    /// Was in der Zeile steht.
    pub kind: LineKind<'a>,
}

/// Was in einer Zeile steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind<'a> {
    /// Ein Element der Norm.
    Element(Element<'a>),
    /// Nur ein Kommentar.
    Comment,
    /// Nichts oder nur Leerzeichen.
    Blank,
}

/// Ein Element der Norm mit seinen Feldern im Rohtext.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Element<'a> {
    line: u32,
    raw: RawElement<'a>,
    schema: Option<Schema>,
}

impl<'a> Element<'a> {
    /// Nummer der Zeile, ab 1.
    #[must_use]
    pub const fn line(&self) -> u32 {
        self.line
    }

    /// Name des Elements, wie er in der Datei steht.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.raw.name
    }

    /// Felder ohne umgebende Leerzeichen.
    pub fn fields(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.raw.fields()
    }

    /// Ein Feld nach seinem Namen in der Norm, etwa `vereinDesKampfrichters`.
    ///
    /// `None`, wenn das Element kein solches Feld hat oder die Datei zu einer Listenart
    /// oder Version gehört, deren Felder die Bibliothek nicht kennt.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&'a str> {
        self.raw.fields().nth(self.schema?.position(self.raw.name, name)?)
    }

    /// Ein Kommentar hinter dem letzten Feld.
    #[must_use]
    pub const fn comment(&self) -> Option<&'a str> {
        self.raw.comment
    }
}
