//! Liest JSON-Text so weit mit, dass zu jeder Stelle ihr Pfad im Modell feststeht.
//!
//! `serde_json` nennt zu einem Fehler nur eine Spalte. Wer daraus einen Pfad macht, braucht
//! keinen eigenen Deserialisierer um jeden Typ herum; der machte ein Sechstel des nativen
//! Codes aus.

use std::fmt;
use std::ops::Range;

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

/// Der Weg zu einer Stelle, geschrieben etwa `personen[3].jahrgang`.
#[derive(Debug, Clone)]
pub(crate) struct Path(pub(crate) Vec<Step>);

#[derive(Debug, Clone)]
pub(crate) enum Step {
    /// In einem Objekt; der Schlüssel, der zuletzt gelesen wurde, so wie er im JSON steht.
    Key(Vec<u8>),
    /// In einer Liste; der Index des aktuellen Eintrags.
    Index(usize),
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, step) in self.0.iter().enumerate() {
            match step {
                Step::Key(key) => {
                    let dot = if position == 0 { "" } else { "." };
                    write!(f, "{dot}{}", String::from_utf8_lossy(key))?;
                }
                Step::Index(index) => write!(f, "[{index}]")?,
            }
        }
        Ok(())
    }
}

/// Der Pfad der Stelle, an der das Lesen abbrach. Leer, wenn das ganze Dokument gemeint ist.
pub(crate) fn path_of(json: &str, error: &serde_json::Error) -> Path {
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
#[derive(Debug, Default)]
pub(crate) struct Scan<'a> {
    /// Der Pfad der ersten Liste, die dort steht, wo das Modell ein Objekt hat.
    pub(crate) misplaced_list: Option<Path>,
    /// Der Text unter `listenart`; mit maskierten Zeichen passt er zu keiner Liste.
    pub(crate) listenart: Option<&'a [u8]>,
}

/// Geht den JSON-Text einmal durch. Beides zusammen, weil große Listen Megabytes haben.
pub(crate) fn scan(json: &str) -> Scan<'_> {
    let mut cursor = Cursor::new(json.as_bytes());
    let mut scan = Scan::default();
    loop {
        // Der Text ist lang und Listen sind selten: Erst bei einer Klammer nachsehen.
        if scan.misplaced_list.is_none()
            && cursor.rest.first() == Some(&b'[')
            && !matches!(cursor.steps.last(), Some(Open::Key(key)) if LIST_FIELDS.contains(key))
        {
            scan.misplaced_list = Some(cursor.path());
        }
        let at_top = cursor.steps.len() == 1 && !cursor.expects_key;
        let Some(byte) = cursor.advance() else { return scan };
        if at_top && byte == b'"' && matches!(cursor.steps.last(), Some(Open::Key(b"listenart"))) {
            scan.listenart = Some(cursor.text);
        }
    }
}

/// Wo ein Wert im JSON-Text steht.
pub(crate) struct Spot {
    /// Beginn des Eintrags, bei einem Objekt also des Schlüssels.
    pub(crate) start: usize,
    pub(crate) value: Range<usize>,
}

/// Sucht den Wert zu einem Pfad. Der Text hat wie bei `JSON.stringify` keine Leerzeichen.
pub(crate) fn locate(json: &str, path: &Path) -> Option<Spot> {
    let json = json.as_bytes();
    let mut spot = Spot { start: 0, value: 0..json.len() };
    for step in &path.0 {
        let mut at = spot.value.start + 1;
        let mut index = 0;
        spot = loop {
            let start = at;
            let is_wanted = match step {
                Step::Key(wanted) => {
                    let colon = value_end(json, at);
                    let key = json.get(at + 1..colon.checked_sub(1)?)?;
                    at = colon + 1;
                    key == wanted
                }
                Step::Index(wanted) => index == *wanted,
            };
            let end = value_end(json, at);
            if is_wanted && at < end {
                break Spot { start, value: at..end };
            }
            if json.get(end) != Some(&b',') {
                return None;
            }
            index += 1;
            at = end + 1;
        };
    }
    Some(spot)
}

