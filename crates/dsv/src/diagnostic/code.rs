use core::fmt;

use super::{Direction, Severity};

/// Kennungen der Befunde mit ihrer Schwere beim Lesen und beim Schreiben. Beide
/// Angaben sind Pflicht; `Never` steht, wo der Fall nicht entstehen kann.
macro_rules! diagnostic_codes {
    ($($(#[doc = $doc:literal])+ $variant:ident = $code:literal, read $read:ident, write $write:ident;)+) => {
        /// Stabile Kennung eines Befunds.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum DiagnosticCode {
            $($(#[doc = $doc])+ $variant,)+
        }

        impl DiagnosticCode {
            /// Die Kennung als Text, etwa `missing-required-field`.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            pub(crate) const fn severity(self, direction: Direction) -> Severity {
                match (self, direction) {
                    $(
                        (Self::$variant, Direction::Read) => severity!($read),
                        (Self::$variant, Direction::Write) => severity!($write),
                    )+
                }
            }
        }

        #[cfg(feature = "tooling")]
        impl ts_rs::TS for DiagnosticCode {
            type WithoutGenerics = Self;
            type OptionInnerType = Self;

            fn docs() -> Option<alloc::string::String> {
                Some(ts_rs::format_docs(&[" Stabile Kennung eines Befunds."]))
            }

            fn name(_: &ts_rs::Config) -> alloc::string::String {
                "DiagnosticCode".into()
            }

            fn inline(_: &ts_rs::Config) -> alloc::string::String {
                [$(concat!("'", $code, "'")),+].join(" | ")
            }
        }
    };
}

macro_rules! severity {
    // Kann nicht entstehen; geschähe es doch, wäre Strenge richtig.
    (Never) => {
        Severity::Error
    };
    ($severity:ident) => {
        Severity::$severity
    };
}

diagnostic_codes! {
    /// Ein Pflichtfeld ist leer.
    MissingRequiredField = "missing-required-field", read Error, write Error;
    /// Ein vorgeschriebenes Element fehlt.
    MissingElement = "missing-element", read Error, write Error;
    /// Ein Element kommt zu oft vor.
    CardinalityViolation = "cardinality-violation", read Error, write Error;
    /// Zwei Elemente schließen sich aus.
    MutuallyExclusiveElements = "mutually-exclusive-elements", read Error, write Error;
    /// Ein Wert passt nicht zum Datentyp oder verstößt gegen eine Regel.
    InvalidValue = "invalid-value", read Error, write Error;
    /// Ein Code steht nicht in der Werteliste.
    UnknownCode = "unknown-code", read Error, write Error;
    /// Den Code gibt es, aber die Norm nennt ihn an dieser Stelle nicht, etwa ein Finale in
    /// einer Meldeliste. Er gilt trotzdem, beim Lesen wie beim Schreiben.
    UnlistedCode = "unlisted-code", read Info, write Info;
    /// Feld oder Code gibt es in dieser Version nicht.
    NotInVersion = "not-in-version", read Error, write Error;
    /// Das Element gehört nicht zu dieser Listenart.
    UnknownElement = "unknown-element", read Error, write Never;
    /// Die Zeile ließ sich nicht zuordnen und fehlt im Modell.
    RowSkipped = "row-skipped", read Error, write Never;
    /// Beim Lesen ging eine Angabe verloren, siehe `losses`.
    DataLost = "data-lost", read Never, write Error;
    /// In dieser Listenart ist für die Angabe kein Platz.
    NotInListenart = "not-in-listenart", read Never, write Error;
    /// Ein Start ohne Platzierung lässt sich nicht schreiben.
    StartWithoutWertung = "start-without-wertung", read Never, write Error;
    /// Ein Verweis zeigt ins Leere.
    DanglingReference = "dangling-reference", read Warning, write Error;
    /// Dieselbe Kennung bezeichnet Verschiedenes.
    AmbiguousReference = "ambiguous-reference", read Warning, write Error;
    /// Eine Angabe steht doppelt da.
    DuplicateEntry = "duplicate-entry", read Warning, write Error;
    /// Ein Wert ist lesbar, hat aber nicht die Form, die die Norm beschreibt, etwa eine
    /// DSV-ID mit fünf Stellen.
    ImplausibleValue = "implausible-value", read Warning, write Error;
    /// Zwei Angaben, die jede für sich stimmen, passen nicht zusammen, etwa ein Meldeschluss
    /// nach dem letzten Abschnitt.
    ContradictoryValue = "contradictory-value", read Warning, write Warning;
    /// Wertungsklassen nennen den jüngeren Jahrgang zuerst. Sie gelten trotzdem, und gemeldet
    /// wird es einmal je Liste. `write` ordnet sie.
    SwappedBounds = "swapped-bounds", read Info, write Info;
    /// Eine Zeile wiederholt eine frühere wörtlich.
    RepeatedRow = "repeated-row", read Info, write Never;
    /// Eine offene Klasse steht als `AK;0;0` da. Sie bedeutet dasselbe wie `JG;0;0`, und so
    /// schreibt `write` sie.
    OpenAgeClass = "open-age-class", read Info, write Never;
    /// Ein Start passt nicht zum Wettkampf: einzeln zu einer Staffel, als Staffel zu einem
    /// Einzelwettkampf oder zu einem Finale.
    StartTypeMismatch = "start-type-mismatch", read Warning, write Error;
    /// Der Name von Ort oder Verein hat kein lateinisches Zeichen; im Dateinamen steht ein Ersatz.
    ReplacedInFileName = "replaced-in-file-name", read Never, write Warning;
    /// Zwei Zeilen zum selben Start widersprechen sich; die erste gilt.
    ConflictingRows = "conflicting-rows", read Warning, write Never;
    /// Der Verein steht nicht in der Liste der Vereine.
    UnknownVerein = "unknown-verein", read Warning, write Warning;
    /// Eine Staffel in einer Ergebnisliste nennt nur einen Teil ihrer Mitglieder. Für die
    /// Meldeliste gilt das nicht.
    IncompleteRelay = "incomplete-relay", read Warning, write Error;
    /// Unter dieser Bedingung ist das Feld anzugeben.
    ConditionalFieldRequired = "conditional-field-required", read Warning, write Warning;
    /// `FORMAT` steht nicht am Anfang oder `DATEIENDE` nicht am Ende.
    ElementOrderViolation = "element-order-violation", read Warning, write Never;
    /// Zeilen verweisen auf ein Element, das erst später kommt. Die Norm empfiehlt die
    /// umgekehrte Reihenfolge; eindeutig ist die Datei trotzdem.
    ReferenceBeforeTarget = "reference-before-target", read Info, write Never;
    /// Eine Zeile endet mit einem einzelnen CR oder mit CR CR LF; zulässig sind CRLF und LF.
    /// Gelesen wird sie trotzdem, und gemeldet nur die erste.
    UnexpectedLineEnding = "unexpected-line-ending", read Warning, write Never;
    /// Die Feldliste endet nicht mit einem Semikolon.
    UnterminatedFieldList = "unterminated-field-list", read Warning, write Never;
    /// Die Zeile hat zu viele oder zu wenige Felder.
    UnexpectedFieldCount = "unexpected-field-count", read Warning, write Never;
    /// Hinter einem Kommentar steht in derselben Zeile ein Element. Es wurde gelesen.
    ElementAfterComment = "element-after-comment", read Info, write Never;
    /// Ein Kommentar ist nicht geschlossen, oder es folgt Text. Die Zeile zählt nicht.
    MalformedComment = "malformed-comment", read Warning, write Never;
    /// Die Datei beginnt mit einer Bytereihenfolge-Marke.
    UnexpectedBom = "unexpected-bom", read Warning, write Never;
    /// Die Datei enthält das Ersatzzeichen U+FFFD; Text ging schon vorher verloren.
    ReplacementCharacter = "replacement-character", read Warning, write Never;
    /// Es gibt mehr Befunde, als aufgeführt sind.
    TooManyDiagnostics = "too-many-diagnostics", read Warning, write Warning;
    /// Der Text enthält ein Zeichen, das Feld oder Zeile beendet. Beim Lesen gibt es das nur in
    /// Kommentaren; dort ist es ersetzt.
    ForbiddenCharacter = "forbidden-character", read Warning, write Error;
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for DiagnosticCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
