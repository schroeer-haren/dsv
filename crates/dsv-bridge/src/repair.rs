//! Findet alle Fehler in der Form einer Eingabe, nicht nur den ersten.
//!
//! `serde` bricht bei der ersten Angabe ab, die nicht passt. Hier bekommt sie dann einen
//! Ersatzwert, und das Lesen beginnt von vorn. Übrig bleibt ein Modell, an dem sich auch die
//! fachlichen Regeln noch prüfen lassen.
//!
//! Der Ersatz ist zuerst `null`: Das genügt jeder freiwilligen Angabe. Verlangt das Modell einen
//! Wert, sagt die nächste Meldung, welcher Art er sein muss.

use dsv::Language;
use serde::de::DeserializeOwned;

use crate::explain::explain;
use crate::json_path::{Path, Step, locate, path_of, scan};

/// So viele Stellen nennt ein Fehler höchstens, wie in `npm/shared/src/stringify.ts`.
pub(crate) const LIMIT: usize = 50;

/// So viele Bytes JSON liest ein Aufruf höchstens noch einmal. Bei gewöhnlichen Meldungen reicht
/// das für jeden Fehler; eine sehr große Eingabe voller Fehler hält so niemanden auf.
const WORK: usize = 64 << 20;

/// Ein Fehler in der Form.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    pub(crate) path: String,
    pub(crate) message: String,
}

/// Was von einer Eingabe übrig bleibt.
pub(crate) struct Repaired<T> {
    /// Das Modell mit Ersatzwerten; `None`, wenn eine Stelle sich nicht ersetzen ließ.
    pub(crate) model: Option<T>,
    pub(crate) problems: Vec<Problem>,
    /// Ob es mehr Fehler geben kann, als in `problems` stehen.
    pub(crate) more: bool,
    places: Vec<Place>,
}

/// Eine Stelle, an der nicht mehr steht, was in der Eingabe stand.
struct Place {
    path: String,
    stage: Stage,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Null,
    Dummy,
}

impl<T> Repaired<T> {
    /// Ob ein Befund zu diesem Pfad von einem Ersatzwert herrühren kann.
    pub(crate) fn touches(&self, path: &str) -> bool {
        self.places.iter().any(|place| {
            is_within(path, &place.path)
                || is_within(&place.path, path)
                || depends(path, &place.path)
        })
    }
}

/// Angaben, deren Prüfung von einer anderen im selben Eintrag abhängt: erst die andere, dann die
/// abhängige. Ein Test der Brücke findet, was hier fehlt.
const DEPENDENT: [(&str, &str); 3] =
    [("technik", "ausuebung"), ("nichtwertung", "endzeit"), ("nichtwertung", "platz")];

/// Ob die Angabe `path` an der kaputten Angabe `broken` hängt.
fn depends(path: &str, broken: &str) -> bool {
    let (entry, broken) = broken.rsplit_once('.').unwrap_or(("", broken));
    let field = path.rsplit('.').next().unwrap_or(path);
    is_within(path, entry) && DEPENDENT.contains(&(broken, field))
}

/// Ob `path` die Stelle `outer` ist oder darin liegt.
fn is_within(path: &str, outer: &str) -> bool {
    path.strip_prefix(outer).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
}

/// Liest ein Modell. An den Stellen `broken` steht schon `null`, und sie sind schon gemeldet.
pub(crate) fn read<T: DeserializeOwned>(
    json: &str,
    broken: Vec<String>,
    language: Language,
) -> Repaired<T> {
    let mut json = json.to_owned();
    let places = broken.into_iter().map(|path| Place { path, stage: Stage::Null }).collect();
    let mut repaired = Repaired { model: None, problems: Vec::new(), more: false, places };
    let mut work = 0;
    loop {
        let (path, message) = match next_error(&json) {
            Ok(model) => {
                repaired.model = Some(model);
                return repaired;
            }
            Err(error) => error,
        };
        let name = path.to_string();
        work += json.len();
        if !repaired.places.iter().any(|place| is_within(&name, &place.path)) {
            if repaired.problems.len() == LIMIT {
                repaired.more = true;
                return repaired;
            }
            let field = name.rsplit('.').next().unwrap_or(&name);
            let message = explain(&message, field, language);
            repaired.problems.push(Problem { path: name, message });
        }
        if work > WORK {
            repaired.more = true;
            return repaired;
        }
        if repair(&mut json, &mut repaired.places, path, &message).is_none() {
            return repaired;
        }
    }
}

