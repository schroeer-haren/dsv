//! Macht aus den Meldungen von `serde_json` Sätze, mit denen jemand seine Eingabe berichtigen
//! kann: in der gewünschten Sprache, ohne Namen aus Rust und mit einem Hinweis, wo ein Irrtum
//! naheliegt.
//!
//! `serde_json` gibt Fehler nur als Text heraus. Was hier niemand kennt, bleibt, wie es ist.

use std::borrow::Cow;

use dsv::Language;

/// So viele Zeichen fremden Textes stehen in einem Satz.
const MAX: usize = 40;

fn short(text: &str) -> Cow<'_, str> {
    match text.char_indices().nth(MAX) {
        None => Cow::Borrowed(text),
        Some(_) => Cow::Owned(text.chars().take(MAX - 1).chain(['…']).collect()),
    }
}

/// Erklärt eine Meldung zu dem Feld `field`, dem letzten Teil des Pfads.
pub(crate) fn explain(message: &str, field: &str, language: Language) -> String {
    let german = matches!(language, Language::De);
    if let Some(name) = message.strip_prefix("missing field ") {
        let name = name.trim_matches('`');
        return if german {
            format!("Die Angabe {name} fehlt")
        } else {
            format!("{name} is missing")
        };
    }
    if let Some(rest) = message.strip_prefix("unknown field ") {
        // Die bekannten Namen enthalten das Trennwort nicht, der unbekannte vielleicht schon.
        let (name, known) = rest.rsplit_once(", expected ").unwrap_or((rest, ""));
        let name = short(name.trim_matches('`'));
        let known = known.trim_start_matches("one of ").replace('`', "").replace(" or ", ", ");
        return match (german, known.is_empty()) {
            (true, true) => format!("Die Angabe {name} gibt es hier nicht"),
            (true, false) => format!("Die Angabe {name} gibt es hier nicht, nur {known}"),
            (false, true) => format!("{name} is not known here"),
            (false, false) => format!("{name} is not known here, only {known}"),
        };
    }
    let mismatch = ["invalid type: ", "invalid value: "]
        .into_iter()
        .find_map(|prefix| message.strip_prefix(prefix)?.rsplit_once(", expected "));
    let Some((found, expected)) = mismatch else {
        return message.to_owned();
    };
    let is_text = found.starts_with("string ");
    let found = describe_found(found, german);
    let hint = hint(field, is_text, german);
    let expected = hint.map_or_else(|| describe_expected(expected, german), str::to_owned);
    if german {
        format!("{found} passt nicht, erwartet: {expected}")
    } else {
        format!("{found} does not fit, expected {expected}")
    }
}

/// `string "N"` wird zu `"N"`, ``integer `5` `` zu `5`.
fn describe_found(found: &str, german: bool) -> String {
    match found {
        "map" => (if german { "Ein Objekt" } else { "an object" }).to_owned(),
        "sequence" => (if german { "Eine Liste" } else { "a list" }).to_owned(),
        _ => match found.split_once(' ') {
            Some(("string", text)) => short(text).into_owned(),
            Some((_, value)) => {
                value.rsplit(' ').next().unwrap_or(value).trim_matches('`').to_owned()
            }
            None => found.to_owned(),
        },
    }
}

fn describe_expected(expected: &str, german: bool) -> String {
    let number = |max: u32| {
        if german {
            format!("eine ganze Zahl von 0 bis {max}")
        } else {
            format!("a whole number from 0 to {max}")
        }
    };
    let (de, en) = match expected {
        "u8" => return number(u8::MAX.into()),
        "u16" => return number(u16::MAX.into()),
        "u32" => return number(u32::MAX),
        "a boolean" => ("true oder false", "true or false"),
        "a string" | "a borrowed string" => ("ein Text", "a text"),
        "a sequence" => ("eine Liste", "a list"),
        _ if expected.starts_with("struct ") || expected.starts_with("internally tagged enum ") => {
            ("ein Objekt", "an object")
        }
        _ => (expected, expected),
    };
    (if german { de } else { en }).to_owned()
}

/// Was an dieser Stelle vermutlich gemeint war.
fn hint(field: &str, is_text: bool, german: bool) -> Option<&'static str> {
    let (de, en) = match (field, is_text) {
        ("meldezeit" | "endzeit" | "zeit", true) => (
            "Hundertstelsekunden, zum Beispiel Zeit.parse('1:02,45')",
            "hundredths of a second, for example Zeit.parse('1:02,45')",
        ),
        ("betrag", true) => {
            ("Cent, zum Beispiel Betrag.parse('7,50')", "cents, for example Betrag.parse('7,50')")
        }
        ("dsvId", true) => {
            ("eine Zahl ohne Anführungszeichen, zum Beispiel 123456", "a number such as 123456")
        }
        // Als Zahl verlöre `0100` ihre führende Null.
        ("kennzahl", _) => {
            ("als Text angeben, zum Beispiel '0100'", "four digits as a string, for example '0100'")
        }
        _ => return None,
    };
    Some(if german { de } else { en })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erklaert_in_beiden_sprachen() {
        let cases = [
            ("missing field `name`", "personen", "Die Angabe name fehlt", "name is missing"),
            (
                "unknown field `meldzeit`, expected `wettkampf` or `meldezeit`",
                "meldzeit",
                "Die Angabe meldzeit gibt es hier nicht, nur wettkampf, meldezeit",
                "meldzeit is not known here, only wettkampf, meldezeit",
            ),
            (
                "invalid type: string \"N\", expected a boolean",
                "lastschrift",
                "\"N\" passt nicht, erwartet: true oder false",
                "\"N\" does not fit, expected true or false",
            ),
            (
                "invalid value: integer `70000`, expected u16",
                "jahrgang",
                "70000 passt nicht, erwartet: eine ganze Zahl von 0 bis 65535",
                "70000 does not fit, expected a whole number from 0 to 65535",
            ),
            (
                "invalid type: integer `100`, expected Kennzahl als Text wie '0100'",
                "kennzahl",
                "100 passt nicht, erwartet: als Text angeben, zum Beispiel '0100'",
                "100 does not fit, expected four digits as a string, for example '0100'",
            ),
            (
                "invalid type: string \"1:02,45\", expected u32",
                "meldezeit",
                "\"1:02,45\" passt nicht, erwartet: Hundertstelsekunden, zum Beispiel Zeit.parse('1:02,45')",
                "\"1:02,45\" does not fit, expected hundredths of a second, for example Zeit.parse('1:02,45')",
            ),
            (
                "invalid type: floating point `1.5`, expected u32",
                "id",
                "1.5 passt nicht, erwartet: eine ganze Zahl von 0 bis 4294967295",
                "1.5 does not fit, expected a whole number from 0 to 4294967295",
            ),
            (
                "invalid type: sequence, expected struct Verein",
                "verein",
                "Eine Liste passt nicht, erwartet: ein Objekt",
                "a list does not fit, expected an object",
            ),
            ("etwas anderes", "id", "etwas anderes", "etwas anderes"),
        ];
        for (message, field, de, en) in cases {
            assert_eq!(explain(message, field, Language::De), de);
            assert_eq!(explain(message, field, Language::En), en);
        }
    }
}
