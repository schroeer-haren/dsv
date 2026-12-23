//! Meldungstexte. Der Wortlaut ist nicht zugesichert.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::String,
};

use super::short::MAX_IN_MESSAGE;
use super::{Diagnostic, DiagnosticCode, Language, ReadError, Severity, label, shorten};
use crate::document::lexer::is_element_name;

/// Wählt den Text der Sprache; ausgewertet wird nur der gewählte.
macro_rules! text {
    ($language:expr, $de:expr, $en:expr) => {
        match $language {
            Language::De => $de.to_owned(),
            Language::En => $en.to_owned(),
        }
    };
}

pub(super) fn diagnostic(d: &Diagnostic, language: Language) -> String {
    // Beim Lesen steht hier manchmal ein Name aus der Datei.
    let element = shorten(d.element.as_deref().unwrap_or("FORMAT"), MAX_IN_MESSAGE);
    let element = &*element;
    // Auf Deutsch heißt das Feld, wie man es nennt, sonst wie in `field`.
    let (subject, owner) = match (&d.field, language) {
        (Some(field), Language::De) => {
            let label = label::field(field);
            (format!("{element}, {label}"), format!("{element}: {label}"))
        }
        (Some(field), Language::En) => (format!("{element}.{field}"), String::new()),
        (None, _) => (element.to_owned(), element.to_owned()),
    };
    let value = d.value.as_deref().unwrap_or("");
    // Der Satz landet auf dem Bildschirm und oft im Protokoll.
    let short = match d.code {
        // Zählt nur, was fehlt.
        DiagnosticCode::TooManyDiagnostics => Cow::Borrowed(value),
        _ => shorten(value, MAX_IN_MESSAGE),
    };
    let value = &*short;
    let expected = d.expected.as_deref().unwrap_or("");

    let one = value == "1";
    // Eine Klasse ohne Grenzen hat keinen Wert, den man nennen könnte.
    let open_class =
        d.code == DiagnosticCode::InvalidValue && value.is_empty() && expected == "offen";
    let times = if one { "once".to_owned() } else { format!("{value} times") };

    let mut sentence = match d.code {
        DiagnosticCode::MissingRequiredField => {
            text!(language, format!("{owner} fehlt"), format!("{subject} is missing"))
        }
        DiagnosticCode::MissingElement => text!(
            language,
            format!("Das Element {element} fehlt"),
            format!("element {element} is missing")
        ),
        DiagnosticCode::CardinalityViolation => text!(
            language,
            format!("{element} kommt {value}-mal vor"),
            format!("{element} occurs {times}")
        ),
        DiagnosticCode::MutuallyExclusiveElements => text!(
            language,
            format!("Nur eins der Elemente darf vorkommen: {expected}"),
            format!("only one of these elements may be present: {expected}")
        ),
        // Kennzahl oder Landesverband gegen die Nation; welche Angabe falsch ist, bleibt offen.
        DiagnosticCode::ImplausibleValue if element == "VEREIN" && expected.contains(": ") => {
            text!(
                language,
                format!("{subject}: „{value}“ passt nicht zur Nation, oder die Nation ist falsch"),
                format!("{subject}: \"{value}\" does not fit the nation, or the nation is wrong")
            )
        }
        DiagnosticCode::ImplausibleValue => text!(
            language,
            format!("{subject}: „{value}“ hat nicht die übliche Form"),
            format!("{subject}: \"{value}\" does not have the usual form")
        ),
        DiagnosticCode::ContradictoryValue => text!(
            language,
            format!("{subject}: „{value}“ passt nicht zu den übrigen Angaben"),
            format!("{subject}: \"{value}\" does not fit the other values")
        ),
        DiagnosticCode::ReplacedInFileName => text!(
            language,
            format!("Aus „{value}“ lässt sich kein Dateiname bilden; dort steht „{expected}“"),
            format!(
                "\"{value}\" cannot be part of the file name, which has \"{expected}\" instead"
            )
        ),
        DiagnosticCode::StartTypeMismatch => text!(
            language,
            format!("Die Meldung passt nicht zu Wettkampf {value}"),
            format!("the entry does not fit event {value}")
        ),
        DiagnosticCode::SwappedBounds if one => text!(
            language,
            format!(
                "{element} nennt den jüngeren Jahrgang zuerst; die Klasse gilt, beim Schreiben steht der ältere vorn"
            ),
            format!(
                "{element} names the younger year first; the class is accepted and written with the older one first"
            )
        ),
        DiagnosticCode::SwappedBounds => text!(
            language,
            format!(
                "{element}: {value} Klassen nennen den jüngeren Jahrgang zuerst; sie gelten, beim Schreiben steht der ältere vorn"
            ),
            format!(
                "{element}: {value} classes name the younger year first; they are accepted and written with the older one first"
            )
        ),
        DiagnosticCode::OpenAgeClass if one => text!(
            language,
            format!("{element}: Eine offene Klasse steht als AK; geschrieben wird sie als JG"),
            format!("{element}: an open class is given as AK; it is written as JG")
        ),
        DiagnosticCode::OpenAgeClass => text!(
            language,
            format!(
                "{element}: {value} offene Klassen stehen als AK; geschrieben werden sie als JG"
            ),
            format!("{element}: {value} open classes are given as AK; they are written as JG")
        ),
        DiagnosticCode::RepeatedRow if one => text!(
            language,
            format!("{element} wiederholt eine frühere Zeile"),
            format!("{element} repeats an earlier row")
        ),
        DiagnosticCode::RepeatedRow => text!(
            language,
            format!("{element} wiederholt frühere Zeilen, insgesamt {value}-mal"),
            format!("{element} repeats earlier rows, {value} times in total")
        ),
        DiagnosticCode::InvalidValue if open_class => text!(
            language,
            format!("{element}: Die Wertungsklasse hat keine Grenzen; gemeint ist wohl die offene"),
            format!("{element}: the class has no bounds; use the open class instead")
        ),
        DiagnosticCode::InvalidValue => text!(
            language,
            format!("{subject}: „{value}“ ist nicht zulässig"),
            format!("{subject}: \"{value}\" is not valid")
        ),
        DiagnosticCode::UnknownCode => text!(
            language,
            format!("{subject}: Der Code „{value}“ ist unbekannt"),
            format!("{subject}: unknown code \"{value}\"")
        ),
        DiagnosticCode::UnlistedCode => text!(
            language,
            format!("{subject}: „{value}“ nennt die Norm an dieser Stelle nicht, es gilt aber"),
            format!("{subject}: the standard does not list \"{value}\" here, but it is accepted")
        ),
        DiagnosticCode::NotInVersion if d.field.is_none() => text!(
            language,
            format!("Das Element {element} gibt es in dieser Version nicht"),
            format!("element {element} does not exist in this version")
        ),
        DiagnosticCode::NotInVersion => text!(
            language,
            format!("{subject}: „{value}“ gibt es in dieser Version nicht"),
            format!("{subject}: \"{value}\" does not exist in this version")
        ),
        DiagnosticCode::UnknownElement if !is_element_name(value) => text!(
            language,
            format!("„{value}“ ist kein bekanntes Element"),
            format!("\"{value}\" is not a known element")
        ),
        DiagnosticCode::UnknownElement => text!(
            language,
            format!("„{value}“ gehört nicht zu dieser Listenart"),
            format!("\"{value}\" does not belong to this kind of list")
        ),
        DiagnosticCode::RowSkipped => text!(
            language,
            format!("{element} ließ sich nicht zuordnen: „{value}“"),
            format!("{element} could not be assigned: \"{value}\"")
        ),
        // Der Sammeleintrag nennt kein Element, nur eine Zahl.
        DiagnosticCode::DataLost if d.element.is_none() && one => text!(
            language,
            "Eine weitere Angabe war nicht lesbar und fehlt im Modell",
            "one more item could not be read and is missing from the model"
        ),
        DiagnosticCode::DataLost if d.element.is_none() => text!(
            language,
            format!("{value} weitere Angaben waren nicht lesbar und fehlen im Modell"),
            format!("{value} more items could not be read and are missing from the model")
        ),
        DiagnosticCode::DataLost => text!(
            language,
            format!("{subject}: „{value}“ war nicht lesbar und fehlt im Modell"),
            format!("{subject}: \"{value}\" could not be read and is missing from the model")
        ),
        DiagnosticCode::NotInListenart => text!(
            language,
            format!("{subject}: Dafür ist in dieser Listenart kein Platz"),
            format!("{subject}: this kind of list has no room for it")
        ),
        DiagnosticCode::StartWithoutWertung => {
            text!(language, "Der Start hat keine Platzierung", "the start has no placement")
        }
        DiagnosticCode::DanglingReference => text!(
            language,
            format!("{subject}: „{value}“ gibt es nicht"),
            format!("{subject}: \"{value}\" does not exist")
        ),
        DiagnosticCode::AmbiguousReference => text!(
            language,
            format!("{subject}: „{value}“ ist mehrfach vergeben"),
            format!("{subject}: \"{value}\" is used more than once")
        ),
        DiagnosticCode::DuplicateEntry => text!(
            language,
            format!("{subject}: „{value}“ steht doppelt da"),
            format!("{subject}: \"{value}\" appears twice")
        ),
        DiagnosticCode::ConflictingRows => text!(
            language,
            format!("{element} widerspricht einer früheren Zeile, die gilt"),
            format!("{element} contradicts an earlier row, which wins")
        ),
        DiagnosticCode::UnknownVerein => text!(
            language,
            format!("{subject}: Der Verein „{value}“ steht nicht in der Liste der Vereine"),
            format!("{subject}: club \"{value}\" is not in the list of clubs")
        ),
        DiagnosticCode::IncompleteRelay if one => {
            text!(language, "Die Staffel nennt nur ein Mitglied", "the relay names only one member")
        }
        DiagnosticCode::IncompleteRelay => text!(
            language,
            format!("Die Staffel nennt nur {value} Mitglieder"),
            format!("the relay names only {value} members")
        ),
        DiagnosticCode::ConditionalFieldRequired => text!(
            language,
            format!("{owner} sollte hier angegeben sein"),
            format!("{subject} should be given here")
        ),
        DiagnosticCode::ReferenceBeforeTarget => text!(
            language,
            format!("{element} verweist auf {expected}, das erst später kommt ({value}-mal)"),
            format!("{element} refers to {expected}, which only follows later ({times})")
        ),
        DiagnosticCode::ElementOrderViolation => text!(
            language,
            format!("{element} steht an der falschen Stelle"),
            format!("{element} is in the wrong position")
        ),
        DiagnosticCode::UnexpectedLineEnding => text!(
            language,
            "Die Zeile endet mit einem überzähligen oder einzelnen CR; zulässig ist CRLF oder LF",
            "the line ends with a single or an extra CR; lines must end with CRLF or LF"
        ),
        DiagnosticCode::UnterminatedFieldList => text!(
            language,
            format!("{element}: Am Zeilenende fehlt das Semikolon"),
            format!("{element}: the final semicolon is missing")
        ),
        DiagnosticCode::UnexpectedFieldCount if one => {
            text!(language, format!("{element} hat ein Feld"), format!("{element} has one field"))
        }
        DiagnosticCode::UnexpectedFieldCount => text!(
            language,
            format!("{element} hat {value} Felder"),
            format!("{element} has {value} fields")
        ),
        DiagnosticCode::ElementAfterComment => text!(
            language,
            format!("{value} steht hinter einem Kommentar und wurde gelesen"),
            format!("{value} follows a comment and was read")
        ),
        DiagnosticCode::MalformedComment => text!(
            language,
            "Der Kommentar ist nicht geschlossen, oder es folgt Text; die Zeile zählt nicht",
            "the comment is not closed or is followed by text; the line was ignored"
        ),
        DiagnosticCode::UnexpectedBom => text!(
            language,
            "Die Datei beginnt mit einer Bytereihenfolge-Marke",
            "the file starts with a byte order mark"
        ),
        DiagnosticCode::ReplacementCharacter => text!(
            language,
            "Die Datei enthält Ersatzzeichen; vermutlich wurde sie falsch umgewandelt",
            "the file contains replacement characters and was probably converted wrongly"
        ),
        DiagnosticCode::TooManyDiagnostics => text!(
            language,
            format!("Nicht alle Befunde sind aufgeführt ({value})"),
            format!("not all diagnostics are listed ({value})")
        ),
        DiagnosticCode::ForbiddenCharacter if d.line.is_some() => text!(
            language,
            format!("{element}: Im Kommentar steht {value}; das ist ersetzt"),
            format!("{element}: {value} in the comment has been replaced")
        ),
        DiagnosticCode::ForbiddenCharacter => text!(
            language,
            format!("{subject}: Der Text enthält das unzulässige Zeichen {value}"),
            format!("{subject}: the text contains the forbidden character {value}")
        ),
    };

    // Diese nennen `expected` schon im Satz.
    let mentioned = matches!(
        d.code,
        DiagnosticCode::MutuallyExclusiveElements
            | DiagnosticCode::ReferenceBeforeTarget
            | DiagnosticCode::ReplacedInFileName
    );
    if !expected.is_empty() && !mentioned && !open_class {
        sentence.push_str(&text!(
            language,
            format!(", erwartet: {expected}"),
            format!(", expected {expected}")
        ));
    }
    sentence.push('.');

    match (d.line, d.path.as_deref()) {
        (Some(line), _) => {
            text!(language, format!("Zeile {line}: {sentence}"), format!("line {line}: {sentence}"))
        }
        (None, Some(path)) => format!("{path}: {sentence}"),
        (None, None) => sentence,
    }
}