/// Liest das Modell oder nennt die erste Stelle, die nicht passt, und die Meldung dazu.
fn next_error<T: DeserializeOwned>(json: &str) -> Result<T, (Path, String)> {
    let result = serde_json::from_str(json).map_err(|error| {
        // Zeile und Spalte des JSON-Texts sagen dem Nutzer nichts.
        let message = error.to_string();
        let message = message.split(" at line ").next().unwrap_or_default().to_owned();
        (path_of(json, &error), message)
    });
    // `serde` nähme eine Liste statt eines Objekts an. Ein vertippter Name geht aber vor: Zu
    // `start: […]` soll nicht dastehen, dass dort keine Liste hingehört.
    match result {
        Err((path, message)) if message.starts_with("unknown field ") => Err((path, message)),
        result => match scan(json).misplaced_list {
            Some(path) => Err((path, "invalid type: sequence, expected struct ".to_owned())),
            None => result,
        },
    }
}

/// Räumt den Fehler an einer Stelle aus; `None`, wenn das nicht gelingt.
fn repair(json: &mut String, places: &mut Vec<Place>, path: Path, message: &str) -> Option<()> {
    let quoted = |prefix: &str| message.strip_prefix(prefix)?.split('`').nth(1);
    // `serde` liest eine Klasse erst ganz ein und deutet sie dann; die Stelle darin nennt es
    // nicht. Ersetzt wird sie deshalb am Stück.
    let Some(klasse) = path.up_to(b"klasse") else {
        if let Some(field) = quoted("missing field ") {
            let end = locate(json, &path)?.value.end.checked_sub(1)?;
            let comma = if json.get(..end)?.ends_with('{') { "" } else { "," };
            json.insert_str(end, &format!("{comma}\"{field}\":null"));
            let path = path.join(field).to_string();
            places.push(Place { path, stage: Stage::Null });
            return Some(());
        }
        if message.starts_with("unknown field ") {
            let spot = locate(json, &path)?;
            let (mut start, mut end) = (spot.start, spot.value.end);
            if json.get(end..)?.starts_with(',') {
                end += 1;
            } else if json.get(..start)?.ends_with(',') {
                start -= 1;
            }
            json.replace_range(start..end, "");
            return Some(());
        }
        let name = path.to_string();
        let known = places.iter_mut().find(|place| place.path == name);
        let value = match known {
            None => {
                places.push(Place { path: name, stage: Stage::Null });
                "null"
            }
            Some(place) if place.stage == Stage::Null => {
                place.stage = Stage::Dummy;
                dummy(message)
            }
            Some(_) => return None,
        };
        let range = locate(json, &path)?.value;
        json.replace_range(range, value);
        return Some(());
    };
    let name = klasse.to_string();
    if places.iter().any(|place| place.path == name && place.stage == Stage::Dummy) {
        return None;
    }
    places.push(Place { path: name, stage: Stage::Dummy });
    let range = locate(json, &klasse)?.value;
    json.replace_range(range, r#"{"typ":"offen"}"#);
    Some(())
}

/// Ein Wert von der Art, die eine Meldung verlangt. Er soll möglichst wenig auslösen: Ein Tag weit
/// in der Zukunft macht keinen Jahrgang unglaubhaft.
fn dummy(message: &str) -> &'static str {
    let expected = message.rsplit_once(", expected ").map_or("", |(_, expected)| expected);
    match expected {
        "u8" | "u16" | "u32" => "1",
        "a boolean" => "false",
        "a string" | "a borrowed string" => r#""""#,
        "a sequence" => "[]",
        _ if expected.starts_with("struct ") => "{}",
        _ if expected.starts_with("Kennzahl") => r#""0""#,
        _ if expected.starts_with("Datum") => r#""9999-12-31""#,
        _ if expected.starts_with("Uhrzeit") => r#""00:00""#,
        // Alles Übrige sind Codes.
        _ => r#""unbekannt:""#,
    }
}

impl Path {
    /// Der Pfad bis zum ersten Schlüssel dieses Namens.
    fn up_to(&self, key: &[u8]) -> Option<Self> {
        let position = self.0.iter().position(|step| matches!(step, Step::Key(k) if k == key))?;
        self.0.get(..=position).map(|steps| Self(steps.to_vec()))
    }

    fn join(mut self, key: &str) -> Self {
        self.0.push(Step::Key(key.as_bytes().to_vec()));
        self
    }
}
