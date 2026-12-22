//! Prüft das Schema als Ganzes: gegen 1.2.0 und auf Felder, deren Null nicht entschieden ist.

// Clippy erkennt nur Funktionen mit `#[test]` als Test, nicht ihre Helfer. Der Index in ein
// JSON-Objekt liefert bei einem fehlenden Schlüssel `null`.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};

use dsv::tooling::{ElementInfo, FieldInfo, LISTENARTEN, Note, elements};
use dsv::{Listenart, Version};
use serde_json::Value;

/// Aus `scripts/schema-snapshot.ts`.
const SNAPSHOT: &str = include_str!("schema-1.2.0.json");

/// Gewollte Unterschiede zu 1.2.0: Stelle, 1.2.0, jetzt. Jeder andere ist ein Fehler.
const DEVIATIONS: &[(&str, &str, &str)] = &[
    // Die Tabelle der Norm nennt für die Meldeliste nur V und E, ihr Beispiel benutzt F. Das ist
    // dieselbe Lücke wie bei A und N und wird genauso behandelt: lesen, schreiben, Hinweis.
    (
        "Vereinsmeldeliste WETTKAMPF.wettkampfart werte",
        "A=Gap E=Regular F=Regular N=Gap V=Regular Z=Regular",
        "A=Gap E=Regular F=Gap N=Gap V=Regular Z=Gap",
    ),
    // Die Norm verlangt vierstellige Kennzahlen und Jahrgänge und kennt Landesverbände von 1 bis
    // 18 sowie 0 und 99. 1.2.0 nahm jede Zahl an.
    ("Vereinsmeldeliste VEREIN.vereinskennzahl bereich", "-", "0..9999"),
    ("Vereinsergebnisliste VEREIN.vereinskennzahl bereich", "-", "0..9999"),
    ("Wettkampfergebnisliste VEREIN.vereinskennzahl bereich", "-", "0..9999"),
    ("Wettkampfergebnisliste PNERGEBNIS.vereinskennzahl bereich", "-", "0..9999"),
    ("Wettkampfergebnisliste STERGEBNIS.vereinskennzahl bereich", "-", "0..9999"),
    ("Vereinsmeldeliste VEREIN.landesschwimmverband bereich", "-", "0..99"),
    ("Vereinsergebnisliste VEREIN.landesschwimmverband bereich", "-", "0..99"),
    ("Wettkampfergebnisliste VEREIN.landesschwimmverband bereich", "-", "0..99"),
    ("Vereinsmeldeliste PNMELDUNG.jahrgang bereich", "-", "1000..9999"),
    ("Vereinsergebnisliste PERSON.jahrgang bereich", "-", "1000..9999"),
    ("Vereinsergebnisliste STAFFELPERSON.jahrgang bereich", "-", "1000..9999"),
    ("Wettkampfergebnisliste PNERGEBNIS.jahrgang bereich", "-", "1000..9999"),
    ("Wettkampfergebnisliste STAFFELPERSON.jahrgang bereich", "-", "1000..9999"),
];

/// Was das Schema sagt, je Stelle ein Text.
type Facts = BTreeMap<String, String>;

/// Ob es etwas in dieser Version schon gibt.
fn old_exists(value: &Value, version: Version) -> bool {
    value["since"].as_u64().is_none_or(|since| since <= version.number().into())
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or("-")
}

fn times(min: u64, max: Option<u64>) -> String {
    format!("{min}..{}", max.map_or("N".into(), |max| max.to_string()))
}

fn join(codes: &BTreeSet<String>) -> String {
    codes.iter().map(String::as_str).collect::<Vec<_>>().join(" ")
}