pub(super) fn read_error(error: &ReadError, language: Language) -> String {
    match error {
        ReadError::Empty => text!(language, "Die Datei ist leer.", "The input is empty."),
        ReadError::NotDsv => text!(
            language,
            "Das ist keine DSV-Datei: Das Element FORMAT fehlt.",
            "This is not a DSV file: the FORMAT element is missing."
        ),
        ReadError::InvalidEncoding { line } => text!(
            language,
            format!("Zeile {line}: Die Datei ist nicht in UTF-8 geschrieben."),
            format!("Line {line}: the file is not encoded in UTF-8.")
        ),
        ReadError::UnsupportedVersion { found } => text!(
            language,
            format!(
                "Die Version „{}“ wird nicht unterstützt, nur DSV7 und DSV8.",
                shorten(found, MAX_IN_MESSAGE)
            ),
            format!(
                "Version \"{}\" is not supported, only DSV7 and DSV8 are.",
                shorten(found, MAX_IN_MESSAGE)
            )
        ),
        ReadError::UnknownListenart { found } => text!(
            language,
            format!("„{}“ ist keine Listenart der Norm.", shorten(found, MAX_IN_MESSAGE)),
            format!("\"{}\" is not a list type of the standard.", shorten(found, MAX_IN_MESSAGE))
        ),
        ReadError::TooLarge { limit } => text!(
            language,
            format!("Die Datei ist größer als {limit} Bytes."),
            format!("The file is larger than {limit} bytes.")
        ),
        ReadError::InvalidArchive { reason } => text!(
            language,
            format!("Die gepackte Datei ist nicht lesbar: {}.", reason.describe(Language::De)),
            format!("The packed file cannot be read: {}.", reason.describe(Language::En))
        ),
        ReadError::WrongListenart { expected, found } => text!(
            language,
            format!("Erwartet war eine {expected}, die Datei ist eine {found}."),
            format!("Expected a {expected}, but the file is a {found}.")
        ),
    }
}

pub(super) fn write_error(diagnostics: &[Diagnostic], language: Language) -> String {
    let mut errors = diagnostics.iter().filter(|d| d.severity == Severity::Error);
    let first = errors.next().map(|d| diagnostic(d, language)).unwrap_or_default();
    let more = errors.count();
    if more == 0 {
        return first;
    }
    if more == 1 {
        return text!(
            language,
            format!("{first} Dazu ein weiterer Fehler."),
            format!("{first} And one more error.")
        );
    }
    text!(
        language,
        format!("{first} Dazu {more} weitere Fehler."),
        format!("{first} And {more} more errors.")
    )
}
