//! Findet zu einem Fehler in einem JSON-Text die Stelle im Modell.
//!
//! `serde_json` nennt nur eine Spalte. Wer daraus einen Pfad macht, braucht keinen eigenen
//! Deserialisierer um jeden Typ herum; der machte ein Fünftel der nativen Datei aus.

use std::fmt::Write;

/// Der Pfad der Stelle, an der das Lesen abbrach, etwa `personen[3].jahrgang`. Leer, wenn
/// das ganze Dokument gemeint ist.
pub(crate) fn path_of(json: &str, error: &serde_json::Error) -> String {
    // Spalten zählen Bytes. Der Text kommt aus `JSON.stringify` und hat keine Zeilenumbrüche;
    // hätte er welche, wäre der Pfad ungenau, der Fehler selbst aber richtig.
    // Eine fehlende Angabe fällt erst auf, wenn ihr Objekt zu Ende ist; der Pfad nennt dann
    // von selbst das Objekt.
    let mut cursor = Cursor::default();
    cursor.read(json.as_bytes().get(..error.column()).unwrap_or(json.as_bytes()));
    cursor.path()
}

enum Step {
    /// In einem Objekt; der Schlüssel, der zuletzt gelesen wurde.
    Key(String),
    /// In einer Liste; der Index des aktuellen Eintrags.
    Index(usize),
}

/// Liest JSON so weit mit, dass jederzeit feststeht, wo es gerade ist.
#[derive(Default)]
struct Cursor {
    steps: Vec<Step>,
    /// Ob als Nächstes ein Schlüssel kommt.
    expects_key: bool,
}

impl Cursor {
    fn read(&mut self, json: &[u8]) {
        let mut bytes = json.iter().copied();
        while let Some(byte) = bytes.next() {
            match byte {
                b'{' => {
                    self.steps.push(Step::Key(String::new()));
                    self.expects_key = true;
                }
                b'[' => self.steps.push(Step::Index(0)),
                b'}' | b']' => {
                    self.steps.pop();
                }
                b',' => match self.steps.last_mut() {
                    Some(Step::Index(index)) => *index += 1,
                    Some(Step::Key(_)) => self.expects_key = true,
                    None => {}
                },
                b'"' => {
                    let text = string(&mut bytes);
                    if self.expects_key {
                        if let Some(Step::Key(key)) = self.steps.last_mut() {
                            *key = String::from_utf8_lossy(&text).into_owned();
                        }
                        self.expects_key = false;
                    }
                }
                _ => {}
            }
        }
    }

    fn path(&self) -> String {
        let mut path = String::new();
        for step in &self.steps {
            match step {
                // Das Objekt ist offen, aber noch kein Schlüssel gelesen.
                Step::Key(key) if key.is_empty() => {}
                Step::Key(key) => {
                    if !path.is_empty() {
                        path.push('.');
                    }
                    path.push_str(key);
                }
                Step::Index(index) => {
                    // Schreiben in einen String schlägt nicht fehl.
                    let _ = write!(path, "[{index}]");
                }
            }
        }
        path
    }
}

/// Der Rest einer Zeichenkette bis zum schließenden Anführungszeichen. Maskierte Zeichen
/// bleiben, wie sie sind; in Schlüsseln des Modells kommen sie nicht vor.
fn string(bytes: &mut impl Iterator<Item = u8>) -> Vec<u8> {
    let mut text = Vec::new();
    while let Some(byte) = bytes.next() {
        match byte {
            b'"' => break,
            b'\\' => text.extend(bytes.next()),
            _ => text.push(byte),
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code, reason = "nur das Scheitern zählt")]
    struct Outer {
        liste: Vec<Inner>,
    }

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code, reason = "nur das Scheitern zählt")]
    struct Inner {
        name: String,
        zahl: Option<u16>,
    }

    fn path(json: &str) -> String {
        path_of(json, &serde_json::from_str::<Outer>(json).unwrap_err())
    }

    #[test]
    fn nennt_die_stelle() {
        assert_eq!(path(r#"{"liste":[{"name":"a,]"},{"name":"b","zahl":"1"}]}"#), "liste[1].zahl");
        assert_eq!(path(r#"{"liste":[{"name":"ä\"{","zahl":70000}]}"#), "liste[0].zahl");
        assert_eq!(path(r#"{"liste":[{"name":7,"zahl":1}]}"#), "liste[0].name");
        assert_eq!(path(r#"{"liste":[{"name":"a","zahll":1}]}"#), "liste[0].zahll");
        assert_eq!(path(r#"{"liste":[{"name":"a"},{"zahl":1}]}"#), "liste[1]");
        assert_eq!(path(r#"{"liste":{}}"#), "liste");
        assert_eq!(path("{}"), "");
    }
}