/// Das Ende des Werts, der bei `start` beginnt.
fn value_end(json: &[u8], start: usize) -> usize {
    let mut cursor = Cursor::new(json.get(start..).unwrap_or_default());
    let end = |cursor: &Cursor<'_>| json.len() - cursor.rest.len();
    loop {
        if cursor.steps.is_empty() && matches!(cursor.rest.first(), None | Some(b',' | b'}' | b']'))
        {
            return end(&cursor);
        }
        let byte = cursor.advance();
        if cursor.steps.is_empty() && matches!(byte, Some(b'"' | b'}' | b']')) {
            return end(&cursor);
        }
    }
}

enum Open<'a> {
    /// In einem Objekt; der Schlüssel, der zuletzt gelesen wurde.
    Key(&'a [u8]),
    /// In einer Liste; der Index des aktuellen Eintrags.
    Index(usize),
}

struct Cursor<'a> {
    rest: &'a [u8],
    steps: Vec<Open<'a>>,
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
                self.steps.push(Open::Key(b""));
                self.expects_key = true;
            }
            b'[' => self.steps.push(Open::Index(0)),
            b'}' | b']' => {
                self.steps.pop();
                self.expects_key = false;
            }
            b',' => match self.steps.last_mut() {
                Some(Open::Index(index)) => *index += 1,
                Some(Open::Key(_)) => self.expects_key = true,
                None => {}
            },
            b'"' => {
                self.text = self.string();
                if self.expects_key {
                    if let Some(Open::Key(key)) = self.steps.last_mut() {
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

    fn path(&self) -> Path {
        let steps = self.steps.iter().filter_map(|step| match step {
            // Das Objekt ist offen, aber noch kein Schlüssel gelesen.
            Open::Key(b"") => None,
            Open::Key(key) => Some(Step::Key(key.to_vec())),
            Open::Index(index) => Some(Step::Index(*index)),
        });
        Path(steps.collect())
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
        path_of(json, &serde_json::from_str::<Outer>(json).unwrap_err()).to_string()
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
        assert!(scan(good).misplaced_list.is_none());
        let find = |json| scan(json).misplaced_list.unwrap().to_string();
        assert_eq!(find(r#"{"personen":[],"erzeuger":["a","b","c"]}"#), "erzeuger");
        assert_eq!(find(r#"{"personen":[{"id":1},[2,"b"]]}"#), "personen[1]");
        assert_eq!(find(r#"{"personen":[{"verein":["a"]}]}"#), "personen[0].verein");
        assert_eq!(find("[]"), "");
    }

    #[test]
    fn findet_den_wert_zu_einem_pfad() {
        let json = r#"{"a":"x\",}","b":[1,{"c":{"d":[]}},[2,"]"]],"e.f":null}"#;
        let find = |steps: &[Step]| {
            let spot = locate(json, &Path(steps.to_vec()))?;
            Some((json.get(spot.start..spot.value.start)?, json.get(spot.value)?))
        };
        let key = |name: &str| Step::Key(name.as_bytes().to_vec());
        assert_eq!(find(&[]), Some(("", json)));
        assert_eq!(find(&[key("a")]), Some((r#""a":"#, r#""x\",}""#)));
        assert_eq!(find(&[key("b"), Step::Index(0)]), Some(("", "1")));
        assert_eq!(find(&[key("b"), Step::Index(1), key("c")]), Some((r#""c":"#, r#"{"d":[]}"#)));
        assert_eq!(find(&[key("b"), Step::Index(2), Step::Index(1)]), Some(("", r#""]""#)));
        assert_eq!(find(&[key("e.f")]), Some((r#""e.f":"#, "null")));
        assert_eq!(find(&[key("b"), Step::Index(3)]), None);
        assert_eq!(find(&[key("b"), Step::Index(1), key("c"), key("d"), Step::Index(0)]), None);
        assert_eq!(find(&[key("z")]), None);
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
