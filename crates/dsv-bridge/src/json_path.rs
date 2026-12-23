//! Liest JSON-Text so weit mit, dass zu jeder Stelle ihr Pfad im Modell feststeht.
//!
//! `serde_json` nennt zu einem Fehler nur eine Spalte. Wer daraus einen Pfad macht, braucht
//! keinen eigenen Deserialisierer um jeden Typ herum; der machte ein Sechstel des nativen
//! Codes aus.

use std::fmt::Write;

/// Felder des Modells, die Listen sind. Jede andere Liste im JSON ist ein Irrtum: `serde`
/// nähme sie als Struktur an, deren Felder der Reihe nach dastehen.
const LIST_FIELDS: [&[u8]; 19] = [
    b"abloesen",
    b"abschnitte",
    b"besetzung",
    b"einsaetze",
    b"kampfgericht",
    b"kampfrichter",
    b"losses",
    b"meldegelder",
    b"nationen",
    b"personen",
    b"pflichtzeiten",
    b"platzierungen",
    b"staffeln",
    b"starts",
    b"trainer",
    b"vereine",
    b"wertungen",
    b"wettkaempfe",
    b"zwischenzeiten",
];

/// Der Pfad der Stelle, an der das Lesen abbrach, etwa `personen[3].jahrgang`. Leer, wenn
/// das ganze Dokument gemeint ist.
pub(crate) fn path_of(json: &str, error: &serde_json::Error) -> String {
    // Spalten zählen Bytes. Der Text kommt aus `JSON.stringify` und hat keine Zeilenumbrüche;
    // hätte er welche, wäre der Pfad ungenau, der Fehler selbst aber richtig.
    // Eine fehlende Angabe fällt erst auf, wenn ihr Objekt zu Ende ist; der Pfad nennt dann
    // von selbst das Objekt.
    let json = json.as_bytes();
    let mut cursor = Cursor::new(json.get(..error.column()).unwrap_or(json));
    while cursor.advance().is_some() {}
    cursor.path()
}

/// Was sich über ein Modell sagen lässt, bevor feststeht, welches es ist.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Scan<'a> {
    /// Der Pfad der ersten Liste, die dort steht, wo das Modell ein Objekt hat.
    pub(crate) misplaced_list: Option<String>,
    /// Der Text unter `listenart`; mit maskierten Zeichen passt er zu keiner Liste.
    pub(crate) listenart: Option<&'a [u8]>,
}

/// Geht den JSON-Text einmal durch. Beides zusammen, weil große Listen Megabytes haben.
pub(crate) fn scan(json: &str) -> Scan<'_> {
    let mut cursor = Cursor::new(json.as_bytes());
    let mut scan = Scan::default();
    loop {
        // Der Text ist lang und Listen sind selten: Erst bei einer Klammer nachsehen.
        if cursor.rest.first() == Some(&b'[')
            && !matches!(cursor.steps.last(), Some(Step::Key(key)) if LIST_FIELDS.contains(key))
        {
            scan.misplaced_list = Some(cursor.path());
            return scan;
        }
        let at_top = cursor.steps.len() == 1 && !cursor.expects_key;
        let Some(byte) = cursor.advance() else { return scan };
        if at_top && byte == b'"' && matches!(cursor.steps.last(), Some(Step::Key(b"listenart"))) {
            scan.listenart = Some(cursor.text);
        }
    }
}

enum Step<'a> {
    /// In einem Objekt; der Schlüssel, der zuletzt gelesen wurde.
    Key(&'a [u8]),
    /// In einer Liste; der Index des aktuellen Eintrags.
    Index(usize),
}

struct Cursor<'a> {
    rest: &'a [u8],
    steps: Vec<Step<'a>>,
    /// Der zuletzt gelesene Text.
    text: &'a [u8],
    /// Ob als Nächstes ein Schlüssel kommt.
    expects_key: bool,
}

impl<'a> Cursor<'a> {
    const fn new(json: &'a [u8]) -> Self {
        Self { rest: json, steps: Vec::new(), text: b"", expects_key: false }
    }

    /// Liest das nächste Zeichen, bei einem Text gleich den ganzen.
    fn advance(&mut self) -> Option<u8> {
        let (&byte, rest) = self.rest.split_first()?;
        self.rest = rest;
        match byte {
            b'{' => {
                self.steps.push(Step::Key(b""));
                self.expects_key = true;
            }
            b'[' => self.steps.push(Step::Index(0)),
            b'}' | b']' => {
                self.steps.pop();
                self.expects_key = false;
            }
            b',' => match self.steps.last_mut() {
                Some(Step::Index(index)) => *index += 1,
                Some(Step::Key(_)) => self.expects_key = true,
                None => {}
            },
            b'"' => {
                self.text = self.string();
                if self.expects_key {
                    if let Some(Step::Key(key)) = self.steps.last_mut() {
                        *key = self.text;
                    }
                    self.expects_key = false;
                }
            }
            _ => {}
        }
        Some(byte)
    }

    /// Der Rest eines Textes bis zum schließenden Anführungszeichen. Maskierte Zeichen
    /// bleiben, wie sie sind; in Schlüsseln des Modells kommen sie nicht vor.
    fn string(&mut self) -> &'a [u8] {
        let mut escaped = false;
        let end = self.rest.iter().position(|&byte| {
            let ends = byte == b'"' && !escaped;
            escaped = byte == b'\\' && !escaped;
            ends
        });
        // Bricht der Text vorher ab, ist die Fehlerstelle erreicht.
        let (text, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest.get(1..).unwrap_or_default();
        text
    }

    fn path(&self) -> String {
        let mut path = String::new();
        for step in &self.steps {
            match step {
                // Das Objekt ist offen, aber noch kein Schlüssel gelesen.
                Step::Key(b"") => {}
                Step::Key(key) => {
                    if !path.is_empty() {
                        path.push('.');
                    }
                    path.push_str(&String::from_utf8_lossy(key));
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

    #[test]
    fn findet_listen_an_der_falschen_stelle() {
        let good = r#"{"erzeuger":{"software":"["},"personen":[{"starts":[{}]}],"losses":[]}"#;
        assert_eq!(scan(good), Scan::default());
        let find = |json| scan(json).misplaced_list.unwrap();
        assert_eq!(find(r#"{"personen":[],"erzeuger":["a","b","c"]}"#), "erzeuger");
        assert_eq!(find(r#"{"personen":[{"id":1},[2,"b"]]}"#), "personen[1]");
        assert_eq!(find(r#"{"personen":[{"verein":["a"]}]}"#), "personen[0].verein");
        assert_eq!(find("[]"), "");
    }

    #[test]
    fn findet_die_listenart() {
        let find = |json| scan(json).listenart;
        assert_eq!(find(r#"{"losses":[],"listenart": "A","x":"B"}"#), Some(&b"A"[..]));
        // Nur ganz oben, und nur als Text.
        assert_eq!(find(r#"{"verein":{"listenart":"A"},"x":"listenart"}"#), None);
        assert_eq!(find(r#"{"listenart":7,"x":"B"}"#), None);
        assert_eq!(find(r#"{"listenart":{"a":"B"}}"#), None);
    }
}
