# Entwurf: Version 2.0

Aufbau und Schnittstelle der DSV-Bibliothek als Rust-Kern mit dünnen Hüllen für
Node.js und den Browser. Entwurf zu #15, Stand 22.12.2026. **Nichts davon ist
gebaut oder gemessen**; wo eine Zahl geschätzt ist, steht das dabei.

Zahlen über echte Dateien stammen aus `test/fixtures/real` (142 anonymisierte
Dateien) und aus [`architecture.md`](../architecture.md).

## Inhalt

1. [Entscheidungen auf einen Blick](#1-entscheidungen-auf-einen-blick)
2. [Drei Weichenstellungen mit Alternativen](#2-drei-weichenstellungen-mit-alternativen)
3. [Aufbau des Repositorys](#3-aufbau-des-repositorys)
4. [Schema](#4-schema)
5. [Ebenen: Dokument und Modell](#5-ebenen-dokument-und-modell)
6. [Fachliches Modell](#6-fachliches-modell)
7. [Fehler und Befunde](#7-fehler-und-befunde)
8. [Schnittstelle in Rust](#8-schnittstelle-in-rust)
9. [Schnittstelle in TypeScript](#9-schnittstelle-in-typescript)
10. [Hüllen für Node.js und Browser](#10-hüllen-für-nodejs-und-browser)
11. [Plattformen und Veröffentlichung](#11-plattformen-und-veröffentlichung)
12. [Nachweis: Gleichheit, Norm, Robustheit, Leistung](#12-nachweis-gleichheit-norm-robustheit-leistung)
13. [Umsetzung in neun Paketen](#13-umsetzung-in-neun-paketen)
14. [Risiken](#14-risiken)
15. [Abweichungen von Issue #15](#15-abweichungen-von-issue-15)

## 1. Entscheidungen auf einen Blick

| Frage            | Entscheidung                                                                                                 |
| ---------------- | ------------------------------------------------------------------------------------------------------------ |
| Kern             | Ein Crate, reines Rust, `no_std` mit `alloc`, `#![forbid(unsafe_code)]`                                      |
| Schema           | TOML-Dateien; ein Generator erzeugt daraus eingecheckten Rust- und TypeScript-Code sowie die Formatreferenz  |
| Ebenen           | `Document` (Text, verlustfrei) und Modell (fachlich). Beide entstehen beim Lesen, keine hängt an der anderen |
| Modell           | Drei statt vier: Die beiden Ergebnislisten teilen sich `Ergebnisliste`                                       |
| Bezüge           | Besitz ist geschachtelt, Bezug ist eine Nummer. Keine Zeiger, keine Zyklen                                   |
| Lesen            | `read` liefert Modell und Befunde; ein Fehler entsteht nur, wenn nichts Verwertbares da ist                  |
| Schreiben        | `write` prüft vollständig und liefert Dateiname, Text und auf Wunsch das ZIP                                 |
| Übergabe nach JS | Ein JSON-Text je Aufruf, reine Funktionen, keine nativen Klassen                                             |
| Node.js          | `@schroeer-haren/dsv` mit allen acht Binärdateien, sofern gepackt höchstens 5 MB; sonst Plattformpakete      |
| Browser          | `@schroeer-haren/dsv-web`: WebAssembly **ohne Threads** (`wasm32-unknown-unknown`), gleiche Schnittstelle    |
| Rust-Nutzer      | Git-Abhängigkeit mit Tag; crates.io vorerst nicht, der Crate ist aber dafür vorbereitet                      |
| Mindestversionen | Rust 1.88, Node.js 22.12                                                                                     |
| 1.x              | Zweig `1.x`; Maßstab für die Gleichheit ist das veröffentlichte Paket 1.1.0                                  |

## 2. Drei Weichenstellungen mit Alternativen

### 2.1 Woraus entsteht das Formatwissen?

| Weg                                                 | Dafür                                                                                                      | Dagegen                                                                                    |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| **A. Datendatei (TOML) und Generator** (gewählt)    | Neben der Norm lesbar; ein DSV9 ist ein lesbarer Diff; das heutige Schema lässt sich maschinell übertragen | Ein Generator ist zu pflegen; erzeugter Code liegt im Repo                                 |
| B. Derive-Makro an den Rust-Strukturen              | Eine Stelle, Sprung zur Definition im Editor                                                               | Zweiter Crate; schwer lesbare Makrofehler; TypeScript und Doku müssten das Makro nachbauen |
| C. Konstante Tabellen in Rust, zur Laufzeit gelesen | Kein Generator für Rust                                                                                    | Kein Typ je Element: Ein vergessenes Feld fällt erst im Test auf, nicht beim Übersetzen    |

Den Ausschlag für A geben zwei Punkte. Erstens gibt es ein geprüftes Schema in
TypeScript; ein einmaliges Skript schreibt es nach TOML, **niemand tippt die
Felder ab**. Zweitens lässt sich aus der Datei je Element eine Rust-Struktur
erzeugen, die der Übersetzungscode vollständig zerlegen muss (Abschnitt 4.3).
Der Compiler nennt dann bei einem DSV9 jede Stelle, die anzupassen ist.

Der Generator läuft von Hand (`cargo xtask generate`), nicht als `build.rs`. Wer
die Bibliothek einbindet, baut nur fertigen Code.

### 2.2 Was ist das Modell: Zeilen, Graph oder fachliche Objekte?

| Weg                                         | Dafür                                                                               | Dagegen                                                                           |
| ------------------------------------------- | ----------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| A. Typisierte Zeilen als Hauptebene         | Verlustfrei, ein DSV-Element = ein Typ                                              | Der Nutzer löst jeden Bezug selbst; in 1.0 gingen so fehlerhafte Meldungen durch  |
| B. Graph mit Zeigern (`Rc`, Index-Maps)     | Bequemes Wandern                                                                    | Nur zum Lesen; nicht serialisierbar; in Rust sperrig                              |
| **C. Baum mit Nummern als Bezug** (gewählt) | Lesen und Schreiben mit denselben Typen; ist JSON; geht unverändert nach TypeScript | Der Weg vom Start zum Wettkampf braucht einen Nachschlag. Dafür gibt es `index()` |

Dazu kommt die Frage, ob vier Listen vier Modelle brauchen. 1.x sagt ja, weil
die Zeilen der beiden Ergebnislisten verschieden gebaut sind. Das ist eine
Eigenschaft der **Datei**: Die eine wiederholt Person und Verein in jeder
Ergebniszeile, die andere führt sie einmal. Inhaltlich stehen in beiden dieselben
Wettkämpfe, Personen, Starts und Platzierungen. Ein gemeinsames Modell
`Ergebnisliste` heißt für den Nutzer: **ein** Import für beide Dateien.

Der Preis: `art` muss sagen, welche Datei gemeint ist, und die Wertungsklasse
einer Staffel steht nur in der Vereinsergebnisliste. `write` prüft beides.

### 2.3 Wie kommen große Listen nach JavaScript?

| Weg                                                           | Dafür                                                                                                                | Dagegen                                                                                     |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| A. `#[napi(object)]`, Feld für Feld                           | Üblicher Weg, Typen entstehen mit                                                                                    | Viele Aufrufe über die Grenze; jede Struktur doppelt; für den Browser alles ein zweites Mal |
| B. Native Klassen mit Gettern                                 | Übergabe erst bei Bedarf                                                                                             | Nicht serialisierbar, nicht an Worker übergebbar; im Browser von Hand freizugeben           |
| **C. Ein JSON-Text, `JSON.parse` auf der JS-Seite** (gewählt) | Eine Übergabe je Datei; normale Objekte; **derselbe Code für Node.js und Browser**; die Hüllen kennen keine Struktur | Der Text wird zweimal angefasst; nur JSON-Werte (kein `Date`, kein `Map`)                   |

Die napi-rs-Doku nennt die Umwandlung zwischen `Array` und `Vec<T>` ausdrücklich
teuer. Ob C wirklich schneller ist als A, **ist eine Vermutung** und wird in
Paket 1 an der größten echten Datei (0,9 MB) gemessen. Auch bei Gleichstand bleibt
es bei C, weil die Verdopplung aller Strukturen entfällt; nur wenn A mehr als
doppelt so schnell ist, wird neu entschieden. Die öffentliche Schnittstelle hängt
nicht daran.

## 3. Aufbau des Repositorys

```
schema/                     einzige Quelle des Formatwissens
  codes.toml                Wertelisten: Technik, Geschlecht, …
  wettkampfdefinitionsliste.toml
  vereinsmeldeliste.toml
  wettkampfergebnisliste.toml
  vereinsergebnisliste.toml
crates/
  dsv/                      der Kern, eine vollständige Rust-Bibliothek
    src/
      lib.rs                öffentliche Schnittstelle, sonst nichts
      document/             verlustfreie Ebene: Zeilen, Felder, Ändern
      schema/               Tabellentypen; generated.rs
      value/                Datum, Uhrzeit, Zeit, Betrag, Wertungsklasse; codes.rs (erzeugt)
      model/                fachliches Modell je Liste
      format/               Übersetzung Zeilen ↔ Modell je Liste; rows.rs (erzeugt)
      check/                Regeln über mehrere Felder und Zeilen
      diagnostic/           Befunde, Codes, Texte (de, en)
      file/                 Dateiname, ZIP
    examples/               die Beispiele aus Abschnitt 8, lauffähig
    tests/
  dsv-bridge/               JSON hinein, JSON heraus; für beide Hüllen
  dsv-node/                 napi-rs-Hülle
  dsv-wasm/                 wasm-bindgen-Hülle
  xtask/                    Generator, Vergleich mit 1.1.0, Messung
npm/
  shared/                   gemeinsamer TypeScript-Code: Schnittstelle, Werttypen, Fehler; generated/
  dsv/                      Paket @schroeer-haren/dsv (Node.js)
  dsv-web/                  Paket @schroeer-haren/dsv-web (Browser)
examples/react/             kleines Beispiel mit Vite, wird in der CI geprüft
fixtures/                   real/ und synth/, gemeinsam für alle Sprachen
fuzz/                       eigener Workspace, damit er niemanden beim Bauen stört
docs/                       architecture.md, format/ (erzeugte Referenz), migration-2.md
Cargo.toml                  Workspace
```

Im Kern zeigen Abhängigkeiten nur in eine Richtung:

```
file ──► format ──► check ──► model ──► value ──► schema
            └─────► document ───────────────────► schema
diagnostic: von allen benutzbar, benutzt selbst nichts
```

`model` und `document` kennen einander nicht. Die Trennung trägt auch dann, wenn
ein künftiger Standard gar kein Zeilenformat mehr wäre: `model` und `check`
blieben, neben `format/` käme ein zweites Format hinzu.

**Ein Kern-Crate statt mehrerer.** Ein eigener Crate für Lexer oder Schema hätte
keinen eigenen Nutzer, wohl aber eine eigene Version. Module genügen.

### 3.1 Plattformunabhängiger Kern

Der Kern rechnet Bytes in Werte um und zurück. Er benutzt kein Dateisystem, kein
Netz, keine Uhr, keine Ländereinstellung, keine Threads und keine C-Bibliothek.
Gleiche Eingabe ergibt überall gleiche Bytes:

- Zeilenenden sind immer CRLF, unabhängig vom System.
- Reihenfolgen stammen aus Listen oder `BTreeMap`, nie aus einer Hash-Tabelle.
- ZIP-Felder werden ausdrücklich in Little-Endian geschrieben, der Zeitstempel
  ist fest.

**`no_std` mit `alloc`: ja.** Der Mehraufwand ist gering: `core::error::Error`
ist seit Rust 1.81 stabil, `HashMap` entfällt aus dem Grund oben ohnehin, und die
Abhängigkeiten können es. Der Gewinn ist nicht der Mikrocontroller, sondern dass
der Compiler die Regel durchsetzt: `std::fs`, `std::time` und `std::env` lassen
sich gar nicht erst schreiben. Die CI prüft es mit `cargo check` für ein Ziel ohne
`std`. Für Nutzer ändert sich nichts.

Abhängigkeiten des Kerns: `miniz_oxide` (Deflate, Merkmal `zip`, voreingestellt)
und `unicode-normalization` (Umlaute und Akzente im Dateinamen). Auf Wunsch
`serde` (Merkmal `serde`, von den Hüllen benutzt). Den ZIP-Rahmen schreibt die
Bibliothek wie in 1.1.0 selbst.

### 3.2 Einbinden in Rust

```toml
[dependencies]
dsv-schwimmen = { git = "https://github.com/schroeer-haren/dsv", tag = "v2.0.0" }
# neben einem lokalen Klon:
# dsv-schwimmen = { path = "../dsv/crates/dsv" }
```

```rust
use dsv::Vereinsmeldeliste;
```

Beides steht mit 2.0 so in der README. Der Crate heißt `dsv-schwimmen`, die Bibliothek darin `dsv`. Auf crates.io ist
`dsv` von einem CSV-Werkzeug belegt; `dsv-schwimmen` war am 22.12.2026 frei
(ebenso `dsv-format`, `dsv7`, `dsv8`). `dsv-format` klänge nach
„delimiter-separated values“, `dsv8` trüge die Version im Namen.

**Schlank bleibt die Abhängigkeit** so: Der Kern hat kein `build.rs`, der erzeugte
Code ist eingecheckt, und kein Pfad führt vom Kern zu den Hüllen, `npm/` oder
`xtask`. Cargo klont zwar das ganze Repo (heute knapp 5 MB Git-Daten), baut aber
nur den Kern und seine zwei Abhängigkeiten. Eine CI-Prüfung bindet das Repo in
einem Container ohne Node.js als Git-Abhängigkeit in ein leeres Projekt ein und
baut es.

**Ein Tag gilt für Rust und npm.** `v2.1.0` ist der Rust-Stand und die Version
beider npm-Pakete. Weil Cargo die Version aus dem getaggten Stand liest, wird sie
anders als heute **vor** dem Taggen committet; der Release-Lauf bricht ab, wenn
Tag, `Cargo.toml` und `package.json` nicht übereinstimmen.

**crates.io später ohne Umbau:** vollständige Metadaten (`license`,
`description`, `repository`, `rust-version`, `readme`), Doku an jedem
öffentlichen Namen (`#![deny(missing_docs)]`), im Kern nur Abhängigkeiten aus
crates.io, keine aus Git oder Pfaden. In der CI laufen `cargo package` für den
Kern und `cargo semver-checks` gegen den letzten Tag. Nötig wären dann eine erste
Veröffentlichung von Hand mit Token und danach Trusted Publishing; crates.io
bietet es erst für einen vorhandenen Crate an.

### 3.3 Was aus 1.x wird

- Vom Tag `v1.1.0` geht der Zweig `1.x` ab. Dort bleibt alles, wie es ist,
  einschließlich `release.yml`. Er bekommt nur Fehler- und Sicherheitskorrekturen.
- Auf `main` wird der TypeScript-Kern in Paket 1 entfernt. Zwei Umsetzungen
  nebeneinander hießen zwei Werkzeugketten in jedem Lauf, ohne dass jemand die
  alte dort ändern sollte.
- **Vergleichsmaßstab ist das veröffentlichte Paket**, als Entwicklungsabhängigkeit
  `"dsv-1": "npm:@schroeer-haren/dsv@1.1.0"`. Es kann nicht versehentlich
  mitgeändert werden.
- npm-Marken: `latest` bleibt bis 2.0.0 auf 1.x, Vorversionen erscheinen unter
  `beta`. Danach erscheinen Korrekturen an 1.x unter `v1`.
- 1.x endet sechs Monate nach 2.0.0, frühestens wenn SwimDesk umgestellt ist.

## 4. Schema

### 4.1 Form

```toml
# schema/vereinsmeldeliste.toml (Auszug)
listenart = "Vereinsmeldeliste"

[[element]]
name = "KARIMELDUNG"
row = "KampfrichterRow"
occurs = "0..n"
doc = "Ein gemeldeter Kampfrichter."
spec = { 7 = 20, 8 = 21 }          # Seite der Norm
fields = [
  { name = "nummerKampfrichter", type = "Zahl", required = true, key = true, doc = "Kennung innerhalb der Datei." },
  { name = "name",               type = "Text", required = true, doc = "Nachname, Vorname." },
  { name = "kampfrichtergruppe", type = "Code", required = true, codes = "Kampfrichtergruppe", doc = "Einsatzgruppe." },
  { name = "geschlecht",         type = "Code", codes = "Geschlecht", allow = ["M", "W", "D"], since = 8, doc = "Geschlecht der Person." },
]

[[element]]
name = "KARIABSCHNITT"
row = "EinsatzRow"
occurs = "0..n"
doc = "Ein Abschnitt, für den die Person bereitsteht."
spec = { 7 = 20, 8 = 21 }
fields = [
  { name = "nummerKampfrichter", type = "Zahl", required = true, ref = "KARIMELDUNG", doc = "Der Kampfrichter." },
  { name = "abschnittsnummer",   type = "Zahl", required = true, ref = "ABSCHNITT", range = [0, 99], doc = "Der Abschnitt." },
  { name = "einsatzwunsch",      type = "Code", codes = "Kampfrichterposition", doc = "Gewünschte Aufgabe." },
]
```

```toml
# schema/codes.toml (Auszug)
[Technik]
doc = "Schwimmart."
values = [
  { code = "F", name = "Freistil",      label = "Freistil" },
  { code = "R", name = "Ruecken",       label = "Rücken" },
  { code = "S", name = "Schmetterling", label = "Schmetterling" },
]

[Kampfrichterposition]
doc = "Aufgabe im Kampfgericht."
values = [
  { code = "SP",  name = "Sprecher", label = "Sprecher" },
  { code = "SPR", alias_of = "SP", read = "warning" },   # kommt in echten Dateien vor
]
```

Ob ein Wert der Norm fehlt, aber gelesen oder auch geschrieben werden darf
(heute `tolerated` und `specGap`), steht als `read` und `write` am Wert, je Liste
überschreibbar. `since`, `until` und ein nach Version aufgeschlüsselter Wert
(`required = { 7 = false, 8 = true }`) sind an Elementen, Feldern und Codes
erlaubt. Seitenzahlen ersetzen die heutigen Zeilenverweise auf eine private
Textfassung; mit ihnen kann jeder die Norm aufschlagen. (Die Seitenzahlen im
Auszug sind Beispiele und werden beim Export geprüft.)

Erklärende Texte sind eigene Formulierungen, keine Abschrift der Norm.

### 4.2 Was daraus entsteht

| Aus dem Schema erzeugt                                     | Von Hand geschrieben                             |
| ---------------------------------------------------------- | ------------------------------------------------ |
| Tabellen für Feldzahl, Pflicht, Bereich, Vorkommen         | Das fachliche Modell mit seinen Doku-Kommentaren |
| Zeilentypen `rows::*` samt Lesen und Schreiben eines Felds | Übersetzung Zeilen ↔ Modell (`format/`)          |
| Code-Aufzählungen in Rust und TypeScript mit Klartext      | Regeln über mehrere Felder (`check/`)            |
| `docs/format/*.md`: Referenz aller Elemente mit Versionen  | Werttypen                                        |

Die TypeScript-Typen des Modells entstehen **aus den Rust-Strukturen** (`ts-rs`,
nur beim Generieren aktiv), samt Doku-Kommentar an jedem Feld. Damit hat jede
Aussage genau eine Quelle: das Format im Schema, die Bedeutung im Modell. Eine
CI-Prüfung generiert neu und verlangt, dass sich nichts ändert.

Verworfen: auch das Modell in TOML zu beschreiben. Es wäre eine selbst erfundene
Sprache für etwas, das Rust-Strukturen besser ausdrücken.

### 4.3 Der Compiler als Wächter

Jede Zeile wird zu einer erzeugten, internen Struktur, und die Übersetzung
zerlegt sie **ohne `..`**:

```rust
// erzeugt
pub(crate) struct EinsatzRow {
    pub nummer_kampfrichter: Cell<u32>,
    pub abschnittsnummer: Cell<u32>,
    pub einsatzwunsch: Cell<Kampfrichterposition>,
}

// von Hand, format/vereinsmeldeliste.rs
let EinsatzRow { nummer_kampfrichter, abschnittsnummer, einsatzwunsch } = row;
```

Kommt ein Feld hinzu, übersetzt diese Zeile nicht mehr. Kein Feld geht so still
verloren wie Meldeschluss und Meldegeld in 1.0. `Cell<T>` unterscheidet leer,
gültig und ungültig (mit Rohtext).

### 4.4 Was ein DSV9 kostet

| Änderung in der Norm                   | Arbeit                                                                                                                      |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Neuer Code (wie die Kicks in DSV8)     | Eine Zeile in `codes.toml`, neu generieren                                                                                  |
| Neues Feld                             | Eine Zeile im Schema, ein `Option`-Feld im Modell, die vom Compiler genannten Stellen                                       |
| Feld entfällt oder wird Pflicht        | `until = 8` oder `required = { 9 = true }`                                                                                  |
| Neues Element                          | Ein Abschnitt im Schema, ein Modelltyp, Übersetzung in beide Richtungen                                                     |
| Gleiche Schreibweise, andere Bedeutung | Doku am Modellfeld und Regel in `check/`. Beispiel heute: Die Meldegeldpauschale gilt in DSV7 je Meldung, in DSV8 je Verein |
| Ganz anderes Dateiformat               | Neues Modul neben `format/`; Modell und Regeln bleiben                                                                      |

Dazu `Version::Dsv9`. Nichts davon bricht die Schnittstelle: Aufzählungen und
Strukturen sind `#[non_exhaustive]`, ein DSV9 ist also eine 2.x-Fassung.

## 5. Ebenen: Dokument und Modell

```
Bytes ──► Document ──► Zeilen (intern) ──► Modell
             │                               │
             │ as_bytes(): dieselben Bytes   │ write(): geprüfte, neue Datei
```

**`Document`** hält den Text am Stück und je Zeile nur Positionen. Die Zeilen
decken den Text lückenlos ab, deshalb ist das bytegleiche Zurückschreiben keine
Leistung des Schreibers, sondern die Rückgabe des Originals. Der Speicherbedarf
sinkt gegenüber heute (rund das Zehnfache der Eingabe) erwartbar deutlich.

**Das Modell** enthält, was fachlich gemeint ist: aufgelöste Unterlassungswerte,
Werttypen, keine Randleerzeichen, keine Kommentare. Geschrieben wird daraus eine
neue Datei in kanonischer Form.

`read` liefert beides. So bleibt alles Unbekannte und Kaputte erhalten:

| In der Datei                                   | Im `Document` | Im Modell                                                              |
| ---------------------------------------------- | ------------- | ---------------------------------------------------------------------- |
| Kommentar, Leerzeile, Leerzeichen, BOM         | ja            | nein                                                                   |
| Unbekanntes Element, überzählige Felder        | ja            | nein, Befund                                                           |
| Unbekannter Code, etwa Technik `Q`             | ja            | `Technik::Unbekannt("Q")`, Befund                                      |
| Pflichttext leer (35 Kampfrichter ohne Verein) | ja            | leerer Text, Befund                                                    |
| Datum, Zeit oder Zahl fehlt oder ist unlesbar  | ja            | `None`, Befund                                                         |
| Schlüssel oder Bezug unlesbar                  | ja            | Zeile fehlt, Befund `row-skipped`: Ohne Nummer ist ihr Platz unbekannt |
| Verweis ins Leere                              | ja            | Nummer bleibt stehen, Befund `dangling-reference`                      |
| Gleiche Kennung, andere Person                 | ja            | zwei Personen mit gleicher Kennung, Befund `ambiguous-reference`       |

Kleine Zeilen, deren einziger Inhalt ein Wert ist (Zwischenzeit, Reaktion,
Pflichtzeit, Meldegeld), entfallen mit `row-skipped`, wenn dieser Wert unlesbar
ist.

Daraus folgt eine einfache Regel für Nutzer: **Fremde Datei ändern heißt
`Document` ändern, eigene Datei erzeugen heißt Modell schreiben.**

```rust
document.set_field(214, "vereinDesKampfrichters", "SV Musterstadt")?;
```

ändert genau dieses Feld. Alle anderen Zeilen bleiben Byte für Byte, wie sie
waren. Der neue Wert darf keine Zeichen enthalten, die Feld oder Zeile beenden.

Das ersetzt die vier `…PreservingDefects`-Funktionen. Ihr Zweck war „Protokoll
lesen, einen Eintrag ändern, speichern“, obwohl die Datei an anderer Stelle
Mängel hat. Dabei verloren sie Kommentare und Leerzeilen; `set_field` verliert
nichts. Eine Schreiboption, die Mängel durchlässt, gibt es nicht mehr.

## 6. Fachliches Modell

### 6.1 Regeln

1. **Besitz wird geschachtelt, Bezug ist eine Nummer.** Ein Start gehört einer
   Person und steht bei ihr. Der Wettkampf gehört niemandem, der Start nennt
   seine Nummer.
2. **Ein Ort je Angabe.** Kein Start steht zusätzlich unter dem Wettkampf. Für die
   andere Blickrichtung gibt es `index()`.
3. **`None` heißt: steht nicht da.** Für fehlende DSV-ID, Vereinskennzahl und Zeit
   schreibt die Norm `0` oder `00:00:00,00` vor; das übernimmt die Bibliothek in
   beide Richtungen.
4. **Unterlassungswerte sind eingesetzt**, etwa bei der leeren Obergrenze einer
   Wertung, die „wie die untere“ bedeutet und nicht „offen“.
5. **Namen folgen der Norm, ohne ihre Wiederholungen**: `wettkampf.nummer` statt
   `wettkampfnr`, `person.id` statt `veranstaltungsId`.
6. **Felder, die eine Version nicht kennt, sind optional.** Ist eines gesetzt und
   wird als DSV7 geschrieben, ist das ein Fehler (`not-in-version`), kein stiller
   Verlust.

### 6.2 Werttypen

| Rust                           | TypeScript                          | Datei         | Anmerkung                                                                                     |
| ------------------------------ | ----------------------------------- | ------------- | --------------------------------------------------------------------------------------------- |
| `Datum`                        | `Datum`: `'2027-01-10'`             | `10.01.2027`  | ISO-Text sortiert richtig und passt zu `Temporal.PlainDate.from`; `Date` trüge eine Zeitzone  |
| `Uhrzeit`                      | `Uhrzeit`: `'09:00'`                | `09:00`       |                                                                                               |
| `Zeit`                         | `Zeit`: Zahl mit Marke, Hundertstel | `00:01:02,45` | Vergleichen und Abziehen gehen direkt; die Marke verhindert, dass Millisekunden hineingeraten |
| `Betrag`                       | `Betrag`: Zahl mit Marke, Cent      | `10,00`       |                                                                                               |
| `Strecke { starter, meter }`   | `{ starter?, meter }`               | zwei Felder   | `4×50 m`; `starter` fehlt, wenn die Datei nichts angibt                                       |
| `Wertungsklasse`               | Union mit `typ`                     | drei Felder   | siehe unten                                                                                   |
| Codes, etwa `Technik::Ruecken` | `'ruecken'`                         | `R`           | Klartext über `label()`, Code über `code()`                                                   |

Zeiten lesen auch Eingaben von Menschen: `"1:02,45".parse::<Zeit>()` und
`Zeit.parse('1:02,45')`.

```rust
#[non_exhaustive]
pub enum Wertungsklasse {
    /// Offene Klasse.
    Offen,
    /// Vom ältesten bis zum jüngsten Jahrgang; `None` heißt „und älter“ bzw. „und jünger“.
    Jahrgang { von: Option<u16>, bis: Option<u16> },
    /// Von der ältesten bis zur jüngsten Altersklasse.
    Altersklasse { von: Option<Altersklasse>, bis: Option<Altersklasse> },
    /// Nicht deutbar; Rohwerte aus der Datei. Lässt sich nicht schreiben.
    Unbekannt { typ: String, von: String, bis: String },
}
pub enum Altersklasse { A, B, C, D, E, J, Masters(u16), MastersStaffel(u16) }

impl Wertungsklasse {
    /// Ob der Jahrgang in die Klasse fällt. Die offene Klasse nimmt alle;
    /// `None`, wenn die Klasse nicht nach Jahrgängen teilt.
    pub fn umfasst(&self, jahrgang: u16) -> Option<bool>;
}
```

Damit ist die offene Frage aus 1.0 („JGAK ist eine Zeichenkette“) beantwortet:
Auf Ebene des Elements ist der Typ (`JG`, `AK`) bekannt, der einem einzelnen Feld
fehlte. In echten Dateien sind Grenzen vertauscht (829 Wertungen); die Werte
bleiben, wie sie sind, `umfasst` kommt mit beiden Reihenfolgen zurecht.

### 6.3 Gemeinsame Bausteine

In den Übersichten der Abschnitte 6.3 bis 6.6 sind alle Felder öffentlich und alle
Typen `#[non_exhaustive]`; `pub` ist der Kürze halber weggelassen.

```rust
struct Erzeuger      { software: String, version: String, kontakt: String }
struct Veranstaltung { bezeichnung: String, ort: String, bahnlaenge: Bahnlaenge, zeitmessung: Zeitmessung }
struct Kontakt {
    name: String, email: String,
    strasse: Option<String>, plz: Option<String>, ort: Option<String>, land: Option<String>,
    telefon: Option<String>, fax: Option<String>,
}
struct Ausrichter    { name: String, kontakt: Kontakt }
struct Qualifikation { nummer: u16, art: Option<Wettkampfart> }
struct Wertung       { id: u32, klasse: Wertungsklasse, geschlecht: Option<Geschlecht>, name: String }
/// Nummer und Art zusammen: Dieselbe Nummer gibt es als Vorlauf und als Finale.
struct WettkampfKey  { nummer: u16, art: Wettkampfart }
```

### 6.4 `Wettkampfdefinitionsliste`

```rust
struct Wettkampfdefinitionsliste {
    erzeuger: Erzeuger,
    veranstaltung: Veranstaltung,
    schwimmhalle: Option<Schwimmhalle>,       // Element VERANSTALTUNGSORT
    ausschreibung_im_netz: Option<String>,
    veranstalter: String,
    ausrichter: Option<Ausrichter>,
    meldeadresse: Option<Kontakt>,
    meldeschluss: Option<Meldeschluss>,       // { datum, uhrzeit }
    bankverbindung: Option<Bankverbindung>,   // { bank, iban, bic, kontoinhaber (ab DSV8) }
    lastschrift: Option<bool>,                // ab DSV8, schließt bankverbindung aus
    besonderes: Option<String>,
    nachweis: Option<Nachweis>,               // { von, bis, bahnlaenge }
    abschnitte: Vec<Abschnitt>,               // { nummer, datum, einlass, kampfrichtersitzung, anfangszeit, relativ }
    wettkaempfe: Vec<Wettkampf>,
    meldegelder: Vec<Meldegeld>,              // { art, betrag, wettkampf }
}
struct Wettkampf {
    nummer: u16, art: Wettkampfart, abschnitt: u8,
    strecke: Strecke, technik: Technik, ausuebung: Ausuebung,
    geschlecht: Geschlecht, bestenliste: Bestenliste,
    qualifikation: Option<Qualifikation>,
    wertungen: Vec<Wertung>,
    pflichtzeiten: Vec<Pflichtzeit>,          // { klasse, zeit, geschlecht }
}
```

Was die Norm verlangt, eine kaputte Datei aber weglassen kann, ist hier `Option`.
`write` verlangt es.

### 6.5 `Vereinsmeldeliste`

```rust
struct Vereinsmeldeliste {
    erzeuger: Erzeuger,
    veranstaltung: Veranstaltung,
    abschnitte: Vec<Abschnitt>,               // { nummer, datum, anfangszeit, relativ }
    wettkaempfe: Vec<Wettkampf>,              // wie oben, ohne bestenliste, wertungen, pflichtzeiten
    verein: Verein,                           // { name, kennzahl, landesverband, nation, lastschrift (ab DSV8) }
    ansprechpartner: Kontakt,
    kampfrichter: Vec<Kampfrichter>,
    trainer: Vec<Trainer>,                    // { nummer, name, geschlecht (ab DSV8) }
    personen: Vec<Person>,
    staffeln: Vec<Staffel>,
}
struct Kampfrichter {
    nummer: Option<u32>,                      // wird beim Schreiben vergeben, wenn sie fehlt
    name: String, gruppe: Kampfrichtergruppe,
    geschlecht: Option<Geschlecht>,           // ab DSV8
    einsaetze: Vec<Einsatz>,                  // { abschnitt, wunsch }
}
struct Person {
    id: u32, name: String, dsv_id: Option<u32>,
    geschlecht: Geschlecht, jahrgang: Option<u16>, altersklasse: Option<u16>,
    trainer: Option<u32>, nationen: Vec<String>,
    handicap: Option<Handicap>,               // { dbs_id, ipc_id, startklasse, brust, lagen, exceptions }
    starts: Vec<Start>,                       // { wettkampf, meldezeit }; leer bei reinen Staffelschwimmern
}
struct Staffel {
    id: u32, mannschaft: u32, klasse: Wertungsklasse, name: Option<String>,
    starts: Vec<Staffelstart>,                // { wettkampf, meldezeit, besetzung: [{ platz, person }] }
}
```

Hier nennt ein Start nur die Wettkampf**nummer**, weil die Datei nicht mehr
hergibt.

### 6.6 `Ergebnisliste`

```rust
struct Ergebnisliste {
    art: Ergebnisart,                         // Wettkampf oder Verein: welche der beiden Dateien
    erzeuger: Erzeuger, veranstaltung: Veranstaltung,
    veranstalter: String, ausrichter: Option<Ausrichter>,
    abschnitte: Vec<Abschnitt>,
    kampfgericht: Vec<Kampfrichter>,          // { abschnitt, position, name, verein }
    wettkaempfe: Vec<Wettkampf>,              // mit bestenliste und wertungen
    vereine: Vec<Verein>,                     // genau einer bei Ergebnisart::Verein
    personen: Vec<Person>,
    staffeln: Vec<Staffel>,
}
struct Person {
    id: u32, name: String, dsv_id: Option<u32>,
    geschlecht: Geschlecht, jahrgang: Option<u16>, altersklasse: Option<u16>,
    nationen: Vec<String>,
    verein: Vereinsbezug,                     // { name, kennzahl }; bei beiden Dateien gefüllt
    starts: Vec<Start>,
}
struct Start {
    wettkampf: WettkampfKey,
    endzeit: Option<Zeit>,
    nichtwertung: Option<Nichtwertung>,       // DS, NA, AB, AU, ZU
    bemerkung: Option<String>,
    platzierungen: Vec<Platzierung>,          // { wertung, platz }
    enm: Option<Enm>,                         // erhöhtes nachträgliches Meldegeld
    zwischenzeiten: Vec<Zwischenzeit>,        // { meter, zeit }
    reaktion: Option<Reaktion>,               // { zeit, vor_signal }
}
struct Staffel {
    id: u32, mannschaft: u32, verein: Vereinsbezug,
    klasse: Option<Wertungsklasse>,           // nur in der Vereinsergebnisliste
    starts: Vec<Staffelstart>,                // wie Start, dazu besetzung, abloesen, disqualifizierter_platz
}
```

Die Datei wiederholt ein Ergebnis je Wertung. Endzeit, Grund der Nichtwertung und
Bemerkung hängen trotzdem am Start: In allen 13.903 Wiederholungen von
Einzelergebnissen im echten Bestand weichen diese Angaben nie voneinander ab. Tun
sie es doch, gilt die erste Zeile, und es entsteht `conflicting-rows`.

Die `id` einer Staffel ist in der Wettkampfergebnisliste nur je Wettkampf
eindeutig. Zusammengefasst wird deshalb über Kennung, Verein und
Mannschaftsnummer.

Kleine Helfer, die jeder sonst selbst und leicht falsch schreibt:

- `start.gueltige_zeit()`: die Endzeit, sofern gewertet.
- `liste.index()`: Wettkampf zum Schlüssel, Starts und Staffeln zum Wettkampf,
  Wertung und Person zur ID.
- `Vereinsmeldeliste::zu(&ausschreibung, …)`: übernimmt Veranstaltung, Abschnitte
  und Wettkämpfe einer Ausschreibung.

Nicht enthalten bleiben Meldegeldsumme, Bestzeitenlogik und Altersklassenrechnung.

## 7. Fehler und Befunde

**Lesen ist tolerant.** Ein `ReadError` entsteht nur, wenn es nichts zu lesen
gibt; alles andere ist ein Befund neben dem Ergebnis. 28 von 142 echten Dateien
haben leere Pflichtfelder und sind trotzdem brauchbar. Die Stufe `fatal` entfällt
damit: Was fatal war, ist der Fehlerfall.

**Schreiben ist streng.** Ein einziger `error` verhindert die Datei. Es gibt keine
Option, die das abschaltet.

```rust
pub struct Diagnostic {
    pub code: Code,                 // stabil: "missing-required-field"
    pub severity: Severity,         // Error, Warning, Info
    pub line: Option<u32>,          // beim Lesen: Zeile, ab 1
    pub path: Option<String>,       // Stelle im Modell: "personen[3].starts[0].meldezeit"
    pub element: Option<String>,    // "STARTPN"
    pub field: Option<String>,      // "meldezeit"
    pub value: Option<String>,      // der beanstandete Wert
    pub expected: Option<String>,   // was erwartet war
}
```

- Fundstellen gibt es nur, wo sie echt sind. `line` fehlt beim Schreiben, `path`
  fehlt, wenn die Zeile kein Gegenstück im Modell hat. Eine Spalte wird nicht
  versprochen; `element` und `field` nennen die Stelle genauer als eine Zahl, die
  in Rust Bytes und in JavaScript UTF-16-Einheiten zählte.
- **Eine Regel, zwei Strengen.** Lesen und Schreiben benutzen dieselben Regeln. Je
  Code legt eine Tabelle die Stufe für beide Richtungen fest; ein neuer Code ohne
  beide Angaben übersetzt nicht. Beim Lesen laufen damit auch die Prüfungen, die in
  1.x nur `checkVereinsmeldeliste` kannte.
- Texte gibt es deutsch und englisch, erzeugt aus Code und Angaben. Der Wortlaut
  ist nicht zugesichert, die Codes sind es. Neue Codes sind keine brechende
  Änderung.
- Gegen übergroße Befundlisten aus feindlichen Dateien: höchstens 1000 je Datei,
  danach ein `too-many-diagnostics` mit der Gesamtzahl.

| Code                                                                           | Lesen    | Schreiben |
| ------------------------------------------------------------------------------ | -------- | --------- |
| `missing-required-field`, `missing-element`                                    | error    | error     |
| `cardinality-violation`, `mutually-exclusive-elements`                         | error    | error     |
| `invalid-value`, `unknown-code`                                                | error¹   | error¹    |
| `not-in-version`                                                               | error    | error     |
| `unknown-element`, `row-skipped`                                               | error    | –         |
| `dangling-reference`, `ambiguous-reference`, `duplicate-entry`                 | warning  | error     |
| `start-type-mismatch`, `implausible-value`                                     | warning  | error     |
| `conditional-field-required`                                                   | warning¹ | warning¹  |
| `element-order-violation`, `unterminated-field-list`, `unexpected-field-count` | warning  | –         |
| `unexpected-bom`, `replacement-character`, `conflicting-rows`                  | warning  | –         |
| `forbidden-character`, `unknown-field`                                         | –        | error     |
| `missing-dsv-id`                                                               | –        | info      |

¹ Einzelne Regeln und Werte weichen ab, wie heute im Schema vermerkt. Beispiel:
Gemischte Wettkämpfe ohne Zuordnung `SW` sind in echten Dateien häufig und bleiben
in beiden Richtungen eine Warnung.

`–` heißt, dass der Fall dort nicht entstehen kann. Reihenfolge, Trennzeichen und
Zahl der Felder bestimmt beim Schreiben allein die Bibliothek.

## 8. Schnittstelle in Rust

```rust
// Lesen. Nimmt &[u8], &str, Vec<u8>; eine .DSV8z wird am Inhalt erkannt und entpackt.
pub fn read(data: impl AsRef<[u8]>) -> Result<Reading, ReadError>;
pub fn read_as<L: Model>(data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError>;

pub struct Reading<L = Liste> {
    pub version: Version,
    pub liste: L,
    pub diagnostics: Vec<Diagnostic>,
    pub document: Document,
}
impl<L> Reading<L> { pub fn has_errors(&self) -> bool; }

pub enum Liste {
    Wettkampfdefinitionsliste(Wettkampfdefinitionsliste),
    Vereinsmeldeliste(Vereinsmeldeliste),
    Ergebnisliste(Ergebnisliste),
}
impl Liste { pub fn listenart(&self) -> Listenart; }      // die vier Arten der Norm

pub struct ReadOptions { /* … */ }                         // Vorgabe: 16 MiB entpackt
impl ReadOptions {
    pub fn new() -> Self;
    pub fn max_unpacked_bytes(self, bytes: usize) -> Self;
    pub fn read(&self, data: impl AsRef<[u8]>) -> Result<Reading, ReadError>;
    pub fn read_as<L: Model>(&self, data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError>;
}

// Prüfen und schreiben. Model ist versiegelt: Liste und die drei Modelle.
pub fn check(liste: &impl Model, version: Version) -> Vec<Diagnostic>;
pub fn write(liste: &impl Model, version: Version) -> Result<DsvFile, WriteError>;

pub struct WriteOptions { /* … */ }
impl WriteOptions {
    pub fn new(version: Version) -> Self;
    pub fn sequence_number(self, number: u32) -> Self;     // Haren1, Haren2, …
    pub fn write(&self, liste: &impl Model) -> Result<DsvFile, WriteError>;
}

pub struct DsvFile { /* … */ }
impl DsvFile {
    pub fn name(&self) -> &str;                            // 2027-01-10-Haren-SVHaren-Me.DSV8
    pub fn text(&self) -> &str;                            // UTF-8 ohne BOM, CRLF
    pub fn into_text(self) -> String;
    pub fn diagnostics(&self) -> &[Diagnostic];            // Warnungen und Hinweise
    pub fn pack(&self) -> Result<PackedFile, PackError>;   // .DSV8z; Fehler bei DSV7
}
pub struct PackedFile { pub name: String, pub bytes: Vec<u8> }

#[non_exhaustive] pub enum Version  { Dsv7, Dsv8 }
#[non_exhaustive] pub enum Language { De, En }

// Fehler
#[non_exhaustive]
pub enum ReadError {
    Empty,
    NotDsv,                                                // kein FORMAT-Element
    InvalidEncoding { line: u32 },
    UnsupportedVersion { found: String },                  // DSV6 und älter, Unbekanntes
    UnknownListenart { found: String },
    WrongListenart { expected: &'static str, found: Listenart },
    TooLarge { limit: usize },
    InvalidArchive { reason: ArchiveProblem },
}
pub struct WriteError { /* … */ }
impl WriteError { pub fn diagnostics(&self) -> &[Diagnostic]; }
// Alle Fehlertypen: core::error::Error, Display (englisch), code() -> &'static str, message(Language) -> String

// Verlustfreie Ebene. Liest jede Version und jede Listenart, auch DSV6.
impl Document {
    pub fn parse(data: impl AsRef<[u8]>) -> Result<Document, ReadError>;
    pub fn as_str(&self) -> &str;
    pub fn as_bytes(&self) -> &[u8];
    pub fn listenart(&self) -> Option<&str>;
    pub fn version(&self) -> Option<&str>;
    pub fn lines(&self) -> impl Iterator<Item = Line<'_>>;
    pub fn elements(&self) -> impl Iterator<Item = Element<'_>>;
    pub fn set_field(&mut self, line: u32, field: &str, value: &str) -> Result<(), EditError>;
}
pub struct Line<'a> { pub number: u32, pub text: &'a str, pub ending: &'a str, pub kind: LineKind<'a> }
pub enum LineKind<'a> { Element(Element<'a>), Comment, Blank }
impl<'a> Element<'a> {
    pub fn line(&self) -> u32;
    pub fn name(&self) -> &'a str;
    pub fn fields(&self) -> impl Iterator<Item = &'a str>;
    pub fn field(&self, name: &str) -> Option<&'a str>;    // Name aus dem Schema
    pub fn comment(&self) -> Option<&'a str>;
}

// Werttypen
impl Zeit    { pub fn from_hundredths(value: u32) -> Option<Zeit>; pub fn hundredths(self) -> u32; }
impl Betrag  { pub fn from_cents(value: u32) -> Betrag; pub fn cents(self) -> u32; }
impl Datum   { pub fn new(jahr: u16, monat: u8, tag: u8) -> Option<Datum>; /* jahr(), monat(), tag() */ }
impl Uhrzeit { pub fn new(stunde: u8, minute: u8) -> Option<Uhrzeit>; /* stunde(), minute() */ }
// Alle vier: Copy, Ord, FromStr, Display. Zeit zeigt sich kurz („1:02,45“).

// Jeder Code-Typ
impl Technik { pub fn code(&self) -> &str; pub fn label(&self) -> &str; pub fn from_code(code: &str) -> Technik; }
```

Im Wurzelmodul liegen Funktionen, Werttypen, Codes, gemeinsame Bausteine und die
drei Modelle. Untertypen liegen im Modul ihrer Liste, etwa
`dsv::vereinsmeldeliste::Person`. Das ersetzt die Präfixe aus 1.x.

`#[non_exhaustive]` verbietet Struktur-Literale außerhalb des Crates. Deshalb hat
jeder Typ ein `new` mit den Angaben, ohne die er sinnlos ist, und je freiwilligem
Feld einen gleichnamigen Setzer; bei Listen fügt ein Setzer in der Einzahl
(`start`, `einsatz`) einen Eintrag an. Das ist etwas mehr Code in der Bibliothek,
aber der Grund, warum ein neues Feld kein 3.0 erzwingt.

### 8.1 Ausschreibung lesen

```rust
use dsv::{Geschlecht, Wettkampfdefinitionsliste};

let bytes = std::fs::read("ausschreibung.dsv8")?;
let ausschreibung = dsv::read_as::<Wettkampfdefinitionsliste>(&bytes)?.liste;

if let Some(schluss) = &ausschreibung.meldeschluss {
    println!("Meldeschluss: {} um {} Uhr", schluss.datum, schluss.uhrzeit);
}

// Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
for wettkampf in &ausschreibung.wettkaempfe {
    let passt = matches!(wettkampf.geschlecht, Geschlecht::Weiblich | Geschlecht::Gemischt)
        && wettkampf.wertungen.iter().any(|w| w.klasse.umfasst(2012) == Some(true));

    if passt {
        println!("{}: {} {}", wettkampf.nummer, wettkampf.strecke, wettkampf.technik.label());
    }
}
```

### 8.2 Vereinsmeldung schreiben

```rust
use dsv::vereinsmeldeliste::{Kampfrichter, Person, Staffel, Staffelstart, Start, Verein};
use dsv::{Erzeuger, Geschlecht, Kampfrichtergruppe, Kontakt, Version, Vereinsmeldeliste, Wertungsklasse};

let mut meldung = Vereinsmeldeliste::zu(
    &ausschreibung,
    Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
    Verein::new("SV Musterstadt", "GER").kennzahl(1234).landesverband(9),
    Kontakt::new("Meier, Anna", "anna@example.org"),
);

meldung.personen = vec![
    Person::new(1, "Schmidt, Lea", Geschlecht::Weiblich, 2012)
        .dsv_id(123456)
        .start(Start::new(1).meldezeit("32,10".parse()?)),
    Person::new(2, "Berg, Mia", Geschlecht::Weiblich, 2012),
    Person::new(3, "Lang, Ida", Geschlecht::Weiblich, 2013),
    Person::new(4, "Kurz, Eva", Geschlecht::Weiblich, 2013),
];

meldung.staffeln.push(
    Staffel::new(1, Wertungsklasse::jahrgang(2012, 2013))
        .start(Staffelstart::new(12).meldezeit("2:18,40".parse()?).besetzung([1, 2, 3, 4])),
);

meldung.kampfrichter.push(
    Kampfrichter::new("Meier, Jan", Kampfrichtergruppe::Wettkampfrichter)
        .geschlecht(Geschlecht::Maennlich)
        .einsatz(1)
        .einsatz(2),
);

let datei = dsv::write(&meldung, Version::Dsv8)?;
std::fs::write(datei.name(), datei.text())?;       // 2027-01-10-Haren-SVMusterstadt-Me.DSV8

let gepackt = datei.pack()?;                        // auf Wunsch: ….DSV8z
std::fs::write(&gepackt.name, &gepackt.bytes)?;
```

`besetzung([1, 2, 3, 4])` nimmt die Personen in Schwimmreihenfolge. Ohne
Ausschreibung setzt man `abschnitte` und `wettkaempfe` selbst:

```rust
Wettkampf::new(12, Strecke::staffel(4, 50), Technik::Freistil, Geschlecht::Weiblich).abschnitt(2)
```

Vorgaben sind hier Entscheidung, ganze Lage, Abschnitt 1.

### 8.3 Ergebnisse lesen, Bestzeiten entnehmen

```rust
use std::collections::BTreeMap;
use dsv::{Ergebnisliste, Zeit};

let ergebnisse = dsv::read_as::<Ergebnisliste>(&bytes)?.liste;     // Protokoll oder Vereinsliste
let index = ergebnisse.index();

for person in ergebnisse.personen.iter().filter(|p| p.verein.kennzahl == Some(1234)) {
    let mut bestzeiten = BTreeMap::<String, Zeit>::new();

    for start in &person.starts {
        let Some(wettkampf) = index.wettkampf(&start.wettkampf) else { continue };
        let Some(zeit) = start.gueltige_zeit() else { continue };

        bestzeiten
            .entry(format!("{} {}", wettkampf.strecke, wettkampf.technik.label()))
            .and_modify(|beste| *beste = zeit.min(*beste))
            .or_insert(zeit);
    }
    println!("{}: {bestzeiten:?}", person.name);
}
```

### 8.4 Fehlerhafte Datei

```rust
use dsv::{Language, ReadError};

match dsv::read(&bytes) {
    Ok(gelesen) => {
        for befund in &gelesen.diagnostics {
            println!("{}", befund.message(Language::De));
            // Zeile 214: Beim Kampfrichter fehlt der Verein.
        }
        importiere(gelesen.liste);
    }
    Err(ReadError::UnsupportedVersion { found }) => println!("DSV{found} wird nicht unterstützt."),
    Err(fehler) => println!("{}", fehler.message(Language::De)),
}
```

### 8.5 Unverändert zurückschreiben, ein Feld ändern

```rust
let mut document = dsv::Document::parse(&bytes)?;
assert_eq!(document.as_bytes(), bytes);

let luecken: Vec<u32> = document
    .elements()
    .filter(|e| e.name() == "KAMPFGERICHT" && e.field("vereinDesKampfrichters") == Some(""))
    .map(|e| e.line())
    .collect();

for zeile in luecken {
    document.set_field(zeile, "vereinDesKampfrichters", "SV Musterstadt")?;
}
std::fs::write("protokoll.dsv7", document.as_bytes())?;
```

## 9. Schnittstelle in TypeScript

Sie gilt für beide Pakete, `@schroeer-haren/dsv` und `@schroeer-haren/dsv-web`. Im
Browser kommt allein `init` hinzu (Abschnitt 9.6).

```ts
export function read(data: Uint8Array | string, options?: ReadOptions): Reading;
export function read<M extends keyof Modelle>(
  data: Uint8Array | string,
  options: ReadOptions & { expect: M },
): Reading<Modelle[M]>;

export interface ReadOptions {
  /** Höchstgröße einer entpackten .DSV8z in Bytes; Vorgabe 16 MiB. */
  maxUnpackedBytes?: number;
  /** Sprache von `message`; Vorgabe `en`. */
  language?: 'de' | 'en';
}
export interface Reading<L extends Liste = Liste> {
  version: Version;
  liste: L;
  diagnostics: Diagnostic[];
  document: DsvDocument;
}
export type Version = 7 | 8;
export type Liste = Wettkampfdefinitionsliste | Vereinsmeldeliste | Ergebnisliste; // unterscheidbar über `listenart`
export interface Modelle {
  Wettkampfdefinitionsliste: Wettkampfdefinitionsliste;
  Vereinsmeldeliste: Vereinsmeldeliste;
  Ergebnisliste: Ergebnisliste;
}

export function check(liste: Liste, options: CheckOptions): Diagnostic[];
export function write(liste: Liste, options: WriteOptions): DsvFile;
export interface CheckOptions {
  version: Version;
  language?: 'de' | 'en';
}
export interface WriteOptions extends CheckOptions {
  sequenceNumber?: number;
}

export interface DsvFile {
  readonly name: string;
  readonly text: string;
  readonly diagnostics: Diagnostic[];
  /** Die gepackte Fassung `.DSV8z`. Wirft bei DSV7. */
  pack(): { name: string; bytes: Uint8Array };
}

export class DsvDocument {
  static parse(data: Uint8Array | string): DsvDocument;
  readonly text: string;
  readonly listenart: string | undefined;
  readonly version: string | undefined;
  lines(): Line[];
  elements(): DsvElement[]; // { line, name, fields, comment?, field(name) }
  setField(line: number, field: string, value: string): void;
}

export interface Diagnostic {
  code: DiagnosticCode;
  severity: 'error' | 'warning' | 'info';
  message: string;
  line?: number;
  path?: string;
  element?: string;
  field?: string;
  value?: string;
  expected?: string;
}
export class DsvError extends Error {
  readonly code: DsvErrorCode; // 'invalid-encoding', 'unsupported-version', 'invalid-list', …
  readonly diagnostics: Diagnostic[]; // beim Schreiben gefüllt
}
export function isDsvError(error: unknown): error is DsvError;

// Werttypen: Typ und gleichnamiges Objekt
export type Datum = `${number}-${number}-${number}`;
export type Uhrzeit = `${number}:${number}`;
export type Zeit = number & { readonly __einheit: 'hundertstel' };
export type Betrag = number & { readonly __einheit: 'cent' };
export const Zeit: {
  parse(text: string): Zeit; // '1:02,45', '32,10', '00:01:02,45'; wirft bei Unlesbarem
  fromHundredths(value: number): Zeit;
  format(zeit: Zeit): string; // '1:02,45'
};
export const Betrag: {
  parse(text: string): Betrag;
  fromCents(value: number): Betrag;
  format(betrag: Betrag): string;
};

// Jeder Code-Typ, hier Technik
export type Technik =
  | 'freistil'
  | 'ruecken'
  | 'brust'
  | 'schmetterling'
  | 'lagen'
  | 'sonderform'
  | `unbekannt:${string}`;
export const Technik: {
  code(value: Technik): string;
  label(value: Technik): string;
  fromCode(code: string): Technik;
};

// Helfer; Methoden am Modell gibt es nicht, weil es reine Daten sind
export function gueltigeZeit(
  start: Ergebnisliste.Start | Ergebnisliste.Staffelstart,
): Zeit | undefined;
export function umfasst(klasse: Wertungsklasse, jahrgang: number): boolean | undefined;
export function indexOf(liste: Ergebnisliste): ErgebnisIndex; // wettkampf(), starts(), staffeln(), wertung(), person()
export function meldungZu(
  ausschreibung: Wettkampfdefinitionsliste,
  angaben: Pick<Vereinsmeldeliste, 'erzeuger' | 'verein' | 'ansprechpartner'>,
): Vereinsmeldeliste;
```

Das Modell ist dasselbe wie in Rust, mit `camelCase` und nach drei Regeln:

- `Option<T>` wird `feld?: T | null`. Beim Lesen **fehlt** die Eigenschaft; beim
  Schreiben ist auch `null` erlaubt, weil Datenbanken es liefern.
- Listen sind immer da, notfalls leer.
- Untertypen liegen im Namensraum ihrer Liste, wie in Rust im Modul.

```ts
export interface Vereinsmeldeliste {
  listenart: 'Vereinsmeldeliste';
  erzeuger: Erzeuger;
  // …
  personen: Vereinsmeldeliste.Person[];
}
export namespace Vereinsmeldeliste {
  export interface Person {
    /** Kennung innerhalb dieser Meldung; Staffeln verweisen darauf. */
    id: number;
    /** Nachname, Vorname. */
    name: string;
    /** Sechsstellige DSV-ID; ohne Angabe schreibt die Bibliothek die vorgeschriebene `0`. */
    dsvId?: number | null;
    // …
  }
}
```

`Ergebnisliste.listenart` ist `'Wettkampfergebnisliste'` oder
`'Vereinsergebnisliste'` und übernimmt die Rolle von `art` in Rust.

Die Marken an `Zeit` und `Betrag` sind bewusst benannte Eigenschaften und kein
`unique symbol`: So sind die Typen beider Pakete miteinander verträglich, und der
Browser kann ein Modell verarbeiten, das der Server gelesen hat.

### 9.1 Ausschreibung lesen

```ts
import { readFile } from 'node:fs/promises';
import { read, umfasst, Technik } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

ausschreibung.meldeschluss; // { datum: '2027-01-03', uhrzeit: '18:00' }

// Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
const passend = ausschreibung.wettkaempfe.filter(
  ({ geschlecht, wertungen }) =>
    (geschlecht === 'weiblich' || geschlecht === 'gemischt') &&
    wertungen.some(({ klasse }) => umfasst(klasse, 2012)),
);

for (const { nummer, strecke, technik } of passend) {
  console.log(`${nummer}: ${strecke.meter} m ${Technik.label(technik)}`);
}
```

### 9.2 Vereinsmeldung schreiben

```ts
import { meldungZu, write, Zeit, type Vereinsmeldeliste } from '@schroeer-haren/dsv';

const meldung: Vereinsmeldeliste = {
  ...meldungZu(ausschreibung, {
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    verein: { name: 'SV Musterstadt', kennzahl: 1234, landesverband: 9, nation: 'GER' },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  }),
  personen: [
    {
      id: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'weiblich',
      jahrgang: 2012,
      nationen: [],
      starts: [{ wettkampf: 1, meldezeit: Zeit.parse('32,10') }],
    },
    { id: 2, name: 'Berg, Mia', geschlecht: 'weiblich', jahrgang: 2012, nationen: [], starts: [] },
    { id: 3, name: 'Lang, Ida', geschlecht: 'weiblich', jahrgang: 2013, nationen: [], starts: [] },
    { id: 4, name: 'Kurz, Eva', geschlecht: 'weiblich', jahrgang: 2013, nationen: [], starts: [] },
  ],
  staffeln: [
    {
      id: 1,
      mannschaft: 1,
      klasse: { typ: 'jahrgang', von: 2012, bis: 2013 },
      starts: [
        {
          wettkampf: 12,
          meldezeit: Zeit.parse('2:18,40'),
          besetzung: [1, 2, 3, 4].map((person, i) => ({ platz: i + 1, person })),
        },
      ],
    },
  ],
  kampfrichter: [
    {
      name: 'Meier, Jan',
      gruppe: 'wettkampfrichter',
      geschlecht: 'maennlich',
      einsaetze: [{ abschnitt: 1 }, { abschnitt: 2 }],
    },
  ],
};

const datei = write(meldung, { version: 8 });

datei.name; //   '2027-01-10-Haren-SVMusterstadt-Me.DSV8'
datei.text; //   'FORMAT:Vereinsmeldeliste;8;\r\n…'
datei.pack(); // { name: '….DSV8z', bytes: Uint8Array }
```

### 9.3 Ergebnisse lesen, Bestzeiten entnehmen

```ts
import { gueltigeZeit, indexOf, read, type Zeit } from '@schroeer-haren/dsv';

const { liste } = read(bytes, { expect: 'Ergebnisliste' }); // Protokoll oder Vereinsliste
const index = indexOf(liste);

for (const person of liste.personen.filter((p) => p.verein.kennzahl === 1234)) {
  const bestzeiten = new Map<string, Zeit>();

  for (const start of person.starts) {
    const wettkampf = index.wettkampf(start.wettkampf);
    const zeit = gueltigeZeit(start);
    if (!wettkampf || !zeit) continue;

    const strecke = `${wettkampf.strecke.meter} ${wettkampf.technik}`;
    const bisher = bestzeiten.get(strecke);
    if (!bisher || zeit < bisher) bestzeiten.set(strecke, zeit);
  }
}
```

### 9.4 Fehlerhafte Datei

```ts
try {
  const { liste, diagnostics } = read(bytes, { language: 'de' });
  for (const { line, message } of diagnostics) console.log(line, message);

  switch (liste.listenart) {
    case 'Wettkampfdefinitionsliste':
      return zeigeAusschreibung(liste);
    case 'Vereinsmeldeliste':
      return zeigeMeldung(liste);
    default:
      return zeigeErgebnisse(liste);
  }
} catch (error) {
  if (!isDsvError(error)) throw error;
  return antwort(400, { code: error.code, message: error.message });
}
```

### 9.5 Unverändert zurückschreiben, ein Feld ändern

```ts
const document = DsvDocument.parse(bytes);
document.text; // unverändert, einschließlich BOM, Kommentaren und Zeilenenden

for (const element of document.elements()) {
  if (element.name === 'KAMPFGERICHT' && element.field('vereinDesKampfrichters') === '') {
    document.setField(element.line, 'vereinDesKampfrichters', 'SV Musterstadt');
  }
}
await writeFile('protokoll.dsv7', document.text);
```

### 9.6 Im Browser, hier mit React

```tsx
import { useState } from 'react';
import { init, isDsvError, read, type Liste } from '@schroeer-haren/dsv-web';

export function DateiAuswahl({ onGelesen }: { onGelesen: (liste: Liste) => void }) {
  const [fehler, setFehler] = useState<string>();

  async function lies(datei: File) {
    try {
      await init(); // lädt beim ersten Mal, danach sofort fertig
      onGelesen(read(new Uint8Array(await datei.arrayBuffer()), { language: 'de' }).liste);
    } catch (error) {
      if (!isDsvError(error)) throw error;
      setFehler(error.message);
    }
  }

  return (
    <>
      <input type="file" onChange={(e) => e.target.files?.[0] && lies(e.target.files[0])} />
      {fehler && <p role="alert">{fehler}</p>}
    </>
  );
}
```

Alles nach `init()` ist synchron und gleich wie in Node.js. Ein Aufruf davor wirft
einen `DsvError` mit dem Code `not-initialized`. Werttypen, Klartexte und Helfer
brauchen kein `init`.

### 9.7 Was beim Durchlesen der Beispiele geändert wurde

Die erste Fassung las sich an fünf Stellen schlecht:

| Vorher                                                                          | Jetzt                                             |
| ------------------------------------------------------------------------------- | ------------------------------------------------- |
| `write` liefert Text, `fileName({ … })` verlangt Ort, Datum, Verein noch einmal | Ein Aufruf; der Name entsteht aus dem Modell      |
| Eigene Funktionen zum Entpacken                                                 | `read` erkennt `.DSV8z` am Inhalt                 |
| Grund der Nichtwertung an jeder Platzierung, vor jeder Zeit eine Schleife       | Er steht am Start, `gueltige_zeit()` fragt ihn ab |
| `wettkampf.einzelstrecke` und `wettkampf.anzahl_starter`                        | `wettkampf.strecke`, zeigt sich als „4×50 m“      |
| Wettkämpfe der Ausschreibung von Hand in die Meldung übertragen                 | `Vereinsmeldeliste::zu` und `meldungZu`           |

Eine Unebenheit bleibt bewusst: In TypeScript muss man `nationen: []` und
`starts: []` hinschreiben. Die Alternative wären getrennte Typen für Lesen und
Schreiben, also wieder zwei Darstellungen.

## 10. Hüllen für Node.js und Browser

`dsv-bridge` enthält sieben Funktionen und keine Fachlogik: `read`, `check`,
`write`, `pack`, `document_text`, `document_lines`, `document_set_field`. Jede
nimmt Bytes und JSON-Text und gibt JSON-Text (bei `pack` Bytes) zurück. Die beiden
Hüllen reichen sie nur weiter:

```rust
#[napi(catch_unwind)]                                                 // dsv-node
pub fn read(data: &[u8], options: String) -> String { dsv_bridge::read(data, &options) }

#[wasm_bindgen]                                                       // dsv-wasm
pub fn read(data: &[u8], options: &str) -> String { dsv_bridge::read(data, options) }
```

- **Zustandslos.** `DsvDocument` ist eine TypeScript-Klasse, die den Text hält. Es
  gibt keine nativen Objekte, die freigegeben werden müssten oder an
  Worker-Grenzen scheitern.
- **Fehler** kommen als Teil der JSON-Antwort. Der gemeinsame TypeScript-Code macht
  daraus einen `DsvError`. Ein `panic` wird in Node.js abgefangen und als Code
  `internal` geworfen, der Prozess stirbt nicht; dafür bleibt `panic = "unwind"`
  eingestellt. Im Browser bricht er die WebAssembly-Instanz ab; die Hülle wirft
  denselben Code und legt vor dem nächsten Aufruf eine neue an.
- **Eingaben beim Schreiben** gehen durch `serde`. Unbekannte Eigenschaften und
  falsche Typen ergeben Befunde mit `path`, auch in reinem JavaScript.
- **Typen**: Die von napi-rs und wasm-bindgen erzeugten Deklarationen bleiben
  intern, sie kennen nur Zeichenketten. Öffentlich sind die Typen aus
  Abschnitt 4.2, für beide Pakete aus derselben Quelle.
- **Gleichheit**: Eine Testreihe läuft unverändert gegen beide Pakete.

### 10.1 Node.js

- **ESM und CommonJS**: Der Code liegt einmal als CommonJS vor, der ESM-Einstieg
  reicht dieselben Namen weiter. So gibt es `DsvError` nur einmal. Geprüft mit
  `publint` und `attw`.
- **Synchron.** 1.x braucht für echte Dateien unter 65 ms. Eine asynchrone Fassung
  entsteht erst, wenn eine Messung sie verlangt; `JSON.parse` bliebe ohnehin im
  Hauptthread.
- **Bundler auf dem Server**: Native Module dürfen nicht eingebündelt werden. In
  Next.js gehört `@schroeer-haren/dsv` in `serverExternalPackages`.
- **Nicht unterstützte Systeme** melden sich beim Laden: „@schroeer-haren/dsv 2.0.0
  gibt es nicht für freebsd-x64“, dazu die Liste der acht Ziele und der Hinweis auf
  `@schroeer-haren/dsv-web`, das auch in Node.js ohne native Datei läuft.

### 10.2 Browser: welches WebAssembly?

|                        | `wasm32-wasip1-threads` über napi-rs                                                                                             | **`wasm32-unknown-unknown` mit wasm-bindgen** (gewählt) |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Besondere Kopfzeilen   | **ja**: gemeinsamer Speicher verlangt `Cross-Origin-Opener-Policy: same-origin` und `Cross-Origin-Embedder-Policy: require-corp` | nein                                                    |
| Folge für die Webseite | Eingebettete fremde Inhalte (Karten, Videos, Bilder) müssen mitspielen                                                           | keine                                                   |
| Laufzeit im Browser    | WASI-Nachbildung, emnapi, Worker                                                                                                 | eine kleine JS-Datei                                    |
| Hülle                  | dieselbe wie für Node.js                                                                                                         | eine zweite mit sieben Zeilenpaaren                     |
| Threads                | ja, hier ohne Nutzen                                                                                                             | nein; der Kern braucht keine                            |

napi-rs erzeugt nur die Fassung mit Threads und schreibt, dass Browser ohne
abgeschottete Seite nicht unterstützt sind. Das wäre genau die besondere
Server-Einstellung, die es nicht geben soll. Weil die Übergabe aus JSON-Text
besteht, kostet die zweite Hülle fast nichts.

**Eigenes Paket.** Wer nur Node.js nutzt, lädt kein WebAssembly mit; wer nur den
Browser bedient, keine nativen Dateien. Ein gemeinsames Paket mit
`browser`-Bedingung würde beides jedem aufladen. Der Preis ist ein anderer
Paketname im Import.

**Laden ohne Einstellungen am Bundler.** Der übliche Weg über
`new URL('./dsv.wasm', import.meta.url)` scheitert im Entwicklungsmodus von Vite,
weil das Vorbündeln den Pfad verschiebt; Nutzer müssten das Paket ausnehmen.
Deshalb liegt das WebAssembly als Base64 in einer eigenen JS-Datei, die `init()`
mit `import()` nachlädt. Das funktioniert überall, wo dynamische Importe
funktionieren, und belastet den ersten Seitenaufbau nicht. Wer die `.wasm`-Datei
selbst ausliefern will, gibt sie an:

```ts
export function init(source?: string | URL | Response | BufferSource): Promise<void>;
```

Sie liegt dafür unter `@schroeer-haren/dsv-web/dsv.wasm` bei.

**Größe.** Geschätzt 150 bis 250 KB komprimiert übertragen, einmalig und erst bei
Bedarf. Grenze: **300 KB (gzip)** für alles, was `init()` lädt, und 20 KB für den
Teil davor. Die CI bricht darüber ab. Gebaut wird mit Größenoptimierung und
`wasm-opt`.

**Voraussetzungen.** Aktuelle Fassungen von Chrome, Edge, Firefox und Safari. Der
Import ist auch beim Rendern auf dem Server unschädlich, solange `init()` erst im
Browser läuft. Seiten mit strenger Content-Security-Policy brauchen
`'wasm-unsafe-eval'` in `script-src`; das verlangt der Browser für jedes
WebAssembly.

**Prüfung.** Die gemeinsame Testreihe läuft mit Playwright in Chromium, Firefox und
WebKit. `examples/react` (Vite) wird aus dem gepackten Paket gebaut, im Entwicklungs-
wie im fertigen Stand geöffnet und liest eine Datei ein, ausgeliefert von einem
Server **ohne** COOP und COEP. Dazu ein Next.js-Projekt, das baut und dieselbe
Komponente zeigt.

## 11. Plattformen und Veröffentlichung

### 11.1 Acht Ziele auf normalen GitHub-Runnern

| Ziel                         | Bauen auf                              | Laden und testen auf                   |
| ---------------------------- | -------------------------------------- | -------------------------------------- |
| `x86_64-pc-windows-msvc`     | `windows-latest`                       | ebenda                                 |
| `aarch64-pc-windows-msvc`    | `windows-11-arm`                       | ebenda                                 |
| `x86_64-apple-darwin`        | `macos-15-intel`                       | ebenda                                 |
| `aarch64-apple-darwin`       | `macos-15`                             | ebenda                                 |
| `x86_64-unknown-linux-gnu`   | `ubuntu-24.04`, `--use-napi-cross`     | ebenda und in Debian mit älterer glibc |
| `aarch64-unknown-linux-gnu`  | `ubuntu-24.04-arm`, `--use-napi-cross` | ebenda und in Debian mit älterer glibc |
| `x86_64-unknown-linux-musl`  | `ubuntu-24.04`, `--cross-compile`      | dort per `docker run node:22-alpine`   |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm`, `--cross-compile`  | dort per `docker run node:22-alpine`   |

- **glibc**: `--use-napi-cross` baut gegen 2.17. Zugesagt wird 2.28, die
  Untergrenze der offiziellen Node-22-Pakete; ein Schritt liest die verlangten
  Symbolversionen aus.
- **Node.js ab 22.12**: 20 ist seit dem 30.04.2026 ohne Pflege, 22 läuft bis
  30.04.2027, 24 bis 30.04.2028. Gebaut wird gegen Node-API 8, getestet mit 22, 24
  und 26. Eine Anhebung nach dem Ende einer Node-Version ist eine Minor-Version und
  steht im Changelog.
- **Rust ab 1.88**: Das verlangt napi-rs 3.18; der Kern käme mit weniger aus, eine
  gemeinsame Zahl ist einfacher. Angehoben wird nur in Minor-Versionen und nur auf
  Fassungen, die älter als sechs Monate sind.
- Pull Requests bauen und testen Linux x64, macOS arm64, Windows x64 und den
  Browser mit Chromium. Alles Übrige läuft vor jedem Release und wöchentlich.

### 11.2 Was npm für neue Pakete verlangt

Stand der npm-Dokumentation vom 22.12.2026:

1. **Ein Paket muss existieren, bevor Trusted Publishing eingerichtet werden kann.**
   Die Doku zu `npm trust` nennt das als Voraussetzung.
2. Eine neue Verknüpfung **verfällt nach zwei Tagen**, wenn bis dahin keine
   Veröffentlichung darüber gelungen ist.
3. `npm trust` (ab npm 11.15, zweiter Faktor am Konto Pflicht) richtet
   Verknüpfungen auf der Kommandozeile ein. Nach der ersten Bestätigung lassen sich
   weitere Aufrufe fünf Minuten lang ohne erneute Bestätigung ausführen; Schleifen
   sind ausdrücklich vorgesehen.
4. `npm stage publish` kann ein neues Paket anlegen; npm veröffentlicht dann einen
   Platzhalter `0.0.0-stage`. Das erspart die Anmeldung von Hand nicht, weil einem
   neuen Paket die Verknüpfung noch fehlt (gefolgert aus 1., nicht wörtlich
   dokumentiert).

### 11.3 Native Dateien: ein Paket oder neun?

|                       | **Ein Paket mit acht Binärdateien** (gewählt)                | Hauptpaket und acht Plattformpakete                                                         |
| --------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------- |
| Von Hand einzurichten | **nichts**: Paket und Verknüpfung mit `release.yml` bestehen | acht Pakete anlegen, acht Verknüpfungen, erste Veröffentlichung binnen zwei Tagen           |
| Veröffentlichung      | ein Schritt, ganz oder gar nicht                             | neun Schritte; bricht einer ab, ist die Version halb da                                     |
| Installation          | nichts Besonderes                                            | hängt an optionalen Abhängigkeiten; npm verliert sie bisweilen aus Lockfiles (npm/cli#4828) |
| Installierte Größe    | alle acht Dateien, **geschätzt** 5 bis 8 MB                  | eine Datei, geschätzt unter 1 MB                                                            |

Große Projekte teilen auf, weil ihre Binärdateien zweistellige Megabyte messen.
Diese Bibliothek ist ein kleiner Parser für Server und Kommandozeile; wenige
Megabyte wiegen acht zusätzliche Pakete nicht auf. Die Forderung aus #15, dass
niemand eine Version ohne ihre Binärdatei installiert, ist so von selbst erfüllt.

**Grenze:** Misst das gepackte Paket in Paket 1 mehr als 5 MB, wird aufgeteilt. Der
Wechsel ist auch später möglich, ohne dass Nutzer etwas ändern: Der von napi-rs
erzeugte Lader sucht erst die Datei neben sich, dann das Plattformpaket.

### 11.4 Was einmalig von Hand nötig ist

Nur für das **neue Paket `@schroeer-haren/dsv-web`**, vom Inhaber des npm-Kontos mit
eingeschaltetem zweiten Faktor, kurz vor der ersten Vorversion:

```bash
npm login
npm publish ./platzhalter/dsv-web --access public --tag platzhalter
npm trust github @schroeer-haren/dsv-web --file release.yml --repo schroeer-haren/dsv --allow-publish
```

Danach muss innerhalb von zwei Tagen eine Vorversion über GitHub Actions
erscheinen. Den Platzhalter (leeres Paket mit README) erzeugt ein `xtask`. Bei
`@schroeer-haren/dsv` ist nur nachzusehen, dass die bestehende Verknüpfung
`npm publish` erlaubt; das Release 1.1.0 lief darüber.

Müsste nach 11.3 doch aufgeteilt werden, laufen dieselben zwei Befehle in einer
Schleife über acht weitere Namen: ein Skript statt acht Rundgänge auf npmjs.com.

### 11.5 Ablauf eines Releases

1. Ein Pull Request setzt die Version in `Cargo.toml` und `package.json` und
   schreibt das Changelog.
2. Ein GitHub-Release mit Tag `vX.Y.Z` startet `release.yml`. Der Dateiname bleibt,
   weil die Verknüpfung bei npm an ihm hängt.
3. Tag und Versionen vergleichen, alle Prüfungen des Kerns.
4. Acht Ziele und das WebAssembly bauen, je Paket **ein** Tarball.
5. Genau diese Tarballs installieren, laden und testen: auf allen acht Systemen und
   in drei Browsern.
6. Erst wenn alles grün ist, beide über OIDC mit Provenance veröffentlichen,
   Vorversionen mit `--tag beta`. Bricht es zwischen beiden ab, lässt sich der
   Schritt wiederholen; er überspringt, was schon da ist.

## 12. Nachweis: Gleichheit, Norm, Robustheit, Leistung

**Gleichheit mit 1.1.0.** `cargo xtask compare` liest jede Datei aus `fixtures/`
und zusätzlich aus dem Schema erzeugte Dateien mit beiden Fassungen. Beide Seiten
schreiben eine neutrale JSON-Form, verglichen wird Wert für Wert:

- `Document`: dieselben Bytes, dieselben Felder je Zeile.
- Modell: jeder Wert des alten Graphen, über eine Zuordnungstabelle.
- Befunde: Code, Stufe, Zeile, über dieselbe Tabelle.
- Schreiben: `buildVereinsmeldeliste` und `write` liefern für dieselbe Meldung
  dieselben Bytes; für die übrigen Listen dieselben Werte nach erneutem Lesen.

Gewollte Abweichungen stehen einzeln in `docs/migration-2.md` und als Liste im
Vergleich. Jede nicht gelistete ist ein Fehler. Heute bekannt: Bezugsprüfungen auch
beim Lesen, zwei Personen bei widersprüchlicher Kennung, DSV6 und fehlendes `FORMAT`
als Fehler statt als Befund `fatal`, umbenannte Codes, Zeilenende immer CRLF.

**Übereinstimmung mit der Norm.** Der Vergleich mit 1.1.0 fände einen Lesefehler
nicht, den beide teilen. Deshalb zum Schluss eine eigene Prüfung gegen DSV7 und
DSV8:

- Jemand, der das Schema nicht geschrieben hat, stellt aus beiden Normen je Element
  Reihenfolge, Datentyp, Pflicht, Vorkommen, Werte und Unterlassungswerte zusammen;
  ein Skript vergleicht das mit `schema/`. Die Normtexte bleiben lokal.
- Je Regel der Norm eine Zeile in `docs/conformance.md`: Seite, Regel in eigenen
  Worten, Test, Ergebnis. Bewusste Abweichungen stehen mit Grund dabei.
- Die Beispieldateien der Norm werden lokal gelesen; jeder Befund muss auf einen
  ihrer bekannten Tippfehler zurückgehen.
- Je Listenart und Version eine vollständige Datei, die jedes Feld und jeden Code
  benutzt.

Offen bleibt, was kein Test zeigt: Es gibt weder eine echte DSV8-Datei noch eine
echte Vereinsergebnisliste im Bestand. Eine geschriebene DSV8-Meldung sollte vor
2.0.0 in einem fremden Programm eingelesen werden.

**Robustheit.** `cargo fuzz` mit vier Zielen: `Document` (dieselben Bytes heraus),
`read` (kein Absturz, begrenzter Speicher), ZIP, `write` (was geschrieben wird,
liest sich ohne `error` und mit gleichem Modell). Startbestand sind die Fixtures.
Zehn Minuten je Ziel in der Woche, eine Minute im Pull Request. Dazu
Eigenschaftstests mit `proptest`. Ungeprüfte Indexzugriffe und `unwrap` verbietet
Clippy im Kern.

**Leistung.** Gemessen werden Zeit und Speicher an der größten echten Datei und an
50 MB, jeweils Kern allein, Hülle ohne `JSON.parse` und ganzer Aufruf, in Node.js
und im Browser, gegen 1.1.0. Zugesagt wird nur: Der ganze Aufruf in Node.js ist bei
echten Dateien nicht langsamer als 1.x. Eine Zahl kommt erst nach der Messung in die
README.

## 13. Umsetzung in neun Paketen

```
P1 ─┬─ P2 ─┬─ P4 ─┬─ P5 ─┬─ P7 ── P8 ── P9
    └─ P3 ─┘      └─ P6 ─┘
```

Parallel laufen P2 mit P3 und P5 mit P6. P7 kann beginnen, sobald P5 oder P6 ein
Modell liefert.

| Paket                               | Inhalt                                                                                                                              | Fertig, wenn                                                                                                                                                                                  |
| ----------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **P1 Grundgerüst und Probe**        | Zweig `1.x`, Workspace, CI, Umzug der Fixtures; Probe: eine Ergebnisliste grob durch napi, als JSON und als Objekte, und durch wasm | CI grün auf drei Systemen; Git-Einbindung ohne Node.js baut; Größen und Übergabekosten gemessen; Entscheidungen 2.3, 10.2 und 11.3 bestätigt oder geändert                                    |
| **P2 Schema und Generator**         | Export aus 1.1.0 nach TOML, Generator, Codes, Formatreferenz                                                                        | Schema stimmt Feld für Feld mit 1.1.0 überein; erneutes Generieren ändert nichts                                                                                                              |
| **P3 Dokument und Werttypen**       | Lexer, `Document`, `set_field`, `Zeit`, `Datum`, `Uhrzeit`, `Betrag`                                                                | Alle Fixtures bytegleich; `set_field` ändert nur sein Feld; eine Stunde Fuzzing ohne Fund                                                                                                     |
| **P4 Zeilen und Befunde**           | Erzeugte Zeilentypen, Feldprüfungen, Codes, Texte de/en                                                                             | Befunde aus Feld- und Elementregeln stimmen über alle Fixtures mit 1.1.0 überein                                                                                                              |
| **P5 Vereinsmeldeliste**            | Modell, Lesen, Schreiben, Bezugsregeln, Dateiname, ZIP                                                                              | Testfälle zu `build…`, `check…`, Dateiname und ZIP übertragen; Bytes gleich `buildVereinsmeldeliste`; Beispiel 8.2 läuft                                                                      |
| **P6 Ausschreibung und Ergebnisse** | Beide Modelle, Lesen, Schreiben, `index()`, Helfer                                                                                  | Werte aller echten DSV7-Dateien beider Arten gleich 1.1.0; dieselben Ergebnisse als Vereins- und als Wettkampfliste geschrieben ergeben gelesen dasselbe Modell; Beispiele 8.1 und 8.3 laufen |
| **P7 Node.js und Vorversion**       | Brücke, native Hülle, Typen, Fehler, ESM und CommonJS, volle Matrix, `release.yml`, Migration                                       | Beispiele aus Abschnitt 9 laufen als Tests; jedes Feld trägt Doku; `compare` ohne ungelistete Abweichung; Tarball besteht auf allen acht Systemen; `2.0.0-beta.1` veröffentlicht              |
| **P8 Browser**                      | wasm-Hülle, `init`, Paket `dsv-web`, React-Beispiel, Next.js-Prüfung                                                                | Gemeinsame Testreihe grün in drei Browsern ohne COOP/COEP; React-Beispiel läuft ohne Bundler-Einstellungen; Größengrenzen eingehalten; Vorversion veröffentlicht                              |
| **P9 Abnahme und 2.0.0**            | Normprüfung aus Abschnitt 12, langes Fuzzing, Umstellung von SwimDesk auf die Vorversion                                            | `docs/conformance.md` vollständig; dessen Dateien gleichen denen aus 1.1.0; keine offenen Fehler; 2.0.0 als `latest`                                                                          |

Die übertragenen Tests aus 1.x stehen in einer Liste (Datei, Fall, neuer Ort oder
Grund des Wegfalls), die mit P5 bis P7 abgearbeitet wird.

## 14. Risiken

| Risiko                                                                                                      | Umgang                                                                                                                |
| ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| **Kein Tempogewinn für bestehende Nutzer.** 1.x ist schnell genug; 2.0 bringt Umstellung und native Dateien | Der Gewinn ist die Rust-Bibliothek und die bessere Schnittstelle. So auch in der README sagen, kein Tempo versprechen |
| **DSV8 ohne echte Dateien.** DSV7 ist nur bis 31.12.2026 zulässig                                           | Die ersten echten DSV8-Dateien ab Januar anonymisiert aufnehmen, vor 2.0.0                                            |
| **Das gemeinsame Ergebnismodell** ruht für die Vereinsliste allein auf der Norm                             | P6 prüft beide Wege gegeneinander; scheitert das, trennen sich die Typen vor der ersten Vorversion                    |
| **Zwei Hüllen, drei Browser, acht Ziele** sind mehr Bau- und Prüfaufwand als ein TypeScript-Paket           | Keine Logik in den Hüllen, eine gemeinsame Testreihe, volle Matrix nur vor Releases und wöchentlich                   |
| **Native Module in fremden Umgebungen** (Bundler, Container, gehärtete Systeme)                             | Klare Meldung beim Laden, Hinweise in der README, Vorversion bei SwimDesk im echten Container                         |
| **Größe und Übergabekosten** sind geschätzt                                                                 | Beides misst P1, bevor darauf gebaut wird                                                                             |
| **`ts-rs` bildet etwas nicht ab** (Marken, Namensräume, `null`)                                             | Probe in P1; Ersatz ist ein eigener Schritt in `xtask`                                                                |

## 15. Abweichungen von Issue #15

Zur Kenntnis des Eigentümers, begründet im genannten Abschnitt:

- **Ein npm-Paket für alle nativen Dateien** statt optionaler Plattformpakete,
  solange es klein genug ist (11.3).
- **WebAssembly ohne Threads** statt `wasm32-wasip1-threads`, als eigenes Paket und
  nicht als automatischer Rückfall (10.2).
- **`preservingDefects` wird keine Option**, sondern durch das Ändern im `Document`
  ersetzt (5).
- **Drei Modelle statt vier** (2.2).
- **Crate `dsv-schwimmen` mit Bibliotheksname `dsv`**, Einbindung über Git;
  crates.io vielleicht später (3.2).
- **Zusätzlicher Crate `dsv-bridge`**, damit beide Hüllen denselben Code benutzen (3).