fn old_facts(listenart: Listenart, version: Version) -> Facts {
    let snapshot: Value = serde_json::from_str(SNAPSHOT).unwrap();
    let mut facts = Facts::new();
    let mut names = Vec::new();
    for element in snapshot[listenart.name()].as_array().unwrap() {
        let name = text(&element["name"]);
        // Den Rahmen beschreibt das neue Schema nicht; der Leser prüft ihn selbst.
        if !old_exists(element, version) || matches!(name, "FORMAT" | "DATEIENDE") {
            continue;
        }
        names.push(name);
        let place = format!("{listenart} {name}");
        let count = times(element["min"].as_u64().unwrap(), element["max"].as_u64());
        facts.insert(format!("{place} vorkommen"), count);
        let fields = element["fields"].as_array().unwrap();
        let fields: Vec<_> = fields.iter().filter(|f| old_exists(f, version)).collect();
        let order: Vec<_> = fields.iter().map(|f| text(&f["name"])).collect();
        facts.insert(format!("{place} felder"), order.join(" "));
        for field in fields {
            let place = format!("{place}.{}", text(&field["name"]));
            let values = field["values"].as_array();
            let kind = match text(&field["type"]) {
                _ if values.is_some() => "Code",
                "ZK" => "Text",
                "JGAK" => "Jahrgang",
                other => other,
            };
            let values = values.into_iter().flatten().filter(|v| old_exists(v, version));
            let codes = values
                .map(|v| {
                    let note = match (v["tolerated"].is_boolean(), v["specGap"].is_boolean()) {
                        (true, _) => Note::Tolerated,
                        (_, true) => Note::Gap,
                        _ => Note::Regular,
                    };
                    format!("{}={note:?}", text(&v["value"]))
                })
                .collect();
            let range = &field["range"];
            let range = range["min"].as_u64().zip(range["max"].as_u64());
            let range = range.map_or("-".into(), |(min, max)| format!("{min}..{max}"));
            facts.insert(format!("{place} typ"), kind.into());
            facts.insert(format!("{place} pflicht"), field["required"].to_string());
            facts.insert(format!("{place} werte"), join(&codes));
            facts.insert(format!("{place} bereich"), range);
            facts.insert(format!("{place} leer"), text(&field["default"]).into());
            facts.insert(format!("{place} schreibung"), field["caseInsensitive"].to_string());
        }
    }
    facts.insert(format!("{listenart} elemente"), names.join(" "));
    facts
}

fn new_facts(listenart: Listenart, version: Version) -> Facts {
    let exists = |since: Option<Version>| since.is_none_or(|since| since <= version);
    let mut facts = Facts::new();
    let mut names = Vec::new();
    for element in elements(listenart).iter().filter(|e| exists(e.since)) {
        let &ElementInfo { name, min, max, .. } = element;
        names.push(name);
        let place = format!("{listenart} {name}");
        facts.insert(format!("{place} vorkommen"), times(min.into(), max.map(u64::from)));
        let fields: Vec<_> = element.fields.iter().filter(|f| exists(f.since)).collect();
        let order: Vec<_> = fields.iter().map(|f| f.name).collect();
        facts.insert(format!("{place} felder"), order.join(" "));
        for field in fields {
            let place = format!("{place}.{}", field.name);
            let codes = field.codes.iter().filter_map(|c| {
                let note = if version == Version::Dsv7 { c.dsv7 } else { c.dsv8 };
                note.map(|note| format!("{}={note:?}", c.code))
            });
            // Bei einem freiwilligen Feld heißt „leer“ dasselbe wie die Schreibweise für
            // „keine Angabe“; 1.2.0 führt sie als Unterlassungswert.
            let none = field.none.filter(|_| !field.required);
            let kind = field.kind.split(' ').next().unwrap();
            let range = field.range.map_or("-".into(), |(min, max)| format!("{min}..{max}"));
            facts.insert(format!("{place} typ"), kind.into());
            facts.insert(format!("{place} pflicht"), field.required.to_string());
            facts.insert(format!("{place} werte"), join(&codes.collect()));
            facts.insert(format!("{place} bereich"), range);
            facts.insert(format!("{place} leer"), field.default.or(none).unwrap_or("-").into());
            facts.insert(format!("{place} schreibung"), field.any_case.to_string());
        }
    }
    facts.insert(format!("{listenart} elemente"), names.join(" "));
    facts
}

