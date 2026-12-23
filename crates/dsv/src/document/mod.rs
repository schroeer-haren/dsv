//! Verlustfreie Ebene: die Datei als Text, Zeile für Zeile.

pub(crate) mod edit;
pub(crate) mod lexer;

use alloc::string::String;

pub use edit::{EditError, FieldEdit};
use lexer::RawElement;
pub(crate) use lexer::trim;

use crate::api::ReadOptions;
use crate::diagnostic::ReadError;
use crate::schema::{FieldDef, Listenart, Version, list_def};

/// Eine DSV-Datei, wie sie dasteht.
///
/// Der Text bleibt am Stück erhalten, auch Kommentare, Leerzeilen, Zeilenenden und eine
/// Bytereihenfolge-Marke. Unverändert zurückgeschrieben ergibt sich dieselbe Datei. Anders
/// als [`read`](crate::read) nimmt `Document` jede Version und jede Listenart an, auch DSV6,
/// und jede noch so kaputte Zeile. Befunde gibt es hier nicht.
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
///
/// Einen Mangel in einer fremden Datei beheben, ohne sonst ein Byte zu ändern:
///
/// ```
/// use dsv::{Document, FieldEdit};
///
/// let mut document = Document::parse(
///     "FORMAT:Vereinsergebnisliste;8;\nKAMPFGERICHT:1;SCH;Meier, Jan;; (* Bahn 1 *)\n",
/// )?;
/// let edits: Vec<FieldEdit> = document
///     .elements()
///     .filter(|e| e.field("vereinDesKampfrichters") == Some(""))
///     .map(|e| FieldEdit::new(e.line(), "vereinDesKampfrichters", "SV Musterstadt"))
///     .collect();
/// document.set_fields(edits)?;
/// assert!(document.as_str().ends_with("Meier, Jan;SV Musterstadt; (* Bahn 1 *)\n"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    name: Option<String>,
    text: String,
}

impl Document {
    /// Nimmt eine Datei an, auch eine gepackte (`.DSV8z`); dann geht es um die Datei darin. Eine
    /// andere Grenze für die Größe setzt
    /// [`ReadOptions::read_document`](crate::ReadOptions::read_document).
    ///
    /// # Errors
    ///
    /// Wenn die Eingabe leer oder nicht in UTF-8 geschrieben ist oder sich nicht entpacken lässt
    /// oder größer als 16 MiB ist.
    pub fn parse(data: impl AsRef<[u8]>) -> Result<Self, ReadError> {
        ReadOptions::new().read_document(data)
    }

    pub(crate) fn new(name: Option<String>, text: &str) -> Self {
        Self { name, text: text.into() }
    }

    /// Name der Datei, die in einer gepackten steckt; `None` bei einer ungepackten.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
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
                lexer::Lexed::Comment { malformed: false, .. } => LineKind::Comment,
                lexer::Lexed::Comment { malformed: true, .. } => LineKind::MalformedComment,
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
            LineKind::Comment | LineKind::MalformedComment | LineKind::Blank => None,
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

/// Das Element `FORMAT` ist in jeder Listenart und Version gleich und steht deshalb nicht
/// in den Tabellen des Schemas.
const FORMAT_FIELDS: [&str; 2] = ["listart", "version"];

/// Die Namen der Felder eines Elements in ihrer Reihenfolge; leer, wenn sie unbekannt sind.
fn field_names(
    schema: Option<Schema>,
    element: &str,
) -> impl Iterator<Item = &'static str> + use<> {
    let is_format = element.eq_ignore_ascii_case("FORMAT");
    let format = is_format.then_some(FORMAT_FIELDS).into_iter().flatten();
    let def = schema.and_then(|s| Some((s.version, list_def(s.listenart).find(element)?)));
    let listed = def.into_iter().flat_map(|(version, def)| {
        def.fields.iter().filter(move |f: &&FieldDef| f.exists_in(version)).map(|f| f.name)
    });
    format.chain(listed)
}

/// Eine Zeile der Datei.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Line<'a> {
    /// Nummer, ab 1.
    pub number: u32,
    /// Inhalt ohne Zeilenende.
    pub text: &'a str,
    /// `\r\n`, `\n`, in mangelhaften Dateien `\r` oder `\r\r\n`; leer am Ende der Datei.
    pub ending: &'a str,
    /// Was in der Zeile steht.
    pub kind: LineKind<'a>,
}

/// Was in einer Zeile steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LineKind<'a> {
    /// Ein Element der Norm.
    Element(Element<'a>),
    /// Nur Kommentare, auch eine auskommentierte Zeile.
    Comment,
    /// Die Zeile beginnt mit `(*`, aber der Kommentar ist nicht geschlossen, oder dahinter
    /// steht etwas, das nicht sicher ein Element ist. Beim Lesen zählt sie nicht.
    MalformedComment,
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

    /// Die Namen der Felder nach der Norm, in der Reihenfolge von [`fields`](Self::fields).
    ///
    /// Leer, wenn die Bibliothek das Element nicht kennt oder die Datei zu einer anderen
    /// Listenart oder Version gehört, etwa zu DSV6. Eine mangelhafte Zeile kann mehr oder
    /// weniger Felder haben als Namen.
    pub fn field_names(&self) -> impl Iterator<Item = &'static str> + use<> {
        field_names(self.schema, self.raw.name)
    }

    /// Ein Feld nach seinem Namen in der Norm, etwa `vereinDesKampfrichters`.
    ///
    /// `None`, wenn das Element kein solches Feld hat, die Zeile davor endet oder die Namen
    /// unbekannt sind, siehe [`field_names`](Self::field_names).
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&'a str> {
        self.raw.fields().nth(self.field_names().position(|n| n == name)?)
    }

    /// Ein Kommentar hinter dem letzten Feld, mit seinen Klammern.
    #[must_use]
    pub const fn comment(&self) -> Option<&'a str> {
        self.raw.comment
    }

    /// Kommentare vor dem Element in derselben Zeile, mit ihren Klammern.
    #[must_use]
    pub const fn leading_comment(&self) -> Option<&'a str> {
        self.raw.leading_comment
    }
}