/// Reihenfolge, Vorkommen, Typ, Pflicht, Werte, Bereich und Vorgabe je Version.
#[test]
fn gleicht_1_2_0_bis_auf_die_gewollten_abweichungen() {
    let mut found = BTreeSet::new();
    let mut compared = 0;
    for listenart in LISTENARTEN {
        for version in [Version::Dsv7, Version::Dsv8] {
            let old = old_facts(listenart, version);
            let new = new_facts(listenart, version);
            compared += old.len();
            for place in old.keys().chain(new.keys()) {
                let fact = |facts: &Facts| facts.get(place).map_or("fehlt", |f| f).to_owned();
                let (old, new) = (fact(&old), fact(&new));
                if old != new {
                    found.insert((place.clone(), old, new));
                }
            }
        }
    }
    let expected: BTreeSet<_> = DEVIATIONS
        .iter()
        .map(|&(place, old, new)| (place.to_owned(), old.to_owned(), new.to_owned()))
        .collect();
    println!("{compared} Angaben verglichen, {} gewollte Abweichungen", expected.len());
    let unexpected: Vec<_> = found.difference(&expected).collect();
    let gone: Vec<_> = expected.difference(&found).collect();
    assert!(unexpected.is_empty() && gone.is_empty(), "neu: {unexpected:#?}\nweg: {gone:#?}");
}

/// Felder, deren Null nie „nicht bekannt“ heißt.
const ZERO_IS_NO_GAP: &[&str] = &[
    // Eine eigene Aussage der Norm: sonstige Strecke, ausländischer Verein, allgemeiner Grund,
    // offene Klasse.
    "einzelstrecke",
    "landesschwimmverband",
    "startnummerDisqualifiziert",
    "mindestJgAk",
    "maximalJgAk",
    // Kostenlos.
    "betrag",
    // Nummern und Kennungen, die die Datei selbst vergibt; fehlen sie, fehlt der Bezug.
    "abschnittsnr",
    "abschnittsnummer",
    "wettkampfnr",
    "wettkampfnummer",
    "wertungsId",
    "veranstaltungsId",
    "veranstaltungsIdStaffel",
    "nummerDerMannschaft",
    "nummerKampfrichter",
    "nummerTrainer",
    "startnummer",
    // Freiwillig: Was nicht bekannt ist, bleibt leer.
    "qualifikationswettkampfnr",
    "anzahlStarter",
    "altersklasse",
    // Gemessen oder festgelegt; ohne Wert gäbe es die Zeile nicht.
    "distanz",
    "zwischenzeit",
    "reaktionszeit",
    "pflichtzeit",
];

/// Wie eine Null im Feld aussähe; `None`, wenn es keine annimmt.
fn zero(field: &FieldInfo) -> Option<&'static str> {
    match field.kind.split(' ').next()? {
        "Zahl" => field.range.is_none_or(|(min, _)| min == 0).then_some("0"),
        "Jahrgang" => Some("0"),
        "Zeit" => Some("00:00:00,00"),
        "Betrag" => Some("0,00"),
        _ => None,
    }
}

/// Fehlt `none(…)`, wird aus „nicht bekannt“ still die Zahl 0 und umgekehrt. Deshalb ist jedes
/// Feld, das eine Null annimmt, hier oder in der Tabelle entschieden.
#[test]
fn jede_null_ist_entschieden() {
    let mut problems = Vec::new();
    let mut unused: BTreeSet<_> = ZERO_IS_NO_GAP.iter().copied().collect();
    for listenart in LISTENARTEN {
        for element in elements(listenart) {
            for field in &element.fields {
                let place = format!("{listenart} {}.{}", element.name, field.name);
                let listed = ZERO_IS_NO_GAP.contains(&field.name);
                unused.remove(field.name);
                match (zero(field), field.none) {
                    (Some(zero), Some(none)) if zero != none => {
                        problems.push(format!("{place}: none(\"{none}\") statt \"{zero}\""));
                    }
                    (Some(_), Some(_)) if listed => {
                        problems.push(format!("{place}: hat none(…) und steht in der Liste"));
                    }
                    (Some(zero), None) if !listed => problems.push(format!(
                        "{place}: Heißt \"{zero}\" hier „keine Angabe“? Dann none(\"{zero}\") \
                         ergänzen, sonst das Feld in ZERO_IS_NO_GAP eintragen"
                    )),
                    (None, Some(none)) => {
                        problems.push(format!("{place}: none(\"{none}\") nimmt das Feld nicht an"));
                    }
                    _ => {}
                }
            }
        }
    }
    problems.extend(unused.iter().map(|name| format!("{name}: gibt es nicht mehr")));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
