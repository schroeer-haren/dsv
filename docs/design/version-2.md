# Entwurf: Version 2.0

Aufbau und Schnittstelle der DSV-Bibliothek als Rust-Kern mit dünnen Hüllen für
Node.js und den Browser. Entwurf zu #15, Stand 22.12.2026, **festgelegt** nach einer
unabhängigen Durchsicht und durch Paket 1 geprüft: Die beiden Ergebnislisten laufen vom
Lesen bis zum TypeScript-Typ und zurück, die Messwerte stehen in Abschnitt 13.1. Wo eine
Zahl geschätzt ist, steht das dabei.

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

| Frage            | Entscheidung                                                                                                                    |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Kern             | Ein Crate, reines Rust, `no_std` mit `alloc`, `#![forbid(unsafe_code)]`                                                         |
| Schema           | Tabellen im Kern über `macro_rules!`. Paket 1 hat sie gegen TOML mit Generator verglichen                                       |
| Ebenen           | Das Modell für den Inhalt, `Document` für die Datei. Zwei getrennte Einstiege, keiner hängt am anderen                          |
| Datenverlust     | Was beim Lesen nicht ins Modell passt, steht **im Modell** unter `losses`. Solange dort etwas steht, verweigert `write`         |
| Modell           | Drei statt vier: Die beiden Ergebnislisten teilen sich `Ergebnisliste`                                                          |
| Bezüge           | Besitz ist geschachtelt, Bezug ist eine Nummer. Keine Zeiger, keine Zyklen                                                      |
| Lesen            | `read` liefert Modell und Befunde; ein Fehler entsteht nur, wenn nichts Verwertbares da ist                                     |
| Schreiben        | `write` prüft vollständig und liefert Dateiname, Text und auf Wunsch das ZIP                                                    |
| DSV7 und DSV8    | `convert` wandelt um und nennt jede Änderung; `write` ändert nie still eine Bedeutung                                           |
| Übergabe nach JS | Ein JSON-Text je Aufruf, reine Funktionen, keine nativen Klassen                                                                |
| Node.js          | `@schroeer-haren/dsv` mit allen acht Binärdateien, höchstens 8 MB gepackt und 16 MB entpackt                                    |
| Browser          | Dasselbe Paket: Bundler bekommen WebAssembly **ohne Threads** (`wasm32-unknown-unknown`), gleiche Schnittstelle, Teil von 2.0.0 |
| Rust-Nutzer      | Git-Abhängigkeit mit Tag; crates.io vorerst nicht, der Crate ist aber dafür vorbereitet                                         |
| Mindestversionen | Rust 1.88, Node.js 22.12                                                                                                        |
| 1.x              | Bleibt auf `main`, bis die erste Vorversion steht; 2.0 entsteht auf dem Zweig `v2`                                              |

## 2. Drei Weichenstellungen mit Alternativen

### 2.1 Woraus entsteht das Formatwissen?

| Weg                                                    | Dafür                                                                                        | Dagegen                                                                                           |
| ------------------------------------------------------ | -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| **A. Tabelle über `macro_rules!` im Kern** (bevorzugt) | Eine Stelle, reines Rust, kein erzeugter Rust-Code im Repo, kein Generatorlauf vor dem Bauen | Fehlermeldungen in Makros sind gröber; das Makro selbst ist schwerer zu lesen als seine Anwendung |
| **B. TOML mit Generator** (Rückfallweg)                | Neben der Norm lesbar, sprachneutral                                                         | Ein Generator ist zu pflegen (Grenze: 600 Zeilen); erzeugter Code liegt im Repo                   |
| C. Derive-Makro an den Rust-Strukturen                 | Sprung zur Definition im Editor                                                              | Zweiter Crate mit eigenen Abhängigkeiten                                                          |
| D. Reine Laufzeittabellen                              | Kein Makro, kein Generator                                                                   | Kein Typ je Element: Ein vergessenes Feld fällt erst im Test auf                                  |

A und B leisten dasselbe: Tabelle **und** Zeilentyp aus einer Quelle, damit der
Compiler jede Stelle nennt, die ein neues Feld berührt (Abschnitt 4.3). A kommt
mit weniger Teilen aus. Paket 1 setzt `ABSCHNITT` und `PNERGEBNIS` auf beide Arten
um. A gewinnt, wenn

- ein Tippfehler in der Tabelle eine Meldung **mit der richtigen Zeile** ergibt,
- das Makro unter 200 Zeilen bleibt und
- der Editor Felder der Zeilentypen vorschlägt.

Verfehlt A einen dieser Punkte, wird es B. In beiden Fällen schreibt ein einmaliges
Skript das geprüfte Schema aus 1.2.0 um; **niemand tippt die Felder ab**.

**Ergebnis aus Paket 1: Es bleibt bei A.** Drei Punkte haben sich dabei geändert:

- Das Makro deutet die Angaben nicht selbst, sondern ruft Methoden auf: `required` wird zu
  `.required()`. In der ersten Fassung zeigte ein vertipptes `requird` auf das Makro; jetzt
  zeigen alle acht erprobten Tippfehler in die Tabelle, ein fehlendes Semikolon auf die
  Zeile danach und alle übrigen auf ihre eigene.
- `elements!` hat 74 Zeilen, `codes!` mit JSON, TypeScript und Doku 121. Zusammen bleiben sie
  unter der Grenze von 200. Mit Paket 2 sind es 216: `elements!` 53, `rows!` 24, `codes!` 139;
  dazu kamen die geteilten Zeilentypen und Codes, deren Bedeutung an der Version hängt.
- Der Generator für TOML wäre mit 118 Zeilen ebenfalls klein. Einen vertippten Datentyp
  bemerkt er aber nicht; der Fehler erscheint erst im erzeugten Code.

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

Ganz deckungsgleich sind die Dateien nicht; Abschnitt 6.6 zählt jeden Unterschied
auf. Er ist klein genug: Ein Feld gibt es nur in einer der beiden, und beim Wechsel
der Art meldet `write` jede Angabe, für die in der Zieldatei kein Platz ist.

### 2.3 Wie kommen große Listen nach JavaScript?

| Weg                                                           | Dafür                                                                                                                | Dagegen                                                                                     |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| A. `#[napi(object)]`, Feld für Feld                           | Üblicher Weg, Typen entstehen mit                                                                                    | Viele Aufrufe über die Grenze; jede Struktur doppelt; für den Browser alles ein zweites Mal |
| B. Native Klassen mit Gettern                                 | Übergabe erst bei Bedarf                                                                                             | Nicht serialisierbar, nicht an Worker übergebbar; im Browser von Hand freizugeben           |
| **C. Ein JSON-Text, `JSON.parse` auf der JS-Seite** (gewählt) | Eine Übergabe je Datei; normale Objekte; **derselbe Code für Node.js und Browser**; die Hüllen kennen keine Struktur | Der Text wird zweimal angefasst; nur JSON-Werte (kein `Date`, kein `Map`)                   |

Die napi-rs-Doku nennt die Umwandlung zwischen `Array` und `Vec<T>` ausdrücklich
teuer, und so ist es: **C ist auch schneller als A**, und A braucht für die Ergebnisliste
500 Zeilen, die jede Struktur ein zweites Mal beschreiben (Messung in Abschnitt 13.1). Die
öffentliche Schnittstelle hängt nicht daran.

## 3. Aufbau des Repositorys

```
crates/
  dsv/                      der Kern, eine vollständige Rust-Bibliothek
    src/
      lib.rs                öffentliche Schnittstelle, sonst nichts
      document/             verlustfreie Ebene: Zeilen, Felder, Ändern
      schema/               einzige Quelle des Formatwissens: codes.rs und eine Datei je Listenart
      value/                Datum, Uhrzeit, Zeit, Betrag, Wertungsklasse
      model/                fachliches Modell je Liste
      format/               Übersetzung Zeilen ↔ Modell je Liste
      check/                Regeln über mehrere Felder und Zeilen
      diagnostic/           Befunde, Codes, Texte (de, en)
      file/                 Dateiname, ZIP
    examples/               die Beispiele aus Abschnitt 8, lauffähig
    tests/
  dsv-bridge/               JSON hinein, JSON heraus; für beide Hüllen
  dsv-node/                 napi-rs-Hülle
  dsv-wasm/                 wasm-bindgen-Hülle
  xtask/                    TypeScript-Typen und Formatreferenz erzeugen, Vergleich mit 1.2.0, Adapter für das Prüfprogramm
npm/
  shared/                   gemeinsamer TypeScript-Code: Schnittstelle, Werttypen, Fehler; generated/
  dsv/                      Paket @schroeer-haren/dsv: native/ für Node.js, web/ für den Browser
examples/react/             kleines Beispiel mit Vite, wird in der CI geprüft
fixtures/                   real/ und synth/, gemeinsam für alle Sprachen
probes/                     Messungen und Proben am fertigen Paket: Dauer, Chromium, Next.js im Container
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

Je Listenart gibt es eine Datei oder einen Ordner gleichen Namens in `schema/`, `model/`,
`format/` und `check/`. Dazwischen liegen drei feste Stellen: `FieldType` (wie ein Datentyp
gelesen und geschrieben wird), der Zeilentyp aus `elements!` und `Report` (sammelt Befunde,
Verluste und die Stelle jeder Zeile im Modell).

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
Bibliothek wie in 1.2.0 selbst.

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

**Schlank bleibt die Abhängigkeit** so: Der Kern hat kein `build.rs` und braucht
keinen Generatorlauf, und kein Pfad führt vom Kern zu den Hüllen, `npm/` oder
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

- 2.0 entstand auf dem Zweig `v2`. Kurz vor 2.0.0 geht `v2` mit einem gewöhnlichen Merge nach
  `main`. `v2` bleibt stehen, neue Arbeit geht nach `main`.
- **1.x** lebt auf dem Zweig `1.x` weiter, abgezweigt vom letzten Stand davor. Er bekommt nur Fehler-
  und Sicherheitskorrekturen.
- `release.yml` heißt auf allen Zweigen gleich, weil die Verknüpfung bei npm am Dateinamen hängt. Ein
  Release benutzt die Fassung aus dem Commit seines Tags.
- **Vergleichsmaßstab ist das veröffentlichte Paket**, als Entwicklungsabhängigkeit
  `"dsv-1": "npm:@schroeer-haren/dsv@1.2.0"`. Es kann nicht versehentlich
  mitgeändert werden.
- npm-Marken: Vorversionen erscheinen unter `next`, fertige Versionen von 2.x unter `latest`,
  Korrekturen an 1.x unter `latest-1`. `v1` oder `1.x` lehnt npm als Marke ab, weil es
  Versionsbereiche sind. `npm install @schroeer-haren/dsv@1` findet 1.x auch ohne Marke.
- 1.x endet sechs Monate nach 2.0.0, frühestens wenn SwimDesk umgestellt ist.

### 3.4 Stabilitätsregeln

Sie gelten ab 2.0.0 für Rust, TypeScript und gespeichertes JSON.

| Änderung                                                                                 | Fassung                                                                                                                              |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Neuer Code, neuer Befundcode, neue Formatversion, neues freiwilliges Feld, neue Funktion | Minor                                                                                                                                |
| Neue Prüfregel                                                                           | Minor, zuerst als **Warnung**. Zum Fehler wird sie erst in der nächsten Hauptversion, außer die geschriebene Datei wäre nicht lesbar |
| Anderer Wortlaut einer Meldung oder eines Klartexts                                      | Patch                                                                                                                                |
| Anhebung der Mindestversion von Rust oder Node.js                                        | Minor, mit Hinweis im Changelog                                                                                                      |
| Umbenennen, Entfernen, freiwilliges Feld wird Pflicht, andere Bedeutung                  | Major                                                                                                                                |

- **Aufzählungen sind offen.** Wer über Codes, Versionen oder Befundcodes
  unterscheidet, braucht einen Zweig für alles Übrige. In Rust erzwingt das
  `#[non_exhaustive]`; in TypeScript steht es in der Doku, und
  `unbekannt:…` macht es für Codes sichtbar.
- **Gespeichertes JSON** (das Modell, wie `read` es liefert) lässt sich mit jeder
  späteren 2.x-Fassung schreiben. Umgekehrt gilt das nicht: Eine ältere Fassung
  weist Felder ab, die sie nicht kennt.
- **`unbekannt:XY` heilt von selbst.** Beim Einlesen von JSON wird ein solcher Wert
  auf seinen Namen gebracht, sobald die Bibliothek den Code kennt. Wer Modelle über
  Jahre speichert, muss nichts nachziehen.

## 4. Schema

### 4.1 Form

```rust
// schema/ergebnisliste.rs (Auszug)
elements! {
    /// Ein Wettkampfabschnitt.
    "ABSCHNITT" as AbschnittRow, spec "S. 40" {
        /// Nummer des Abschnitts, maximal zweistellig.
        abschnittsnr: "abschnittsnr" => u8, required, range(0..=99);
        /// Datum, an dem der Abschnitt stattfindet.
        abschnittsdatum: "abschnittsdatum" => Datum, required;
        /// Uhrzeit, zu der der Abschnitt beginnt.
        anfangszeit: "anfangszeit" => Uhrzeit, required;
        /// J, wenn die Zeit relativ zum Ende des Vorabschnitts zu verstehen ist.
        relative_angabe: "relativeAngabe" => JaNein, default("N");
    }
}

// Welche Elemente eine Listenart hat und wie oft, steht getrennt davon:
pub(crate) static VEREINSERGEBNISLISTE: ListDef = ListDef {
    listenart: Listenart::Vereinsergebnisliste,
    elements: &[
        Occurrence::many::<AbschnittRow>(1),
        Occurrence::once::<VereinRow>(),
        // …
    ],
};
```

```rust
// schema/codes.rs (Auszug): Code, Name, Name in JSON, Klartext
codes! {
    /// Schwimmart.
    Technik {
        "F" => Freistil, "freistil", "Freistil";
        "R" => Ruecken, "ruecken", "Rücken";
        "S" => Schmetterling, "schmetterling", "Schmetterling";
    }
    /// Aufgabe im Kampfgericht.
    Kampfrichterposition {
        "SP" => Sprecher, "sprecher", "Sprecher*in";
        tolerated "SPR" => Sprecher;      // kommt in echten Dateien vor
    }
}
```

**Vorkommen stehen bei der Liste, nicht am Element.** Von 20 Elementen der beiden
Ergebnislisten sind 14 Feld für Feld gleich. Sie stehen einmal da und lassen sich mit
einem Stück Code übersetzen. Wo sich Listen in einem Code unterscheiden, sagt es das Feld:
`Geschlecht[Maennlich, Weiblich, Divers.only_in(Wettkampfergebnisliste), Divers.since(Dsv8)]`.

**Gemeinsame Elemente stehen einmal in `schema/common.rs`.** `rows!` nennt je Liste ihre
Zeilentypen und macht daraus eine Aufzählung; ein Test vergleicht sie mit der `ListDef`. Ein
Element, das es erst ab DSV8 gibt, sagt das dort: `Occurrence::at_most_once::<LastschriftRow>()
.since(Dsv8)`.

**Ein Code mit zwei Bedeutungen steht zweimal da**, zuerst mit `since`: `Meldegeldpauschale` heißt
ab DSV8 `PauschaleJeVerein`, davor `PauschaleJeMeldung`. Der Schreiber prüft deshalb den Wert
und nicht nur seinen Text.

**Nur Schlüssel mit heutigem Bedarf.** Es gibt `required`, `default`, `range`, `since`, `none`
und `any_case` (nur beim Meldegeldtyp), `format` für eine Form über den Datentyp hinaus (etwa
`format(Nation)`, `format(DsvId)`), dazu an Codes `since`, `only_in`, `tolerated` und `gap`
(heute `tolerated` und `specGap`). `none("0")` nennt die Schreibweise für „keine Angabe“, etwa bei DSV-ID, Platz und
Endzeit; daraus folgt auch, welches leere Pflichtfeld ein Verlust ist (Abschnitt 5.1). Ein Test
verlangt für jedes Feld, das eine Null annimmt, eine Entscheidung. Ein
`until`, ein nach Versionen aufgeschlüsseltes `required` oder eine
Sprache für Bezüge gibt es nicht: Beide Normen brauchen sie nicht. Bezüge sind
Regeln und stehen in `check/`. Ein DSV9, das Felder entfernt, bekommt den Schlüssel
dann.

Seitenzahlen ersetzen die heutigen Zeilenverweise auf eine private Textfassung.
Erklärende Texte sind eigene Formulierungen, keine Abschrift der Norm.

### 4.2 Was daraus entsteht

| Aus dem Schema, beim Übersetzen                    | Von Hand geschrieben                             |
| -------------------------------------------------- | ------------------------------------------------ |
| Tabellen für Feldzahl, Pflicht, Bereich, Vorkommen | Das fachliche Modell mit seinen Doku-Kommentaren |
| Zeilentypen samt Lesen und Schreiben eines Felds   | Übersetzung Zeilen ↔ Modell (`format/`)          |
| Code-Aufzählungen mit Klartext                     | Regeln über mehrere Felder (`check/`), Werttypen |

Den Namen in JSON nennt die Tabelle ausdrücklich, statt ihn aus dem Rust-Namen abzuleiten:
Er ist Teil der Schnittstelle und soll sich nicht mit einer Umbenennung ändern.

`cargo xtask generate` erzeugt nur, was nicht Rust ist: die TypeScript-Typen und die
Formatreferenz `docs/format/*.md`. Die Modelltypen kommen **aus den
Rust-Strukturen** (`ts-rs`, nur beim Generieren aktiv), samt Doku-Kommentar an jedem
Feld; die Codes aus der Tabelle. Damit hat jede Aussage genau eine Quelle: das Format
im Schema, die Bedeutung im Modell. Eine CI-Prüfung generiert neu und verlangt, dass
sich nichts ändert.

### 4.3 Der Compiler als Wächter

Jede Zeile wird zu einer internen Struktur, und die Übersetzung zerlegt sie
**ohne `..`**:

```rust
let EinsatzRow { nummer_kampfrichter, abschnittsnummer, einsatzwunsch } = row;
```

Kommt ein Feld hinzu, übersetzt diese Zeile nicht mehr. Kein Feld geht so still
verloren wie Meldeschluss und Meldegeld in 1.0. Jedes Feld ist ein `Cell<T>` und
unterscheidet leer, gültig und unlesbar (mit Rohtext).

### 4.4 Was ein DSV9 kostet

| Änderung in der Norm                   | Arbeit                                                                                           |
| -------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Neuer Code (wie die Kicks in DSV8)     | Eine Zeile in der Tabelle, TypeScript neu erzeugen                                               |
| Neues Feld                             | Eine Zeile im Schema, ein `Option`-Feld im Modell, die vom Compiler genannten Stellen            |
| Neues Element                          | Ein Abschnitt im Schema, ein Modelltyp, Übersetzung in beide Richtungen                          |
| Feld entfällt                          | Ein neuer Schlüssel im Makro, eine Zeile im Schema, eine Regel in `convert`                      |
| Gleiche Schreibweise, andere Bedeutung | Zwei Werte im Modell und eine Regel in `convert`, wie bei der Meldegeldpauschale (Abschnitt 6.7) |
| Ganz anderes Dateiformat               | Neues Modul neben `format/`; Modell und Regeln bleiben                                           |

Dazu `Version::Dsv9`. Nichts davon bricht die Schnittstelle, ein DSV9 ist also eine
2.x-Fassung.

## 5. Ebenen: Dokument und Modell

```
        ┌─ read ────────────► Modell ─── write ───► geprüfte, neue Datei
Bytes ──┤
        └─ Document::parse ─► Document ─ as_bytes ► dieselben Bytes
```

**Das Modell** enthält, was fachlich gemeint ist: aufgelöste Unterlassungswerte,
Werttypen, keine Randleerzeichen, keine Kommentare. Geschrieben wird daraus eine
neue Datei in kanonischer Form.

**`Document`** hält den Text am Stück und je Zeile nur Positionen. Die Zeilen
decken den Text lückenlos ab, deshalb ist das bytegleiche Zurückschreiben keine
Leistung des Schreibers, sondern die Rückgabe des Originals. `read` liefert es nicht
mit: Die meisten brauchen es nicht, und wer es braucht, hat die Bytes noch.

### 5.1 Nichts geht still verloren

Das Lesen ist tolerant, und darin steckt die gefährlichste Falle des Entwurfs. Eine
unlesbare Endzeit `1:O2,45` ergibt im Modell „keine Zeit“, und „keine Zeit“ schreibt
die Norm als `00:00:00,00`. Aus einem Tippfehler würde beim Neuschreiben eine
gültige Falschangabe; bei der DSV-ID ebenso eine gültige `0`.

Drei Wege, das zu verhindern:

| Weg                                               | Dafür                                                                                                                | Dagegen                                                                                                                         |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| Nur ein Kennzeichen am Leseergebnis               | Einfach                                                                                                              | Man kann es vergessen, und es ist weg, sobald das Modell weitergereicht oder gespeichert wird                                   |
| Jedes Feld kennt „fehlt“, „Wert“ und „unlesbar“   | Am genauesten                                                                                                        | Jeder Zugriff auf jede Zahl muss drei Fälle behandeln, in beiden Sprachen, für einen Fall, der im echten Bestand nicht vorkommt |
| **Das Modell führt seine Verluste mit** (gewählt) | `write` meldet den Fehler selbst; die Angabe übersteht Weiterreichen, JSON und Datenbank; die Felder bleiben einfach | Wer den Wert nachträgt, muss den Eintrag ausdrücklich entfernen                                                                 |

Jedes der drei Modelle hat deshalb das Feld `losses`:

```rust
pub struct Loss {
    pub line: u32,
    pub element: String,          // "PNERGEBNIS"
    pub field: Option<String>,    // "endzeit"; fehlt, wenn die ganze Zeile entfiel
    pub value: String,            // "1:O2,45" oder der Text der Zeile
    pub path: Option<String>,     // wo der Wert im Modell stünde
    pub further: Option<u32>,     // Sammeleintrag: so viele weitere sind nicht aufgeführt
}
```

Eingetragen wird:

- jeder unlesbare Wert, der im Modell durch `None` oder `0` ersetzt ist;
- jedes **leere** Pflichtfeld, dessen `None` eine gültige Schreibweise hätte
  (Endzeit, DSV-ID, Vereinskennzahl, Platz);
- jede Zeile ohne Platz im Modell: unbekanntes Element, unlesbare Nummer,
  widersprüchliche Wiederholung;
- überzählige Felder mit Inhalt, auch in `FORMAT` und `DATEIENDE`.

Nicht eingetragen wird, was `write` ohnehin erkennt oder was nichts aussagt:
unbekannte Codes (sie stehen im Modell), leere Pflichttexte, Kommentare, Leerzeichen.

`write` und `check` melden je Eintrag `data-lost` als Fehler. Wer die Verluste
geprüft hat, sagt es ausdrücklich: `liste.losses.clear()`. Funktionen, die aus einem
Modell ein neues machen, nehmen die Verluste mit: `convert` alle, `fuer_verein` und
`neue_meldung` die der übernommenen Teile, mit dem Pfad im neuen Modell. Offen bleibt nur, wer einzelne Werte von Hand
in ein anderes Modell überträgt; dafür ist `is_complete()` da. Zur Abfrage gleich nach
dem Lesen gibt es zusätzlich `reading.is_complete()` und an jedem Befund
`data_lost`; beide sagen dasselbe wie `losses` und können ihm nicht widersprechen,
weil sie daraus entstehen.

### 5.2 Was wohin kommt

| In der Datei                                                                      | Im `Document` | Im Modell                                                        |
| --------------------------------------------------------------------------------- | ------------- | ---------------------------------------------------------------- |
| Kommentar, Leerzeile, Leerzeichen, BOM                                            | ja            | nein                                                             |
| Unbekannter Code, etwa Technik `Q`                                                | ja            | `Technik::Unbekannt("Q")`, Befund                                |
| Pflichttext leer (Kampfrichter ohne Verein in 16 Dateien)                         | ja            | leerer Text, Befund                                              |
| Datum, Zeit oder Zahl unlesbar                                                    | ja            | `None`, Befund, Eintrag in `losses`                              |
| Unbekanntes Element, überzählige Felder                                           | ja            | Befund, Eintrag in `losses`                                      |
| Schlüssel oder Bezug unlesbar                                                     | ja            | Zeile fehlt, Befund `row-skipped`, Eintrag in `losses`           |
| Kleine Zeile mit unlesbarem Wert (Zwischenzeit, Reaktion, Pflichtzeit, Meldegeld) | ja            | ebenso                                                           |
| Verweis ins Leere                                                                 | ja            | Nummer bleibt stehen, Befund `dangling-reference`                |
| Gleiche Kennung, andere Person                                                    | ja            | zwei Personen mit gleicher Kennung, Befund `ambiguous-reference` |

### 5.3 Eine bestehende Datei ändern

**Den Inhalt ändern: über das Modell.** Wer jemanden nachmeldet, liest die eigene
Meldung, ergänzt die Person und schreibt neu. Alle Prüfungen greifen, die
Reihenfolge stimmt, und ist etwas verloren gegangen, verweigert `write`. Beispiel in
Abschnitt 8.3.

**Einen Mangel in einer fremden Datei beheben: über `Document`.** Ist das Modell
unvollständig oder soll sonst kein Byte anders werden, ändert man einzelne Felder:

```rust
document.set_field(214, "vereinDesKampfrichters", "SV Musterstadt")?;
```

Alle anderen Zeilen bleiben, wie sie waren. Der neue Wert darf keine Zeichen
enthalten, die Feld oder Zeile beenden. `set_fields` nimmt viele Änderungen auf
einmal und führt alle oder keine aus.

Nach jeder Änderung wird die Zeile neu gelesen: Sie muss dasselbe Element mit denselben
Kommentaren sein und genau die erwarteten Felder haben. Nur wo das sonst scheiterte, kommt
mehr hinzu als der Wert: das Semikolon am Zeilenende, und leere Felder, wenn die Zeile vor
dem gesuchten Feld endet. Das Element `FORMAT` hat in jeder Datei die Felder `listart` und
`version`, auch in DSV6; alle übrigen Namen gibt es nur für DSV7 und DSV8.

**Kommentare** gelten wie in 1.2.0: Ein Element hinter einem Kommentar in derselben Zeile
wird gelesen (`element-after-comment`), sofern es eindeutig außerhalb steht. Sonst zählt die
Zeile nicht (`malformed-comment`), denn eine gestrichene Zeile darf nie zum Element werden.
**Ein einzelnes CR** ist ein Zeilenende (`unexpected-line-ending`).

Das ersetzt die vier `…PreservingDefects`-Funktionen aus 1.x. Sie verloren
Kommentare und Leerzeilen; `set_field` verliert nichts. Eine Schreiboption, die
Mängel durchlässt, gibt es nicht mehr.

## 6. Fachliches Modell

### 6.1 Regeln

1. **Besitz wird geschachtelt, Bezug ist eine Nummer.** Ein Start gehört einer
   Person und steht bei ihr. Der Wettkampf gehört niemandem, der Start nennt
   seine Nummer.
2. **Ein Ort je Angabe.** Kein Start steht zusätzlich unter dem Wettkampf. Für die
   andere Blickrichtung gibt es `index()`.
3. **`None` heißt: steht nicht da.** Für fehlende DSV-ID, Vereinskennzahl, Zeit und
   Platz schreibt die Norm `0` oder `00:00:00,00` vor; das übernimmt die Bibliothek
   in beide Richtungen. War etwas **unlesbar**, steht es zusätzlich in `losses`.
4. **Unterlassungswerte sind eingesetzt**, etwa bei der leeren Obergrenze einer
   Wertung, die „wie die untere“ bedeutet und nicht „offen“, und beim leeren
   Geschlecht einer Wertung, für die dann das des Wettkampfs gilt.
5. **Namen folgen der Norm, ohne ihre Wiederholungen**: `wettkampf.nummer` statt
   `wettkampfnr`, `person.id` statt `veranstaltungsId`.
6. **Felder, die eine Version nicht kennt, sind optional.** Ist eines gesetzt und
   wird als DSV7 geschrieben, ist das ein Fehler (`not-in-version`), kein stiller
   Verlust. Ausgenommen ist der Unterlassungswert: Er sagt dasselbe wie das fehlende Feld.
   `convert` hilft beim Wechsel.
7. **Fachbegriffe sind deutsch, alles Übrige englisch**: `wettkaempfe`,
   `gueltige_zeit`, aber `read`, `losses`, `path`, `language`.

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
    Unbekannt { code: String, von: String, bis: String },      // `typ` ist in JSON schon vergeben
}
pub enum Altersklasse { A, B, C, D, E, J, Masters(u16), MastersStaffel(u16) }

impl Wertungsklasse {
    /// Ob der Jahrgang in die Klasse fällt. Die offene Klasse nimmt alle.
    /// `None`, wenn sich das nicht entscheiden lässt, etwa bei Altersklassen.
    pub fn umfasst(&self, jahrgang: u16) -> Option<bool>;
}
```

- **In JSON und TypeScript** ist eine Altersklasse der Text der Norm: `'A'`, `'25'`, `'100+'`.
- **Vereinskennzahlen** werden vierstellig geschrieben, mit führenden Nullen: Landesverbände
  haben Kennzahlen wie `0100`. Gelesen gilt auch `0000` als „keine Angabe“. Eine Kennzahl ist eine
  Kennung und keine Menge: In Rust ist sie der Typ `Kennzahl`, in JSON und TypeScript Text
  (`'0100'`). Eine Zahl weist die Bibliothek ab, weil ihr die führende Null fehlen könnte. Die
  DSV-ID bleibt eine Zahl; keine echte beginnt mit 0.
- **Altersklassen** beantwortet `umfasst` mit `None`: Welche Jahrgänge hinter `A` bis
  `E` und `J` stehen, sagt die Norm nicht. Wer Vorschläge macht, zeigt solche
  Wertungen als „bitte prüfen“ und verschweigt sie nicht.
- **Vertauschte Grenzen** kommen in echten Dateien vor (829 Wertungen). Im Modell
  stehen sie, wie die Datei sie nennt; `umfasst` kommt mit beiden Reihenfolgen zurecht, und
  `write` nennt den ältesten Jahrgang zuerst.
- **Ein Weg zu jedem Text:** `0` und `9999` heißen in der Datei „ohne Grenze“. Eine Klasse mit
  solchen Werten, eine ohne jede Grenze und `Unbekannt` mit deutbarem Inhalt würden als etwas
  anderes wieder gelesen; `write` lehnt sie mit `invalid-value` ab.
- **Schreibweise der offenen Klasse:** Gelesen wird jede untere Grenze `0` (auch `0000`) mit
  oberer Grenze `9999`, `0` oder leer, bei beiden Typen. Geschrieben wird immer `JG;0;0;`: Die
  Tabellen der Norm nennen für „ohne Grenze“ nur die `0`, und so stehen 78 der 88 offenen Klassen in
  echten Dateien, alle von EasyWk und Splash. `9999` kommt nur in den Beispielen der Norm vor. „Und
  jünger“ wird oben als `0` geschrieben, „und älter“ unten.
- **`AK` ohne Grenzen** ist dieselbe offene Klasse. Das Modell kennt nur eine, damit niemand zwei
  Formen abfragen muss; geschrieben wird sie als `JG`, und beim Lesen sagt das ein Hinweis je Element
  (`open-age-class`). In echten Dateien kommt es nicht vor.

### 6.3 Gemeinsame Bausteine

In den Übersichten der Abschnitte 6.3 bis 6.6 sind alle Felder öffentlich und alle
Typen `#[non_exhaustive]`; `pub` und das Feld `losses: Vec<Loss>` der drei Modelle
sind der Kürze halber weggelassen.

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
struct Wertung       { id: u32, klasse: Wertungsklasse, geschlecht: Geschlecht, name: String }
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
`write` verlangt es. Nur Pflichtzeit und Meldegeld gibt es ganz oder gar nicht: Ist
Tag, Uhrzeit, Zeit oder Betrag nicht lesbar, steht die Zeile in `losses`.

`index()` schlägt nach: `wettkampf(key)`, `wertung(id)` mit ihrem Wettkampf, `abschnitt(nummer)`
und `wettkaempfe(abschnitt)`.

**Regeln, die erst das Modell sieht:** Der Nachweiszeitraum endet nicht vor seinem Beginn;
Masters stehen bei Staffeln mit Pluszeichen und einzeln ohne, und ein Jahrgang ist keine
Altersklasse; ein gemischter Wettkampf nennt die
Zahl der Teilnehmenden, und sei es 1. All das ist beim Lesen eine Warnung und beim Schreiben ein
Fehler. Vertauschte Jahrgänge ergeben einen Hinweis je Datei.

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
    starts: Vec<Staffelstart>,                // { wettkampf, meldezeit, besetzung: [{ position, person }] }
}
```

Hier nennt ein Start nur die Wettkampf**nummer**, weil die Datei nicht mehr
hergibt.

### 6.6 `Ergebnisliste`

```rust
struct Ergebnisliste {
    listenart: Ergebnisart,                   // Wettkampfergebnisliste oder Vereinsergebnisliste
    erzeuger: Erzeuger, veranstaltung: Veranstaltung,
    veranstalter: String, ausrichter: Option<Ausrichter>,
    abschnitte: Vec<Abschnitt>,
    kampfgericht: Vec<Kampfrichter>,          // { abschnitt, position, name, verein }
    wettkaempfe: Vec<Wettkampf>,              // mit bestenliste und wertungen
    vereine: Vec<Verein>,                     // genau einer in der Vereinsergebnisliste
    personen: Vec<Person>,
    staffeln: Vec<Staffel>,
}
struct Person {
    id: u32, name: String, dsv_id: Option<u32>,
    geschlecht: Geschlecht, jahrgang: Option<u16>, altersklasse: Option<u16>,
    nationen: Vec<String>,
    verein: Vereinsbezug,                     // { name, kennzahl }; bei beiden Dateien gefüllt
    starts: Vec<Start>,                       // darf leer sein
}
struct Start {
    wettkampf: WettkampfKey,
    endzeit: Option<Zeit>,
    nichtwertung: Option<Nichtwertung>,       // DS, NA, AB, AU, ZU
    bemerkung: Option<String>,
    platzierungen: Vec<Platzierung>,          // { wertung, platz: Option<u32> }; mindestens eine
    enm: Option<Enm>,                         // erhöhtes nachträgliches Meldegeld
    zwischenzeiten: Vec<Zwischenzeit>,        // { meter, zeit }
    reaktion: Option<Reaktion>,               // { zeit, vor_signal }
}
struct Staffel {
    id: u32, mannschaft: u32, verein: Vereinsbezug,
    klasse: Option<Wertungsklasse>,           // nur in der Vereinsergebnisliste, dort Pflicht
    starts: Vec<Staffelstart>,
}
struct Staffelstart {
    wettkampf: WettkampfKey,
    endzeit: Option<Zeit>, nichtwertung: Option<Nichtwertung>, bemerkung: Option<String>,
    platzierungen: Vec<Platzierung>, enm: Option<Enm>,
    disqualifiziert: Option<Disqualifiziert>,
    besetzung: Vec<Staffelschwimmer>,
    zwischenzeiten: Vec<Staffelzwischenzeit>, // { position, meter, zeit }
    abloesen: Vec<Abloese>,                   // { position, zeit, vor_signal }
}
struct Staffelschwimmer {
    position: u8, name: String, dsv_id: Option<u32>,
    geschlecht: Geschlecht, jahrgang: Option<u16>, altersklasse: Option<u16>, nationen: Vec<String>,
}
/// Wer den Fehler gemacht hat. `None`: Die Datei sagt es nicht.
enum Disqualifiziert { Staffel, Position(u8) }
```

- **`platz` ist nur die Platzierung**, die Stelle in der Staffel heißt `position`.
  `platz` fehlt bei Nichtwertung und wenn die Datei `0` ohne Grund nennt (neunmal im
  echten Bestand).
- **`besetzung` hat eigene Felder.** In den Ergebnisdateien stehen die Angaben zur
  Person in der Staffelzeile selbst und verweisen auf niemanden.
- **Eine `0` bei der Disqualifikation** heißt „allgemeiner Grund“ und wird
  `Disqualifiziert::Staffel`. Ein leeres Feld ist etwas anderes: In den echten
  Dateien ist es bei 86 von 132 nicht gewerteten Staffeln leer.
- **Ein Start ohne Platzierung ist ein Fehler** (`start-without-wertung`): Die Datei
  hat keine Zeile, die ohne Wertung auskommt.
- **Ein Verein, der nicht unter `vereine` steht, ist nur eine Warnung**
  (`unknown-verein`), auch beim Schreiben (Abschnitt 13.3).
- **Eine Angabe je Start:** Die Datei wiederholt ein Ergebnis je Wertung. Zeit, Grund
  und Bemerkung hängen trotzdem am Start: In allen 13.903 Wiederholungen bei Personen
  und 134 bei Staffeln weichen sie nie voneinander ab. Tun sie es doch, gilt die
  erste Zeile; die andere steht in `losses`, dazu der Befund `conflicting-rows`.
- **Die `id` einer Staffel** ist in der Wettkampfergebnisliste nur je Wettkampf
  eindeutig. Zusammengefasst wird über Kennung, Verein und Mannschaftsnummer.

**Von der einen Datei zur anderen.** `ergebnisse.fuer_verein(kennzahl)` liefert die
Vereinsergebnisliste eines Vereins aus einem Protokoll: seine Personen und Staffeln,
dazu alle Wettkämpfe und Wertungen. Die Wertungsklasse einer Staffel steht im
Protokoll nicht; sie wird aus der Wertung übernommen, wenn alle Platzierungen der
Staffel dieselbe Klasse haben. Sonst bleibt sie leer, und `write` verlangt sie. Tragen
mehrere Staffeln dieselbe Kennung, bekommen die späteren eine freie.

**Startgemeinschaften** sind eigene Vereine mit eigener Kennzahl. Ihre Starts liefert nur
`fuer_verein` mit dieser Kennzahl. Welche Vereine dahinterstehen, steht nicht in der Datei; wer es
weiß, ruft die Funktion für jede Kennzahl auf. Vereine ohne Kennzahl, etwa aus dem Ausland, lassen
sich so nicht auswählen.

**Dieselbe Kennzahl für zwei Vereine** kommt in einem echten Protokoll vor. Ohne Angabe kommen beide
zusammen, mit der Warnung `ambiguous-reference`; der Name trennt sie. Ergebnisse, deren Vereinsname
zu keinem von beiden passt, fehlen dann, mit der Warnung `unknown-verein`.

Wer stattdessen `listenart` von Hand umstellt, bekommt je Angabe ohne Platz in der
Zieldatei einen Fehler:

| Nach                   | Ohne Platz (`not-in-listenart`)                        | Zusätzlich nötig     |
| ---------------------- | ------------------------------------------------------ | -------------------- |
| Wettkampfergebnisliste | Personen und Staffeln ohne Start, Klasse einer Staffel | –                    |
| Vereinsergebnisliste   | weitere Vereine, Personen und Staffeln anderer Vereine | Klasse jeder Staffel |

**Helfer**, die jeder sonst selbst und leicht falsch schreibt:

- `start.gueltige_zeit()`: die Endzeit, sofern gewertet.
- `ergebnisse.index()`: Wettkampf zum Schlüssel, Starts und Staffeln zum Wettkampf,
  Wertung und Person zur ID.
- `ausschreibung.neue_meldung(…)`: eine Meldung mit Veranstaltung, Abschnitten, Vorläufen und
  Entscheidungen der Ausschreibung.

Nicht enthalten bleiben Meldegeldsumme, Bestzeitenlogik und Altersklassenrechnung.

### 6.7 Wechsel zwischen DSV7 und DSV8

```rust
pub fn convert<L: Model>(liste: L, version: Version) -> Conversion<L>;

pub struct Conversion<L> { pub liste: L, pub changes: Vec<Change> }
pub struct Change { pub kind: ChangeKind, pub path: String, pub before: Option<String>, pub after: Option<String> }
pub enum ChangeKind {
    MeaningChanged,   // gleiche Schreibweise, andere Bedeutung: bitte prüfen
    Dropped,          // die Zielversion kennt das Feld nicht
    InputNeeded,      // die Zielversion verlangt eine Angabe oder kennt den Wert nicht
}
```

Der gefährlichste Fall ist die `Meldegeldpauschale`: Sie gilt in DSV7 **je Meldung**,
in DSV8 **je Verein**, geschrieben wird beides gleich. Im Modell sind es deshalb zwei
Werte, `PauschaleJeMeldung` und `PauschaleJeVerein`. Welcher gelesen wird, bestimmt die
Version der Datei. Eine DSV7-Ausschreibung ohne Umwandlung als DSV8 zu schreiben,
scheitert mit `not-in-version`; niemand verlangt versehentlich etwas anderes.

| Richtung | Angabe                                                                      | Ergebnis                                                          |
| -------- | --------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| 7 → 8    | Meldegeldpauschale                                                          | `MeaningChanged`: wird zur Pauschale je Verein, der Betrag bleibt |
| 7 → 8    | Bankverbindung ohne Kontoinhaber                                            | `InputNeeded`                                                     |
| 8 → 7    | Meldegeldpauschale                                                          | `MeaningChanged`                                                  |
| 8 → 7    | Kontoinhaber, erteilte Lastschrift, Geschlecht von Kampfrichter und Trainer | `Dropped`                                                         |
| 8 → 7    | `LASTSCHRIFT:N` in der Ausschreibung                                        | `Dropped`, obwohl ohne Angabe dasselbe gilt: Die Zeile entfällt   |
| 8 → 7    | Lastschrift „nein“ am Verein                                                | keine Änderung: DSV8 liest sie auch aus dem leeren Feld           |
| 8 → 7    | Kicks, Teilnehmermeldegeld, Abschnittspauschale                             | `InputNeeded`: bleibt stehen, `write` verweigert                  |
| 8 → 7    | Wettkampf `divers`, außer im Protokoll                                      | `InputNeeded`                                                     |
| 8 → 7    | Wertung `divers`, außer in der Ausschreibung                                | `InputNeeded`                                                     |

`convert` errät nichts. Was offen ist, bleibt offen, und `write` besteht darauf. Was
`InputNeeded` nennt, bestimmt der Schreiber der Zielversion: jede Stelle, die er mit
`not-in-version` ablehnt, und jedes Pflichtfeld, das es erst mit ihr gibt. So kann dem Bericht
nichts fehlen, was `write` beanstandet. `before` und `after` heißen wie in JSON; bei `InputNeeded`
fehlen sie, denn der Wert steht noch im Modell.

## 7. Fehler und Befunde

**Lesen ist tolerant.** Ein `ReadError` entsteht nur, wenn es nichts zu lesen
gibt; alles andere ist ein Befund neben dem Ergebnis. 28 von 142 echten Dateien
haben leere Pflichtfelder und sind trotzdem brauchbar. Die Stufe `fatal` entfällt
damit: Was fatal war, ist der Fehlerfall.

**Schreiben ist streng.** Ein einziger `error` verhindert die Datei. Es gibt keine
Option, die das abschaltet.

```rust
pub struct Diagnostic {
    pub code: DiagnosticCode,       // stabil: "missing-required-field"
    pub severity: Severity,         // Error, Warning, Info
    pub data_lost: bool,            // gehört zu einem Eintrag in `losses`
    pub line: Option<u32>,          // beim Lesen: Zeile, ab 1
    pub path: Option<String>,       // Stelle im Modell: "personen[3].starts[0].meldezeit"
    pub element: Option<String>,    // "STARTPN"
    pub field: Option<String>,      // "meldezeit"
    pub value: Option<String>,      // der beanstandete Wert
    pub expected: Option<String>,   // was erwartet war
}
```

- Fundstellen gibt es nur, wo sie echt sind. `line` fehlt beim Schreiben (außer bei
  `data-lost`, das die Zeile der gelesenen Datei nennt), `path` fehlt, wenn die Zeile
  kein Gegenstück im Modell hat. Eine Spalte wird nicht versprochen.
- **Pfade schreiben sich in beiden Sprachen gleich**, mit den Feldnamen des JSON:
  `personen[3].dsvId`.
- **Eine Regel, zwei Strengen.** Lesen und Schreiben benutzen dieselben Regeln. Je
  Code legt eine Tabelle die Stufe für beide Richtungen fest; ein neuer Code ohne
  beide Angaben übersetzt nicht. Beim Lesen laufen damit auch die Prüfungen, die in
  1.x nur `checkVereinsmeldeliste` kannte.
- **Jede Regel gilt in jeder Liste, in der sie zutreffen kann.** Bezüge, doppelte Angaben,
  Häufigkeiten und Feldbereiche prüft auch der Schreiber aller vier Listen. Das war die
  größte Schwäche von 1.x: Dort kannte nur die Vereinsmeldeliste diese Prüfungen, und
  unmögliche Protokolle ließen sich schreiben. Die Reihenfolge der Elemente kann beim
  Schreiben nicht falsch sein, weil allein der Schreiber sie bestimmt.
- **Zwei Ebenen von Regeln.** Was sich an den Zeilen entscheiden lässt, prüft
  `check/rows.rs`: Bedingungen innerhalb einer Zeile, Verweise, doppelte Kennungen und Elemente,
  die sich ausschließen. Leser und Schreiber legen dort jede Zeile vor; deshalb gelten diese
  Regeln in jeder Liste und in beiden Richtungen, auch bevor es ein Modell gibt. Eine Regel
  hängt an Feldnamen, nicht an einer Liste. Die Module je Liste prüfen nur noch, was erst das
  Modell zusammenführt, etwa mehrere Zeilen zu einem Start. Die Form eines einzelnen Werts
  steht als `format(…)` am Feld im Schema.
- **Zeile und Pfad gehören zusammen.** Beim Lesen merkt sich `Report` zu jeder Zeile ihre
  Stelle im Modell. Eine Regel, die nur das Modell sieht, nennt so auch die Zeile, und ein
  unlesbares Feld auch den Pfad.
- **Neue Regeln beginnen als Warnung** und werden erst mit der nächsten Hauptversion
  zum Fehler (Abschnitt 3.4). Sonst scheiterte nach einem kleinen Update eine
  Meldung, die gestern noch durchging.
- Texte gibt es deutsch und englisch, erzeugt aus Code und Angaben.
- **Grenze gegen feindliche Dateien:** höchstens 1000 Befunde **je Stufe** und 1000
  Verluste, dazu ein `too-many-diagnostics` mit den Gesamtzahlen. Weil jede Stufe
  ihren eigenen Platz hat, können tausend Warnungen keinen Fehler verdrängen:
  `has_errors` und `is_complete` bleiben richtig. Sind es mehr Verluste, nennt ein letzter
  Eintrag in `losses` die Zahl der übrigen; wer nur die einzelnen abarbeitet, kann noch nicht
  schreiben.
- **Die Laufzeit wächst mit der Größe, nicht mit ihrem Quadrat.** Wo eine Zeile zu einer
  früheren gehört, hilft ein Verzeichnis statt einer Suche. Ein Test vergleicht die Dauer für
  einfache und vierfache Zeilenzahl.
- **`write` erzeugt nichts, was der eigene Leser als Widerspruch verwürfe:** Doppelte Meter,
  doppelte Stellen in einer Staffel und Stellen außerhalb von 1 bis zur Zahl der Teilnehmenden
  sind Fehler.
- **Ein Platz ohne Zeit und ohne Grund** ist beim Schreiben ein Fehler: Geschrieben ergäbe er
  `00:00:00,00`, eine gültige Falschangabe. Fehlt umgekehrt der Platz ohne Grund, ist das eine
  Warnung; echte Dateien enthalten das neunmal.

| Code                                                                                  | Lesen    | Schreiben |
| ------------------------------------------------------------------------------------- | -------- | --------- |
| `missing-required-field`, `missing-element`                                           | error    | error     |
| `cardinality-violation`, `mutually-exclusive-elements`                                | error    | error     |
| `invalid-value`, `unknown-code`                                                       | error¹   | error¹    |
| `not-in-version`                                                                      | error    | error     |
| `unknown-element`, `row-skipped`                                                      | error    | –         |
| `data-lost`                                                                           | –        | error     |
| `not-in-listenart`, `start-without-wertung`                                           | –        | error     |
| `dangling-reference`, `ambiguous-reference`, `duplicate-entry`                        | warning  | error     |
| `start-type-mismatch`                                                                 | warning  | error     |
| `implausible-value`                                                                   | warning  | error²    |
| `contradictory-value`                                                                 | warning  | warning   |
| `replaced-in-file-name`                                                               | –        | warning   |
| `incomplete-relay`                                                                    | warning  | error     |
| `unknown-verein`                                                                      | warning  | warning   |
| `conditional-field-required`                                                          | warning¹ | warning¹  |
| `element-order-violation`                                                             | warning  | –         |
| `unterminated-field-list`, `unexpected-field-count`                                   | warning  | –         |
| `unexpected-bom`, `replacement-character`, `conflicting-rows`, `too-many-diagnostics` | warning  | –         |
| `malformed-comment`, `unexpected-line-ending`                                         | warning  | –         |
| `element-after-comment`                                                               | info     | –         |
| `repeated-row`, `reference-before-target`, `open-age-class`                           | info³    | –         |
| `unlisted-code`, `swapped-bounds`                                                     | info     | info      |
| `forbidden-character`                                                                 | warning  | error     |
| `invalid-input`, `unknown-field`                                                      | –        | error     |
| `checks-skipped`                                                                      | –        | info      |
| `missing-dsv-id`                                                                      | –        | info      |

¹ Einzelne Regeln und Werte weichen ab, wie heute im Schema vermerkt. Ein `tolerated`-Code
ist beim Lesen eine Warnung, ein `gap`-Code in beiden Richtungen ein Hinweis mit eigener
Kennung (`unlisted-code`). Aus- und Nachschwimmen in einer Meldeliste sind dabei eine Warnung: Eine
der 34 echten führt eines, sonst wäre es ein Fehler. Teilen sich zwei Vereine mit verschiedenem Namen eine Kennzahl, bleibt
`ambiguous-reference` auch beim Schreiben eine Warnung. Weiteres Beispiel:
Gemischte Wettkämpfe ohne Zuordnung `SW` sind in echten Dateien häufig und bleiben
in beiden Richtungen eine Warnung.

² In Ausschreibung und Vereinsmeldeliste, dort außer bei Pflichtzeiten von 0. In den
Ergebnislisten eine Warnung, denn echte Protokolle verstoßen dagegen; nur Jahrgänge mit weniger als
vier Ziffern lehnt `write` in jeder Liste ab.

³ Alle drei zählen ihre Fälle, statt jeden zu nennen: Eine echte Datei wiederholt Tausende Zeilen.
Einen Bezug vor seinem Ziel rät die Norm nur ab, die Datei bleibt eindeutig.

`–` heißt, dass der Fall dort nicht entstehen kann. Reihenfolge, Trennzeichen und
Zahl der Felder bestimmt beim Schreiben allein die Bibliothek.

## 8. Schnittstelle in Rust

```rust
// Lesen. Nimmt &[u8], &str, Vec<u8>; eine .DSV8z wird am Inhalt erkannt und entpackt.
pub fn read(data: impl AsRef<[u8]>) -> Result<Reading, ReadError>;
pub fn read_as<L: Model>(data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError>;
/// Name und Text der Datei in einer .DSV8z; eine ungepackte kommt ohne Namen zurück.
pub fn unpack(data: impl AsRef<[u8]>) -> Result<UnpackedFile, ReadError>;

pub struct Reading<L = Liste> {
    pub name: Option<String>,                               // Datei in einer gepackten
    pub version: Version,
    pub liste: L,
    pub diagnostics: Vec<Diagnostic>,
}
impl<L: Model> Reading<L> {
    pub fn has_errors(&self) -> bool;
    /// Ob alles aus der Datei im Modell steht, also `liste.losses` leer ist.
    pub fn is_complete(&self) -> bool;
}

pub enum Liste {
    Wettkampfdefinitionsliste(Wettkampfdefinitionsliste),
    Vereinsmeldeliste(Vereinsmeldeliste),
    Ergebnisliste(Ergebnisliste),
}
impl Liste { pub fn listenart(&self) -> Listenart; }      // die vier Arten der Norm

pub struct ReadOptions { /* … */ }                         // Vorgabe: 16 MiB entpackt
impl ReadOptions {
    pub fn new() -> Self;
    pub fn max_bytes(self, bytes: usize) -> Self;
    pub fn read(&self, data: impl AsRef<[u8]>) -> Result<Reading, ReadError>;
    pub fn read_as<L: Model>(&self, data: impl AsRef<[u8]>) -> Result<Reading<L>, ReadError>;
}

// Prüfen, schreiben, umwandeln. Model ist versiegelt: Liste und die drei Modelle.
pub fn check(liste: &impl Model, version: Version) -> Vec<Diagnostic>;
pub fn write(liste: &impl Model, version: Version) -> Result<DsvFile, WriteError>;
pub fn convert<L: Model>(liste: L, version: Version) -> Conversion<L>;   // Abschnitt 6.7

pub struct WriteOptions { /* … */ }
impl WriteOptions {
    pub fn new(version: Version) -> Self;
    pub fn sequence_number(self, number: u32) -> Self;     // im Dateinamen: Haren1, Haren2, …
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
// Diagnostic ebenso: Display (englisch), message(Language) -> String

// Verlustfreie Ebene. Liest jede Version und jede Listenart, auch DSV6.
impl Document {
    pub fn parse(data: impl AsRef<[u8]>) -> Result<Document, ReadError>;   // auch gepackt
    pub fn name(&self) -> Option<&str>;                    // Datei in einer gepackten
    pub fn as_str(&self) -> &str;
    pub fn as_bytes(&self) -> &[u8];
    pub fn listenart(&self) -> Option<&str>;
    pub fn version(&self) -> Option<&str>;
    pub fn lines(&self) -> impl Iterator<Item = Line<'_>>;
    pub fn elements(&self) -> impl Iterator<Item = Element<'_>>;
    pub fn set_field(&mut self, line: u32, field: &str, value: &str) -> Result<(), EditError>;
    /// Alle Änderungen oder keine.
    pub fn set_fields(&mut self, edits: impl IntoIterator<Item = FieldEdit>) -> Result<(), EditError>;
}
pub struct FieldEdit { pub line: u32, pub field: String, pub value: String }   // FieldEdit::new(line, field, value)
pub struct Line<'a> { pub number: u32, pub text: &'a str, pub ending: &'a str, pub kind: LineKind<'a> }
#[non_exhaustive]
pub enum LineKind<'a> { Element(Element<'a>), Comment, MalformedComment, Blank }
impl<'a> Element<'a> {
    pub fn line(&self) -> u32;
    pub fn name(&self) -> &'a str;
    pub fn fields(&self) -> impl Iterator<Item = &'a str>;
    pub fn field(&self, name: &str) -> Option<&'a str>;    // Name aus dem Schema
    pub fn field_names(&self) -> impl Iterator<Item = &'static str>;   // leer, wenn unbekannt
    pub fn comment(&self) -> Option<&'a str>;
    pub fn leading_comment(&self) -> Option<&'a str>;      // Kommentar vor dem Element
}

// Helfer
impl Ergebnisliste {
    pub fn index(&self) -> ErgebnisIndex<'_>;              // wettkampf(), starts(), staffeln(), wertung(), person()
    /// Teilen sich mehrere Vereine die Kennzahl, wählt `name` einen; ohne ihn folgt eine Warnung.
    pub fn fuer_verein(&self, kennzahl: Kennzahl, name: Option<&str>) -> Option<Vereinsauszug>;
}
impl Wettkampfdefinitionsliste {
    pub fn index(&self) -> DefinitionsIndex<'_>;           // wettkampf(), wertung(), abschnitt(), wettkaempfe()
    pub fn neue_meldung(&self, erzeuger: Erzeuger, verein: Verein, ansprechpartner: Kontakt) -> Vereinsmeldeliste;
}

// Werttypen
impl Zeit    { pub fn from_hundredths(value: u32) -> Option<Zeit>; pub fn hundredths(self) -> u32; }
impl Betrag  { pub fn from_cents(value: u32) -> Betrag; pub fn cents(self) -> u32; }
impl Datum   { pub fn new(jahr: u16, monat: u8, tag: u8) -> Option<Datum>; /* jahr(), monat(), tag() */ }
impl Uhrzeit { pub fn new(stunde: u8, minute: u8) -> Option<Uhrzeit>; /* stunde(), minute() */ }
// Alle vier: Copy, Ord, FromStr, Display. Datum zeigt sich als 2027-01-10, Zeit kurz als 1:02,45.
// Strecke und Wertungsklasse: Display, etwa „4×50 m“ und „Jahrgang 2012 und jünger“.
impl Wertungsklasse {                                      // wie in der Datei: "JG", "2012", "0"
    pub fn from_fields(typ: &str, von: &str, bis: &str) -> Wertungsklasse;
    pub fn to_fields(&self) -> [String; 3];
}

// Jeder Code-Typ. Die Version zählt, weil derselbe Code Verschiedenes heißen kann (Abschnitt 6.7).
impl Technik {
    pub fn code(&self) -> &str;
    pub fn label(&self) -> &str;
    pub fn from_code(code: &str, version: Version) -> Technik;
}
```

Im Wurzelmodul liegen Funktionen, Werttypen, Codes, gemeinsame Bausteine und die
drei Modelle. Untertypen liegen im Modul ihrer Liste, etwa
`dsv::vereinsmeldeliste::Person`. Das ersetzt die Präfixe aus 1.x.

`#[non_exhaustive]` verbietet Struktur-Literale außerhalb des Crates; ein neues Feld
bricht deshalb niemanden. Jeder Typ hat ein `new` mit den Angaben, ohne die er sinnlos
ist, alles Weitere setzt man über die öffentlichen Felder. **Verkettbare Setzer gibt
es nur für die Typen der `Vereinsmeldeliste`**, weil Vereine allein diese Liste von
Hand aufbauen. Ein Setzer in der Einzahl (`start`, `einsatz`) fügt einen Eintrag an.

### 8.1 Ausschreibung lesen

```rust
use dsv::{Geschlecht, Wettkampfdefinitionsliste};

let bytes = std::fs::read("ausschreibung.dsv8")?;
let ausschreibung = dsv::read_as::<Wettkampfdefinitionsliste>(&bytes)?.liste;

if let Some(datum) = ausschreibung.meldeschluss.as_ref().and_then(|schluss| schluss.datum) {
    println!("Meldeschluss: {datum}");
}

// Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
for wettkampf in &ausschreibung.wettkaempfe {
    let klassen: Vec<Option<bool>> = wettkampf
        .wertungen
        .iter()
        .filter(|w| matches!(w.geschlecht, Geschlecht::Weiblich | Geschlecht::Gemischt))
        .map(|w| w.klasse.umfasst(2012))
        .collect();

    let hinweis = if klassen.contains(&Some(true)) {
        "passt"
    } else if klassen.contains(&None) {
        "Altersklasse bitte prüfen"
    } else {
        continue;
    };
    println!("{}: {} {}, {hinweis}", wettkampf.nummer, wettkampf.strecke, wettkampf.technik.label());
}
```

### 8.2 Vereinsmeldung schreiben

```rust
use dsv::vereinsmeldeliste::{Kampfrichter, Person, Staffel, Staffelstart, Start, Verein};
use dsv::{Erzeuger, Geschlecht, Kampfrichtergruppe, Kontakt, Version, Wertungsklasse};

let mut meldung = ausschreibung.neue_meldung(
    Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org"),
    Verein::new("SV Musterstadt", "GER").kennzahl("1234".parse()?).landesverband(9),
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
    // Kennung 1, 1. Mannschaft
    Staffel::new(1, 1, Wertungsklasse::jahrgang(2012, 2013))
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
Wettkampf::new(12, Wettkampfart::Entscheidung, 2, Strecke::staffel(4, 50), Technik::Freistil, Geschlecht::Weiblich)
```

Vorgegeben ist nur die ganze Lage. Art und Abschnitt, in der Ergebnisliste auch die
Bestenliste, sind anzugeben: Ein stiller Vorgabewert wäre eine gültige Falschangabe.

### 8.3 Jemanden nachmelden

```rust
use dsv::{Erzeuger, Vereinsmeldeliste, WriteOptions};

let gelesen = dsv::read_as::<Vereinsmeldeliste>(&bytes)?;
let version = gelesen.version;
let mut meldung = gelesen.liste;

meldung.erzeuger = Erzeuger::new("Vereinsverwaltung", "3.2", "info@example.org");
meldung.personen.push(
    Person::new(5, "Neu, Pia", Geschlecht::Weiblich, 2012).start(Start::new(1)),
);

let datei = WriteOptions::new(version).sequence_number(2).write(&meldung)?;
// 2027-01-10-Haren2-SVMusterstadt-Me.DSV8
```

Der Erzeuger gehört ausgetauscht: Er nennt die Software, die **diese** Datei
geschrieben hat. Die neue Datei enthält immer die ganze Meldung, nicht nur den
Nachtrag. War in der alten etwas unlesbar, scheitert `write` mit `data-lost` und nennt
Zeile und Wert.

### 8.4 Ergebnisse lesen, Bestzeiten entnehmen

```rust
use std::collections::BTreeMap;
use dsv::{Ergebnisliste, Zeit};

let ergebnisse = dsv::read_as::<Ergebnisliste>(&bytes)?.liste;     // Protokoll oder Vereinsliste
let bahn = &ergebnisse.veranstaltung.bahnlaenge;
let index = ergebnisse.index();

for person in ergebnisse.personen.iter().filter(|p| p.verein.kennzahl == Kennzahl::new(1234)) {
    let mut bestzeiten = BTreeMap::<String, Zeit>::new();

    for start in &person.starts {
        let Some(wettkampf) = index.wettkampf(&start.wettkampf) else { continue };
        let Some(zeit) = start.gueltige_zeit() else { continue };

        // „25 m, 50 m, Brust, Beine“ ist eine andere Bestzeit als „25 m, 50 m, Brust, ganze Lage“.
        let disziplin = format!(
            "{}, {}, {}, {}",
            bahn.label(), wettkampf.strecke, wettkampf.technik.label(), wettkampf.ausuebung.label(),
        );
        bestzeiten
            .entry(disziplin)
            .and_modify(|beste| *beste = zeit.min(*beste))
            .or_insert(zeit);
    }
    println!("{}: {bestzeiten:?}", person.name);
}
```

Die Ausübung gehört dazu: 2.306 gewertete Ergebnisse in 22 echten Dateien sind reine
Beinschläge.

### 8.5 Fehlerhafte Datei

```rust
use dsv::{Language, ReadError};

match dsv::read(&bytes) {
    Ok(gelesen) => {
        for befund in &gelesen.diagnostics {
            println!("{}", befund.message(Language::De));
            // Zeile 214: Beim Kampfrichter fehlt der Verein.
        }
        if !gelesen.is_complete() {
            println!("Nicht alles aus der Datei war lesbar.");
        }
        importiere(gelesen.liste);
    }
    Err(ReadError::UnsupportedVersion { found }) => println!("DSV{found} wird nicht unterstützt."),
    Err(fehler) => println!("{}", fehler.message(Language::De)),
}
```

### 8.6 Einen Mangel in einer fremden Datei beheben

```rust
use dsv::{Document, FieldEdit};

let mut document = Document::parse(&bytes)?;
assert_eq!(document.as_bytes(), bytes);            // unverändert zurückschreiben

let edits: Vec<FieldEdit> = document
    .elements()
    .filter(|e| e.name() == "KAMPFGERICHT" && e.field("vereinDesKampfrichters") == Some(""))
    .map(|e| FieldEdit::new(e.line(), "vereinDesKampfrichters", "SV Musterstadt"))
    .collect();

document.set_fields(edits)?;
std::fs::write("protokoll.dsv7", document.as_bytes())?;
```

### 8.7 Von DSV7 zu DSV8

```rust
use dsv::{ChangeKind, Version, Wettkampfdefinitionsliste};

let alt = dsv::read_as::<Wettkampfdefinitionsliste>(&bytes)?.liste;
let mut neu = dsv::convert(alt, Version::Dsv8);

for change in &neu.changes {
    match change.kind {
        // meldegelder[0].art: je Meldung → je Verein. Stimmt der Betrag noch?
        ChangeKind::MeaningChanged => println!("Bitte prüfen: {}", change.path),
        ChangeKind::Dropped => println!("Entfällt: {}", change.path),
        // bankverbindung.kontoinhaber
        ChangeKind::InputNeeded => println!("Bitte ergänzen: {}", change.path),
        _ => {}
    }
}

if let Some(bank) = &mut neu.liste.bankverbindung {
    bank.kontoinhaber = Some("SV Musterstadt".into());
}
let datei = dsv::write(&neu.liste, Version::Dsv8)?;
```

### 8.8 Ergebnisse eines Vereins aus dem Protokoll

```rust
use dsv::{Ergebnisliste, Version};

let protokoll = dsv::read_as::<Ergebnisliste>(&bytes)?.liste;
let Some(auszug) = protokoll.fuer_verein("1234".parse()?, None) else {
    return Err("Der Verein hat nicht teilgenommen".into());
};
// Teilen sich mehrere Vereine die Kennzahl, steht hier eine Warnung; dann wählt der Name einen aus.
for befund in &auszug.diagnostics {
    println!("{befund}");
}
let datei = dsv::write(&auszug.liste, Version::Dsv8)?;
```

## 9. Schnittstelle in TypeScript

Sie gilt für beide Fassungen im Paket, nativ und WebAssembly. `init` gibt es in beiden; nötig ist es
nur im Browser (Abschnitt 9.8).

```ts
export function read(data: Uint8Array | ArrayBuffer | string, options?: ReadOptions): Reading;
export function read<M extends keyof Modelle>(
  data: Uint8Array | ArrayBuffer | string,
  options: ReadOptions & { expect: M },
): Reading<Modelle[M]>;

export interface ReadOptions {
  /** Höchstgröße einer Datei in Bytes, bei einer .DSV8z ihres Inhalts; Vorgabe 16 MiB. */
  maxBytes?: number;
  /** Sprache von `message`; Vorgabe `en`. */
  language?: Language;
}
export interface Reading<L extends Liste = Liste> {
  /** Name der Datei, die in einer gepackten steckt. */
  name?: string;
  version: Version;
  liste: L;
  diagnostics: Diagnostic[];
  hasErrors: boolean;
  /** Ob alles aus der Datei im Modell steht, also `liste.losses` leer ist. */
  complete: boolean;
}
export type Version = 7 | 8;
export type Language = 'de' | 'en';
export type Liste = Wettkampfdefinitionsliste | Vereinsmeldeliste | Ergebnisliste; // unterscheidbar über `listenart`
export interface Modelle {
  Wettkampfdefinitionsliste: Wettkampfdefinitionsliste;
  Vereinsmeldeliste: Vereinsmeldeliste;
  Ergebnisliste: Ergebnisliste;
}

export function check(liste: Input<Liste>, options: CheckOptions): Diagnostic[];
export function write(liste: Input<Liste>, options: WriteOptions): DsvFile;
export function convert<L extends Input<Liste>>(
  liste: L,
  options: { version: Version },
): Conversion<ModellZu<L['listenart']>>; // das Modell zu dieser Listenart
export interface CheckOptions {
  version: Version;
  language?: Language;
}
export interface WriteOptions extends CheckOptions {
  sequenceNumber?: number;
}
export interface Conversion<L> {
  liste: L;
  changes: Change[];
}
export interface Change {
  kind: 'meaning-changed' | 'dropped' | 'input-needed';
  path: string;
  before?: string;
  after?: string;
}

export interface DsvFile {
  readonly name: string;
  readonly text: string;
  readonly diagnostics: Diagnostic[];
  /** Die gepackte Fassung `.DSV8z`. Wirft bei DSV7. */
  pack(): { name: string; bytes: Uint8Array };
}

/** Name und Text der Datei in einer .DSV8z; eine ungepackte kommt ohne Namen zurück. */
export function unpack(
  data: Uint8Array | ArrayBuffer | string,
  options?: UnpackOptions, // language, maxBytes
): { name?: string; text: string };

export class DsvDocument {
  static parse(data: Uint8Array | ArrayBuffer | string, options?: UnpackOptions): DsvDocument;
  readonly name: string | undefined; // Datei in einer gepackten
  readonly text: string;
  readonly listenart: string | undefined;
  readonly version: string | undefined;
  lines(): Line[];
  elements(): DsvElement[]; // { line, name, fields, comment?, leadingComment?, fieldNames, field(name) }
  setField(line: number, field: string, value: string): void;
  /** Alle Änderungen oder keine. */
  setFields(edits: Iterable<FieldEdit>): void;
}
export interface FieldEdit {
  line: number;
  field: string;
  value: string;
}

export interface Diagnostic {
  code: DiagnosticCode;
  severity: 'error' | 'warning' | 'info';
  dataLost: boolean;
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
  readonly line: number | undefined;
  readonly value: string | undefined; // etwa die Version bei 'unsupported-version'
  readonly expected: string | undefined;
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
export const Datum: { parse(text: string): Datum }; // prüft den Kalender
export const Uhrzeit: { parse(text: string): Uhrzeit };
export const Strecke: { format(strecke: Strecke): string };
export const Wertungsklasse: {
  fromFields(typ: string, von: string, bis: string): Wertungsklasse; // 'JG', '2012', '0'
  toFields(klasse: Wertungsklasse): [typ: string, von: string, bis: string];
  format(klasse: Wertungsklasse): string;
};
// Ungültige Werte ergeben überall einen DsvError mit dem Code `invalid-input`.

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
  fromCode(code: string, version: Version): Technik;
};

// Helfer
export function gueltigeZeit(
  start: Ergebnisliste.Start | Ergebnisliste.Staffelstart,
): Zeit | undefined;
export function umfasst(klasse: Wertungsklasse, jahrgang: number): boolean | undefined;
export function index(liste: Ergebnisliste): ErgebnisIndex; // wettkampf(), starts(), staffeln(), wertung(), person()
export function index(liste: Wettkampfdefinitionsliste): DefinitionsIndex; // wettkampf(), wertung(), abschnitt(), wettkaempfe()
export function fuerVerein(
  liste: Ergebnisliste,
  kennzahl: Kennzahl,
  options?: { name?: string; language?: Language }, // name, wenn mehrere sich die Kennzahl teilen
): { liste: Ergebnisliste; diagnostics: Diagnostic[] } | undefined;
export function neueMeldung(
  ausschreibung: Wettkampfdefinitionsliste,
  angaben: Input<Pick<Vereinsmeldeliste, 'erzeuger' | 'verein' | 'ansprechpartner'>>,
): Vereinsmeldeliste;
```

### 9.1 Gleich aufgebaut, jeweils idiomatisch

Die Entsprechung folgt festen Regeln, damit niemand zweimal nachschlagen muss:

| Rust                                                             | TypeScript                                                                               |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `snake_case`                                                     | `camelCase`                                                                              |
| Methode am Modell: `ergebnisse.index()`                          | gleichnamige Funktion, Modell zuerst: `index(ergebnisse)`. Das Modell bleibt reines JSON |
| `read_as::<Ergebnisliste>(data)`                                 | `read(data, { expect: 'Ergebnisliste' })`                                                |
| `ReadOptions`, `WriteOptions`                                    | dieselben Angaben als Objekt                                                             |
| `Result` mit `ReadError`, `WriteError`, `EditError`, `PackError` | `DsvError`; `code` ist derselbe                                                          |
| `befund.message(Language::De)`                                   | Option `language`, der Text steht in `message`                                           |
| `reading.is_complete()`, `has_errors()`                          | `reading.complete`, `hasErrors`                                                          |
| `Option<T>`                                                      | Eigenschaft fehlt                                                                        |
| `dsv::vereinsmeldeliste::Person`                                 | `Vereinsmeldeliste.Person`                                                               |
| `Technik::Ruecken`                                               | `'ruecken'`                                                                              |
| `Disqualifiziert::Staffel`, `Position(3)`                        | `'staffel'`, `3`                                                                         |

### 9.2 Lesetyp und Eingabetyp

Beim Lesen ist jede Liste da, notfalls leer, und eine fehlende Angabe **fehlt**; `null`
kommt nicht vor. Beim Schreiben wäre diese Genauigkeit lästig. Der Eingabetyp wird
deshalb aus dem Lesetyp **abgeleitet**, nicht ein zweites Mal geschrieben:

```ts
type Skalar = string | number | boolean;
type Weglassbar<T> = {
  [K in keyof T]-?: undefined extends T[K] ? K : T[K] extends readonly unknown[] ? K : never;
}[keyof T];

/** Wie `T`, aber leere Listen dürfen fehlen und freiwillige Angaben auch `null` sein. */
export type Input<T> = T extends Skalar
  ? T
  : T extends readonly (infer E)[]
    ? readonly Input<E>[]
    : { [K in keyof T as K extends Weglassbar<T> ? never : K]: Input<T[K]> } & {
        [K in keyof T as K extends Weglassbar<T> ? K : never]?: Input<NonNullable<T[K]>> | null;
      };
```

Jedes gelesene Modell ist eine gültige Eingabe. Ein neues Feld erscheint von selbst in
beiden Typen. Die Umbenennung mit `as` ist wesentlich: Mit `Exclude` im Schlüssel, wie zuerst
entworfen, zeigen Editoren keine Doku-Kommentare mehr. Typtests halten fest, was die
Ableitung annimmt und ablehnt; ein weiterer Test fragt den Sprachdienst von TypeScript, was
er zu einem Feld anzeigt.

```ts
export interface Vereinsmeldeliste {
  listenart: 'Vereinsmeldeliste';
  erzeuger: Erzeuger;
  // …
  personen: Vereinsmeldeliste.Person[];
  losses: Loss[];
}
export namespace Vereinsmeldeliste {
  export interface Person {
    /** Kennung innerhalb dieser Meldung; Staffeln verweisen darauf. */
    id: number;
    /** Nachname, Vorname. */
    name: string;
    /** Sechsstellige DSV-ID; ohne Angabe schreibt die Bibliothek die vorgeschriebene `0`. */
    dsvId?: number;
    // …
    starts: Start[];
  }
}
```

Die Marken an `Zeit` und `Betrag` sind bewusst benannte Eigenschaften und kein
`unique symbol`: So sind die Typen beider Pakete miteinander verträglich, und der
Browser kann ein Modell verarbeiten, das der Server gelesen hat.

### 9.3 Ausschreibung lesen

```ts
import { readFile } from 'node:fs/promises';
import { read, umfasst, Technik } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

ausschreibung.meldeschluss; // { datum: '2027-01-03', uhrzeit: '18:00' }

// Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
for (const { nummer, strecke, technik, wertungen } of ausschreibung.wettkaempfe) {
  const klassen = wertungen
    .filter(({ geschlecht }) => geschlecht === 'weiblich' || geschlecht === 'gemischt')
    .map(({ klasse }) => umfasst(klasse, 2012));

  const passt = klassen.includes(true);
  if (!passt && !klassen.includes(undefined)) continue;

  const hinweis = passt ? 'passt' : 'Altersklasse bitte prüfen';
  console.log(`${nummer}: ${strecke.meter} m ${Technik.label(technik)}, ${hinweis}`);
}
```

### 9.4 Vereinsmeldung schreiben

```ts
import { neueMeldung, write, Zeit, type Input, type Vereinsmeldeliste } from '@schroeer-haren/dsv';

const meldung = {
  ...neueMeldung(ausschreibung, {
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    verein: { name: 'SV Musterstadt', kennzahl: '1234', landesverband: 9, nation: 'GER' },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  }),
  personen: [
    {
      id: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'weiblich',
      jahrgang: 2012,
      starts: [{ wettkampf: 1, meldezeit: Zeit.parse('32,10') }],
    },
    { id: 2, name: 'Berg, Mia', dsvId: null, geschlecht: 'weiblich', jahrgang: 2012 },
    { id: 3, name: 'Lang, Ida', geschlecht: 'weiblich', jahrgang: 2013 },
    { id: 4, name: 'Kurz, Eva', geschlecht: 'weiblich', jahrgang: 2013 },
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
          besetzung: [1, 2, 3, 4].map((person, i) => ({ position: i + 1, person })),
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
} satisfies Input<Vereinsmeldeliste>;

const datei = write(meldung, { version: 8 });

datei.name; //   '2027-01-10-Haren-SVMusterstadt-Me.DSV8'
datei.text; //   'FORMAT:Vereinsmeldeliste;8;\r\n…'
datei.pack(); // { name: '….DSV8z', bytes: Uint8Array }
```

### 9.5 Jemanden nachmelden

```ts
const { liste, version } = read(bytes, { expect: 'Vereinsmeldeliste' });

const datei = write(
  {
    ...liste,
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    personen: [
      ...liste.personen,
      {
        id: 5,
        name: 'Neu, Pia',
        geschlecht: 'weiblich',
        jahrgang: 2012,
        starts: [{ wettkampf: 1 }],
      },
    ],
  },
  { version, sequenceNumber: 2 },
);

datei.name; // '2027-01-10-Haren2-SVMusterstadt-Me.DSV8'
```

`losses` wandert mit `...liste` mit. War in der alten Datei etwas unlesbar, wirft
`write` deshalb auch hier.

### 9.6 Ergebnisse lesen, Bestzeiten entnehmen

```ts
import { gueltigeZeit, index, read, type Zeit } from '@schroeer-haren/dsv';

const { liste } = read(bytes, { expect: 'Ergebnisliste' }); // Protokoll oder Vereinsliste
const { bahnlaenge } = liste.veranstaltung;
const nachschlag = index(liste);

for (const person of liste.personen.filter((p) => p.verein.kennzahl === '1234')) {
  const bestzeiten = new Map<string, Zeit>();

  for (const start of person.starts) {
    const wettkampf = nachschlag.wettkampf(start.wettkampf);
    const zeit = gueltigeZeit(start);
    if (!wettkampf || zeit === undefined) continue;

    const { strecke, technik, ausuebung } = wettkampf;
    const disziplin = [bahnlaenge, strecke.meter, technik, ausuebung].join('/');
    const bisher = bestzeiten.get(disziplin);
    if (bisher === undefined || zeit < bisher) bestzeiten.set(disziplin, zeit);
  }
}
```

### 9.7 Fehler, Mängel, Versionswechsel

```ts
try {
  const { liste, diagnostics, complete } = read(bytes, { language: 'de' });
  for (const { line, message } of diagnostics) console.log(line, message);
  if (!complete) console.log('Nicht alles aus der Datei war lesbar.');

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

```ts
// Einen Mangel in einer fremden Datei beheben, sonst kein Byte ändern
const document = DsvDocument.parse(bytes);
document.setFields(
  document
    .elements()
    .filter((e) => e.name === 'KAMPFGERICHT' && e.field('vereinDesKampfrichters') === '')
    .map(({ line }) => ({ line, field: 'vereinDesKampfrichters', value: 'SV Musterstadt' })),
);
await writeFile('protokoll.dsv7', document.text);
```

```ts
// Eine Ausschreibung von DSV7 nach DSV8 bringen
const { liste: alt } = read(bytes, { expect: 'Wettkampfdefinitionsliste' });
const { liste: neu, changes } = convert(alt, { version: 8 });

changes;
// [
//   { kind: 'meaning-changed', path: 'meldegelder[0].art',
//     before: 'pauschale-je-meldung', after: 'pauschale-je-verein' },
//   { kind: 'input-needed', path: 'bankverbindung.kontoinhaber' },
// ]

if (neu.bankverbindung) neu.bankverbindung.kontoinhaber = 'SV Musterstadt';
write(neu, { version: 8 });
```

### 9.8 Im Browser, hier mit React

```tsx
import { useState } from 'react';
import { init, isDsvError, read, type Liste } from '@schroeer-haren/dsv';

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
brauchen kein `init`; sie sind reines TypeScript.

### 9.9 Ergebnisse eines Vereins aus dem Protokoll

```ts
import { fuerVerein, read, write } from '@schroeer-haren/dsv';

const { liste, version } = read(bytes, { expect: 'Ergebnisliste' });
const auszug = fuerVerein(liste, '1234'); // undefined, wenn der Verein nicht teilnahm
if (ergebnisse) write(ergebnisse, { version });
```

## 10. Hüllen für Node.js und Browser

`dsv-bridge` enthält sieben Funktionen und keine Fachlogik: `read`, `check`,
`write`, `convert`, `pack`, `document`, `document_set_fields`. Jede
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
- **Eingaben werden vor dem Übergeben geprüft.** `JSON.stringify` macht aus `NaN` und
  `Infinity` ein `null`, aus einer `Map` ein leeres Objekt und aus einem `Date` einen
  Text mit Zeitzone. Eine verrechnete Meldezeit würde so still zu „keine Zeit“. Der
  gemeinsame TypeScript-Code geht die Eingabe deshalb einmal durch und weist `NaN`,
  `Infinity`, `BigInt`, `Date`, `Map`, `Set`, Funktionen, Lücken in Listen, Kreisbezüge
  und einzelne Surrogate ab: `invalid-input` mit `path`, alle Stellen auf einmal.
- **Danach prüft `serde`** Feldnamen und Typen. Eine Liste, wo ein Objekt stehen muss, weist die
  Brücke vorher ab; `serde` nähme sie als Struktur an. Welche Felder Listen sind, steht in
  `dsv-bridge/src/json_path.rs` und wächst mit jedem Modell; auch diese Befunde tragen einen `path`. Den
  Pfad ermittelt die Brücke selbst aus der Fehlerstelle im JSON-Text. Der fertige Crate dafür,
  `serde_path_to_error`, machte ein Sechstel des nativen Codes aus.
- **Typen**: Die von napi-rs und wasm-bindgen erzeugten Deklarationen bleiben
  intern, sie kennen nur Zeichenketten. Öffentlich sind die Typen aus
  Abschnitt 4.2, für beide Fassungen dieselben Dateien.
- **Gleichheit**: Eine Testreihe läuft unverändert gegen beide Fassungen.

### 10.1 Node.js

- **ESM und CommonJS**: Der Code liegt einmal als CommonJS vor, der ESM-Einstieg
  reicht dieselben Namen weiter. So gibt es `DsvError` nur einmal. Geprüft mit
  `publint` und `attw`.
- **Synchron.** 1.x braucht für echte Dateien unter 65 ms. Eine asynchrone Fassung
  entsteht erst, wenn eine Messung sie verlangt; `JSON.parse` bliebe ohnehin im
  Hauptthread.
- **Bundler auf dem Server**: Native Module dürfen nicht eingebündelt werden. In
  Next.js gehört `@schroeer-haren/dsv` in `serverExternalPackages`; ohne den Eintrag
  scheitert `next build`. Mit ihm nimmt auch `output: 'standalone'` das native Modul mit.
- **Electron**: Hauptprozess und Fenster mit `nodeIntegration` laden die native Datei; sie muss
  außerhalb des `asar`-Archivs liegen. Ein gewöhnliches Fenster ist ein Browser. Die ersten beiden
  prüft `probes/umgebungen/`.
- **Nicht unterstützte Systeme** melden sich beim Laden mit `unsupported-platform`, der Liste der
  acht Ziele und dem Hinweis auf `@schroeer-haren/dsv/web`, das auch in Node.js ohne native Datei
  läuft.

### 10.2 Browser: welches WebAssembly?

|                        | `wasm32-wasip1-threads` über napi-rs                                                                                             | **`wasm32-unknown-unknown` mit wasm-bindgen** (gewählt) |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Besondere Kopfzeilen   | **ja**: gemeinsamer Speicher verlangt `Cross-Origin-Opener-Policy: same-origin` und `Cross-Origin-Embedder-Policy: require-corp` | nein                                                    |
| Folge für die Webseite | Eingebettete fremde Inhalte (Karten, Videos, Bilder) müssen mitspielen                                                           | keine                                                   |
| Laufzeit im Browser    | WASI-Nachbildung, emnapi, Worker                                                                                                 | eine kleine JS-Datei                                    |
| Hülle                  | dieselbe wie für Node.js                                                                                                         | eine zweite mit acht Zeilenpaaren                       |
| Threads                | ja, hier ohne Nutzen                                                                                                             | nein; der Kern braucht keine                            |

napi-rs erzeugt nur die Fassung mit Threads und schreibt, dass Browser ohne
abgeschottete Seite nicht unterstützt sind. Das wäre genau die besondere
Server-Einstellung, die es nicht geben soll. Weil die Übergabe aus JSON-Text
besteht, kostet die zweite Hülle fast nichts.

**Ein Paket für beides**, so entschieden am 23.12.2026; zuerst war ein eigenes Paket geplant. Der Import
ist damit überall derselbe, und bei npm ist nichts einzurichten. Der Preis: Bei der Installation
kommt beides mit. Ausgeliefert wird trotzdem nur ein Teil, dafür sorgen die Bedingungen in `exports`:

| Bedingung               | Wer sie nennt                                | Fassung     |
| ----------------------- | -------------------------------------------- | ----------- |
| `workerd`, `edge-light` | Cloudflare Workers, Vercel Edge              | WebAssembly |
| `browser` und `module`  | Vite, webpack, Turbopack, esbuild, Rollup    | WebAssembly |
| `browser` mit `require` | Jest mit jsdom, das in Node.js läuft         | nativ       |
| `import`, `require`     | Node.js, auch beim Darstellen auf dem Server | nativ       |
| Unterpfad `/web`        | jeder, der ausdrücklich WebAssembly will     | WebAssembly |

- **`init()` gibt es in beiden Fassungen**, in der nativen ohne Wirkung. Gemeinsamer Code braucht so
  keine Fallunterscheidung. Die Typen entstehen nur einmal.
- **Fehlt `init()`**, nennt die Meldung den Aufruf.
- **Edge-Umgebungen** verbieten das Übersetzen zur Laufzeit; `init` nimmt deshalb auch ein fertiges
  `WebAssembly.Module`, auch aus einer anderen JavaScript-Umgebung. In Next.js kopiert man `dsv.wasm`
  ins Projekt: `?module` hielte es sonst für einen Teil des Unterpfads, den `exports` nicht kennt.
- **In Node.js** lädt `/web` die mitgelieferte Fassung ohne Angabe einer Quelle.

**Laden ohne Einstellungen am Bundler.** Der übliche Weg über
`new URL('./dsv.wasm', import.meta.url)` scheitert im Entwicklungsmodus von Vite,
weil das Vorbündeln den Pfad verschiebt; Nutzer müssten das Paket ausnehmen.
Deshalb liegt das WebAssembly in einer eigenen JS-Datei, die `init()` mit `import()`
nachlädt: **erst mit gzip gepackt, dann als Base64**, ausgepackt mit `DecompressionStream`.
Base64 allein ließe sich schlecht packen und wüchse beim Übertragen um ein Drittel. Das
funktioniert überall, wo dynamische Importe funktionieren, und belastet den ersten
Seitenaufbau nicht. Wer die `.wasm`-Datei selbst ausliefern will, gibt sie an:

```ts
export function init(
  source?: string | URL | Response | BufferSource | WebAssembly.Module,
  options?: { retry?: boolean },
): Promise<void>;
```

Sie liegt dafür unter `@schroeer-haren/dsv/dsv.wasm` bei.

Beim Laden vergleicht `init()` die Version, die in der Datei steht, mit der des Pakets. Eine
veraltete selbst ausgelieferte Datei fällt so sofort auf.

**Fehler beim Laden:** `wasm-blocked`, wenn schon das kleinste gültige WebAssembly scheitert, sonst
`load-failed`. So hängt die Unterscheidung nicht am Wortlaut der Browser. Das gescheiterte Promise
bleibt bestehen: `use(init())` in React fragt bei jedem Rendern neu und liefe sonst endlos, ohne dass
eine Error Boundary griffe. Einen neuen Versuch verlangt man mit `{ retry: true }`. Eine andere
Quelle als die geladene ist ein Fehler.

**Nach einem Absturz** entsteht vor dem nächsten Aufruf aus demselben Modul eine neue Instanz.

**Größe.** Grenze: **350 KB (gzip)** für alles, was `init()` lädt, und 20 KB für den
Teil davor. Was die Größe treibt, steht in Abschnitt 13.6. Die CI bricht darüber ab. Übersetzt wird mit `opt-level = "z"`. `wasm-opt`
entfällt: Es verkleinert die Datei, vergrößert aber, was gepackt übertragen wird.

**Voraussetzungen.** Aktuelle Fassungen von Chrome, Edge, Firefox und Safari. Der
Import ist auch beim Rendern auf dem Server unschädlich, solange `init()` erst im
Browser läuft. Seiten mit strenger Content-Security-Policy brauchen
`'wasm-unsafe-eval'` in `script-src`; das verlangt der Browser für jedes
WebAssembly.

**Prüfung** (`browser.yml`, in jedem Pull Request). Die gemeinsame Testreihe aus `npm/tests` läuft
unverändert gegen das WebAssembly in Node.js. In Chromium, Firefox und WebKit wird jede Testdatei
gelesen, geprüft und geschrieben und mit der nativen Fassung verglichen; neue Listenarten sind von
selbst dabei. `examples/react` (Vite) und `examples/next` werden aus dem gepackten Paket gebaut, im
Entwicklungs- wie im fertigen Stand geöffnet und lesen eine Datei ein, ausgeliefert von
einem Server **ohne** COOP und COEP. Ein weiterer Lauf setzt eine strenge
Content-Security-Policy: Mit `'wasm-unsafe-eval'` muss alles laufen, ohne muss `init()`
mit dem verständlichen Code `wasm-blocked` scheitern.

## 11. Plattformen und Veröffentlichung

### 11.1 Acht Ziele auf normalen GitHub-Runnern

| Ziel                         | Bauen auf                              | Laden und testen auf                   |
| ---------------------------- | -------------------------------------- | -------------------------------------- |
| `x86_64-pc-windows-msvc`     | `windows-latest`                       | ebenda                                 |
| `aarch64-pc-windows-msvc`    | `windows-11-arm`                       | ebenda                                 |
| `x86_64-apple-darwin`        | `macos-15-intel` oder ein anderer Mac  | `macos-15-intel` oder `macos-26-intel` |
| `aarch64-apple-darwin`       | zusammen mit der Datei für Intel       | `macos-15`, `macos-26` oder `xcode-27` |
| `x86_64-unknown-linux-gnu`   | `ubuntu-24.04`, `--use-napi-cross`     | ebenda und in AlmaLinux 8 (glibc 2.28) |
| `aarch64-unknown-linux-gnu`  | `ubuntu-24.04-arm`, `--use-napi-cross` | ebenda und in AlmaLinux 8 (glibc 2.28) |
| `x86_64-unknown-linux-musl`  | `ubuntu-24.04`, `--cross-compile`      | dort in `node:22-`, `24-`, `26-alpine` |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm`, `--cross-compile`  | dort in `node:22-`, `24-`, `26-alpine` |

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
| Installierte Größe    | alle acht Dateien, mit zwei von vier Listenarten 9,1 MB      | eine Datei, gut 1 MB                                                                        |

Große Projekte teilen auf, weil ihre Binärdateien zweistellige Megabyte messen.
Diese Bibliothek ist ein kleiner Parser für Server und Kommandozeile; wenige
Megabyte wiegen acht zusätzliche Pakete nicht auf. Die Forderung aus #15, dass
niemand eine Version ohne ihre Binärdatei installiert, ist so von selbst erfüllt.

**Grenze:** 8 MB gepackt und 16 MB entpackt, für alle acht zusammen; `messen.yml` prüft sie. Zuerst
galten 5 und 12 MB, mit allen vier Listenarten sind es 5,6 und 13,1. Entschieden ist: Die
Grenze steigt, es bleibt bei **einem** Paket. Acht Plattformpakete müsste der Inhaber einzeln
bei npm einrichten, und ein paar Megabyte mehr stören eine Serveranwendung nicht. Ein späterer
Wechsel bliebe möglich, ohne dass Nutzer etwas ändern: `lader.cjs` müsste dann statt der Datei
neben sich das Plattformpaket nennen.

### 11.4 Was einmalig von Hand nötig ist

Nichts: Paket und Verknüpfung mit `release.yml` bestehen seit 1.x, auch die Vorversionen liefen
darüber. Müsste nach 11.3 doch aufgeteilt werden, legt der Inhaber jedes neue Paket einmal an und
verknüpft es mit `npm trust github <Paket> --file release.yml --repo schroeer-haren/dsv
--allow-publish`; das geht in einer Schleife.

### 11.5 Ablauf eines Releases

1. Ein Pull Request setzt die Version überall mit `node npm/scripts/version.mjs 2.0.0-beta.2`.
2. Ein GitHub-Release startet `release.yml`. Der Tag muss zur Version passen, das Kennzeichen
   „Vorversion“ zum Tag, und der Commit muss auf `main` liegen, bei einer Vorversion auch auf `v2`:

   ```bash
   gh release create v2.1.0 --title v2.1.0 --generate-notes
   gh release create v2.1.0-beta.1 --prerelease --latest=false --title v2.1.0-beta.1 --generate-notes
   gh release create v1.2.1 --target 1.x --latest=false --title v1.2.1 --generate-notes
   ```

3. Tag und Versionen vergleichen, alle Prüfungen des Kerns.
4. Acht Ziele und das WebAssembly bauen, daraus **ein** Tarball.
5. Genau diesen Tarball installieren, laden und testen: auf allen acht Systemen und
   in drei Browsern.
6. Der Job „Paket ist geprüft“ verlangt den Nachweis, dass jedes System genau diesen Tarball
   geladen hat.
7. Erst wenn alles grün ist, über OIDC mit Provenance veröffentlichen:
   Vorversionen unter `next`, fertige unter `latest`. Der Lauf prüft danach, worauf `latest` steht.
   Zurück geht es nie: 2.0.1 nach 2.1.0 hält er an.
8. Nach einer fertigen Version zieht `next` mit, damit dort keine ältere Beta stehen bleibt. Das geht
   über OIDC nur, wenn der Inhaber in der Verknüpfung bei npm „Allow npm dist-tag“ einschaltet
   (Vorgabe: aus). Sonst warnt der Lauf bloß und nennt den Befehl für die Hand.

**Wiederholen** immer nur den gescheiterten Job (`gh run rerun <Lauf> --failed` oder
`gh run rerun --job <Job>`), nie den ganzen Lauf: Er baute neu, und eine Datei mit anderem Inhalt
lehnt `veroeffentlichen.mjs` unter derselben Version ab. GitHub erlaubt das Wiederholen 30 Tage lang.

**Fehlt nur ein Runner**, steht der Job auf „cancelled“ mit dem Hinweis „not acquired by Runner“. Bei
2.0.0 traf es den Intel-Mac; `--failed` genügte, und der zweite Durchgang veröffentlichte dieselben,
schon gebauten Dateien. Seither gibt es für jeden Schritt auf macOS mehrere Versuche.

**GitHub zeigt das Release sofort, npm erst nach dem Lauf**, bei 2.0.0 gut eine halbe Stunde später.
Ankündigen sollte man es deshalb erst, wenn `npm view @schroeer-haren/dsv dist-tags` die Version nennt.

**Korrekturen an 1.x** kommen aus dem Zweig `1.x`, dessen `release.yml` nur Tags von 1.x annimmt und
unter `latest-1` veröffentlicht. `latest` bleibt so auf 2.x.

**Probelauf:** Ein Push auf `release-probe/…` spielt alles bis `npm publish --dry-run` durch. Er
hat kein Recht, sich bei npm anzumelden; das hat nur der Job eines Releases.

### 11.6 Vorschlag: Freigabe vor dem Veröffentlichen

Noch nicht eingerichtet, entscheiden muss der Inhaber. Heute genügt Schreibrecht, um zu
veröffentlichen: mit einem Release oder mit einer geänderten `release.yml` auf einem Zweig
`release-probe/…`. Zwei Einstellungen im Repository änderten das:

- **Umgebung `npm`** mit einer Person, die jede Veröffentlichung freigibt, und nur für Tags `v*`.
  Der Job bekäme `environment: npm`, ebenso die `release.yml` auf `main`. Bei npm gehört die
  Umgebung dann auch in die Verknüpfung, sonst gälte die Sperre nur auf GitHub. Reihenfolge:
  Umgebung anlegen, Dateien auf beiden Zweigen ändern, zuletzt die Verknüpfung.
- **Regel für Tags `v*`**: Nur der Inhaber legt sie an, niemand verschiebt oder löscht sie. Sonst
  ließe sich ein geprüfter Tag vor der Freigabe auf einen anderen Commit setzen.

## 12. Nachweis: Gleichheit, Norm, Robustheit, Leistung

**Gleichheit mit 1.2.0.** `cargo xtask compare` liest jede Datei aus `fixtures/`
und zusätzlich aus dem Schema erzeugte Dateien mit beiden Fassungen. Beide Seiten
schreiben eine neutrale JSON-Form, verglichen wird Wert für Wert:

- `Document`: dieselben Bytes, dieselben Felder je Zeile.
- Modell: jeder Wert des alten Graphen, über eine Zuordnungstabelle.
- Befunde: Code, Stufe, Zeile, über dieselbe Tabelle.
- Rundreise: Lesen, Schreiben, Lesen ergibt **je Listenart** dasselbe Modell, für jede
  Datei ohne Verluste und Fehler. Eine Datei mit einem unlesbaren Wert lässt sich nicht
  schreiben; ein Test verfälscht dazu jedes Feld einmal.
- Schreiben: `buildVereinsmeldeliste` und `write` liefern für dieselbe Meldung
  dieselben Bytes; für die übrigen Listen dieselben Werte nach erneutem Lesen.

Gewollte Abweichungen stehen einzeln in `docs/migration-2.md` und als Liste im
Vergleich. Jede nicht gelistete ist ein Fehler. Heute bekannt: Bezugsprüfungen auch
beim Lesen, zwei Personen bei widersprüchlicher Kennung, DSV6 und fehlendes `FORMAT`
als Fehler statt als Befund `fatal`, umbenannte Codes, Zeilenende immer CRLF, DSV8-Felder
in DSV7 als Fehler statt still weggelassen.

**Übereinstimmung mit der Norm.** Der Vergleich mit 1.2.0 fände einen Lesefehler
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

**Unabhängiger Prüfmaßstab.** Neben dem Repository entsteht eine Regelliste aus beiden Normen
mit gültigen und ungültigen Beispielen, dazu ein Prüfprogramm, das sie auf eine beliebige
Umsetzung anwendet. `cargo xtask adapter` beantwortet dessen Anfragen: eine JSON-Zeile hinein,
eine heraus, mit den Methoden `info`, `lesen`, `schreiben`, `rundlauf`; `dateiname`, `packen`,
`entpacken` und `bauen` folgen mit Paket 5. Regeln und Normtexte bleiben außerhalb des
öffentlichen Repositorys. Der Schreiber ordnet Zeilen und setzt Unterlassungswerte ein; ein
Vergleich muss das wie eine gleiche Datei werten.

Offen bleibt, was kein Test zeigt: Es gibt weder eine echte DSV8-Datei noch eine
echte Vereinsergebnisliste im Bestand. Eine geschriebene DSV8-Meldung sollte vor
2.0.0 in einem fremden Programm eingelesen werden.

**Robustheit.** `cargo fuzz` mit vier Zielen: `Document` (dieselben Bytes heraus),
`read` (kein Absturz, begrenzter Speicher), ZIP, `write` (was geschrieben wird,
liest sich ohne `error` und mit gleichem Modell). Startbestand sind die Fixtures.
Es läuft wöchentlich und vor jedem Release, nicht im Pull Request. Dazu
Eigenschaftstests mit `proptest`, die in jedem Lauf dabei sind. Ungeprüfte Indexzugriffe und `unwrap` verbietet
Clippy im Kern.

**Leistung.** Gemessen werden Zeit und Speicher an der größten echten Datei und an
50 MB, jeweils Kern allein, Hülle ohne `JSON.parse` und ganzer Aufruf, in Node.js
und im Browser, gegen 1.2.0. Zugesagt wird nur: Der ganze Aufruf in Node.js ist bei
echten Dateien nicht langsamer als 1.x. Eine Zahl kommt erst nach der Messung in die
README.

## 13. Umsetzung in neun Paketen

```
P1 ─┬─ P2 ─┬─ P4 ─┬─ P5 ─┬─ P7 ── P8 ── P9
    └─ P3 ─┘      └─ P6 ─┘
```

Alles entsteht auf dem Zweig `v2` (Abschnitt 3.3). Parallel laufen P2 mit P3 und P5 mit
P6. P2 und P3 berühren verschiedene Dateien:

| Paket | Ändert                                                                                                                 | Benutzt, ohne es zu ändern               |
| ----- | ---------------------------------------------------------------------------------------------------------------------- | ---------------------------------------- |
| P2    | `schema/codes.rs`, neue Dateien in `schema/`, `list_def` in `schema/list.rs`, `tooling.rs`, `crates/xtask/src/main.rs` | `FieldType`, alle Werttypen aus `value/` |
| P3    | `document/`, `value/`, `fuzz/`, `npm/shared/src/values.ts`, `DsvDocument` in `api.ts` und in der Brücke                | `FieldType`, `list_def`                  |

`schema/field.rs`, `schema/macros.rs` und die Signaturen in `value/` sind die Naht. Wer dort
etwas ändern muss, stimmt es ab. Einen neuen Datentyp legt P3 in `value/` an. P7 kann beginnen, sobald P5 oder P6 ein Modell liefert. Der Umfang ist relativ zu
verstehen: klein (S), mittel (M), groß (L).

| Paket                                        | Umfang | Inhalt                                                                                                                                                                                                                                                                             | Fertig, wenn                                                                                                                                                                          |
| -------------------------------------------- | ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **P1 Senkrechter Schnitt**                   | L      | Zuerst die Beispiele aus Abschnitt 8 und 9 als Tests in beiden Sprachen, die noch fehlschlagen dürfen. Dann ein schmaler Weg durch alle Schichten: eine echte Wettkampfergebnisliste und eine synthetische Vereinsergebnisliste vom Lesen bis zum TypeScript-Typ; Workspace und CI | Jede Zeile in Abschnitt 13.1 ist gemessen und entschieden; das Ergebnis steht in diesem Dokument                                                                                      |
| **P2 Schema**                                | M      | Alle Elemente und Codes aus 1.2.0 übertragen, Formatreferenz                                                                                                                                                                                                                       | Feld für Feld gleich 1.2.0; erneutes Erzeugen ändert nichts                                                                                                                           |
| **P3 Dokument und Werttypen**                | M      | Lexer, `Document`, `set_field(s)`, `Zeit`, `Datum`, `Uhrzeit`, `Betrag`, `Wertungsklasse`                                                                                                                                                                                          | Alle Fixtures bytegleich; Änderungen treffen nur ihr Feld; eine Stunde Fuzzing ohne Fund                                                                                              |
| **P4 Befunde und Verluste**                  | M      | Feldprüfungen, Codes, Texte de/en, `losses`, Grenzen                                                                                                                                                                                                                               | Befunde gleich 1.2.0 über alle Fixtures; jedes verfälschte Feld ergibt einen Verlust oder einen Fehler                                                                                |
| **P5 Vereinsmeldeliste**                     | L      | Modell, Lesen, Schreiben, Bezugsregeln, Setzer, Dateiname, ZIP                                                                                                                                                                                                                     | Testfälle zu `build…`, `check…`, Dateiname und ZIP übertragen; Bytes gleich `buildVereinsmeldeliste`; Beispiele 8.2 und 8.3 grün                                                      |
| **P6 Ausschreibung, Ergebnisse, Umwandlung** | L      | Beide Modelle, `index`, `fuer_verein`, `neue_meldung`, `convert`                                                                                                                                                                                                                   | Werte aller echten DSV7-Dateien gleich 1.2.0; Rundreise je Listenart; beim Wechsel der Art und der Version wird jede verlorene Angabe gemeldet; Beispiele 8.1, 8.4 und 8.7 grün       |
| **P7 Node.js und erste Vorversion**          | L      | Brücke, native Hülle, Eingabeprüfung, `Input<T>`, ESM und CommonJS, volle Matrix, `release.yml`, Migration                                                                                                                                                                         | Beispiele aus Abschnitt 9 grün; jedes Feld trägt Doku; `compare` ohne ungelistete Abweichung; Tarball besteht auf allen acht Systemen; `2.0.0-beta.1` veröffentlicht, `v2` auf `main` |
| **P8 Browser**                               | M      | wasm-Hülle, `init`, eigenes Paket (später zusammengelegt, 10.2), Beispiel mit Vite und React                                                                                                                                                                                       | Gemeinsame Testreihe grün in drei Browsern ohne COOP und COEP; Beispiel läuft ohne Bundler-Einstellungen; CSP-Fall geprüft; Größengrenzen eingehalten; Vorversion veröffentlicht      |
| **P9 Abnahme und 2.0.0**                     | M      | Normprüfung aus Abschnitt 12, langes Fuzzing, Umstellung von SwimDesk auf die Vorversion                                                                                                                                                                                           | `docs/conformance.md` vollständig; dessen Dateien gleichen denen aus 1.2.0; keine offenen Fehler; 2.0.0 als `latest`                                                                  |

Aus der Prüfung der Pakete 1 und 2 kommt hinzu:

- **P7:** `read`, `check` und `write` weisen falsche Eingabetypen als `invalid-input` ab, etwa
  `null`; `ArrayBuffer` wird angenommen. Heute endet beides als `internal`. `Diagnostic` und
  `DsvErrorCode` entstehen aus Rust, und eine gemeinsame Wertetabelle prüft, was es in beiden
  Sprachen gibt (`umfasst`, `gueltigeZeit`, `Zeit`).
- **P8:** Nach einem Absturz des WebAssembly legt die Hülle vor dem nächsten Aufruf eine neue
  Instanz an, wie in Abschnitt 10 zugesagt.

Die übertragenen Tests aus 1.x stehen in einer Liste (Datei, Fall, neuer Ort oder Grund
des Wegfalls), die mit P5 bis P7 abgearbeitet wird.

### 13.1 Was Paket 1 entschieden hat

Jede Annahme, auf der der Entwurf ruht, hatte eine Messung und eine vorher festgelegte
Folge. Gemessen wurde auf GitHub-Runnern (`ubuntu-24.04`, x64, Node.js 26) mit der größten
echten Datei (915 KB, 1.118 Personen), als Median aus 50 Läufen nach dem Aufwärmen, gegen das
damals aktuelle 1.1.0. Seither vergleicht `messen.yml` gegen 1.2.0. Die Vergleiche mit
`#[napi(object)]` und TOML waren einmalige Messungen; ihr Code ist nicht im Repository.

| Frage                            | Gut, wenn                                                                                                                                                            | Gemessen                                                                                                                                                                                                                                     | Entscheidung                                                                    |
| -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| Übergabe als JSON (2.3)          | ganzer Aufruf höchstens so lange wie Lesen und Projizieren in 1.1.0                                                                                                  | 24 ms gegen 63 ms, also 0,39-mal so lange; bei 177 KB 4,4 gegen 9,6 ms. `#[napi(object)]` ist nicht schneller, siehe unten                                                                                                                   | **JSON**, wie entworfen                                                         |
| Gemeinsames Ergebnismodell (2.2) | Lesen, Schreiben, Lesen ergibt je Listenart dasselbe Modell; beim Wechsel der Art wird jede verlorene Angabe gemeldet; höchstens drei Felder gelten nur für eine Art | Rundreise gleich bei 51 Protokollen und 4 Vereinslisten; weitere 29 lassen sich wegen eigener Mängel nicht schreiben. Beim Wechsel wird jede Angabe ohne Platz mit Pfad gemeldet. **Ein** Feld gilt nur für eine Art: die Klasse der Staffel | **ein Modell**                                                                  |
| Schema als Makro (2.1)           | die drei Bedingungen aus 2.1 sind erfüllt                                                                                                                            | Tippfehler: acht von acht an der richtigen Stelle; `elements!` 74 Zeilen; rust-analyzer schlägt die Felder samt Typ vor. Ein neues Feld in der Tabelle übersetzt erst, wenn Leser und Schreiber es behandeln                                 | **Makro**, umgebaut (Abschnitt 2.1)                                             |
| Laden im Zielcontainer           | Next.js 16 mit Node 26 in `node:26-slim`: `next build` und eine Route, die eine Datei liest, laufen allein mit `serverExternalPackages`                              | läuft mit `next start` und mit `output: 'standalone'`; ohne den Eintrag scheitert `next build`                                                                                                                                               | **wie entworfen**                                                               |
| Größe nativ (11.3)               | alle acht zusammen höchstens 5 MB gepackt, 12 MB entpackt                                                                                                            | 4,0 MB gepackt, 9,1 MB entpackt, mit zwei von vier Listenarten. Hochgerechnet auf alle vier: 5 bis 6 und 12 bis 14 MB                                                                                                                        | **ein Paket, unter Vorbehalt**: nach Paket 6 neu messen                         |
| Größe im Browser (10.2)          | höchstens 300 KB mit gzip                                                                                                                                            | 213 KB, mit zwei von vier Listenarten; hochgerechnet 270 bis 330 KB                                                                                                                                                                          | **wie entworfen**, gepackt vor Base64                                           |
| WebAssembly ohne Threads (10.2)  | derselbe Kern liest dieselbe Datei in Chromium mit gleichem JSON wie nativ                                                                                           | gleich bei drei Dateien, ohne COOP und COEP (`crossOriginIsolated` ist `false`)                                                                                                                                                              | **wie entworfen**                                                               |
| Typen aus Rust (4.2, 9.2)        | Marken, Namensräume, Doku und `Input<T>` kommen im Editor richtig an                                                                                                 | ja, geprüft mit Typtests und dem Sprachdienst von TypeScript; `Input<T>` brauchte eine andere Form (Abschnitt 9.2)                                                                                                                           | **aus Rust**, `xtask` ordnet sie in Namensräume und kürzt Rust-Beispiele heraus |

**Übergabe im Einzelnen**, alles gleich übersetzt (`opt-level = 3`), die größte und eine kleinere
echte Datei. Der native Weg enthält keine Befunde und ist damit eher im Vorteil:

| Weg                                     | 915 KB   | 177 KB |
| --------------------------------------- | -------- | ------ |
| 1.1.0, lesen und projizieren            | 63 ms    | 9,4 ms |
| Kern allein                             | 10–12 ms | 1,8 ms |
| Kern, JSON erzeugen und übergeben       | 12–14 ms | 2,3 ms |
| **`read()` ganz, JSON als Text**        | 18–20 ms | 3,6 ms |
| JSON als Bytes, erst in JavaScript Text | 20–22 ms | 3,6 ms |
| `#[napi(object)]`                       | 26–29 ms | 5,0 ms |

**Größe gegen Tempo.** Gebaut wird nativ mit `opt-level = "s"`: ein Fünftel kleiner als `3`, und
`read()` braucht 24 statt 19 ms. `z` spart nur weitere 6 Prozent und kostet 32 ms. Der eigene
Pfadfinder statt `serde_path_to_error` spart 8 Prozent (Abschnitt 10). In Chromium dauert
`read()` mit `z` 31 ms, `init()` 28 ms.

**Prüfprogramm.** Gegen die Regelliste aus Abschnitt 12 bestehen die beiden Ergebnislisten 1.344
von 1.572 geprüften Regeln, 1.1.0 bestand 1.310. Zeilenfolge und eingesetzte
Unterlassungswerte zählten dabei als gleich. Was fehlt, sind vor allem Hinweise beim Lesen:
Formate wie die Länge der DSV-ID und die Form des Nationenkürzels, Bezüge auf Zeilen, die
erst später kommen, und bloße Wiederholungen. Das kam mit
Paket 4 (Abschnitt 13.3).

Zwei Folgerungen für die nächsten Pakete:

- **Die Codegröße ist ein Budget.** Das Lesen von JSON kostet je Struktur mehr als das Lesen
  der DSV-Zeilen. Neue Abhängigkeiten in Kern und Brücke misst `messen.yml`, bevor sie bleiben.
- **`none` im Schema trägt die Verlustregel.** Ein Feld, für dessen leeren Wert die Norm eine
  eigene Schreibweise hat, braucht `none(…)`. Fehlt es, wird aus einer Lücke still eine Aussage.

### 13.2 Was Paket 3 ergeben hat

**Vergleich mit 1.2.0 aus npm** (`npm/tests/vergleich.ts`, in jedem Lauf): 172 Dateien mit
259.525 Zeilen, 300.000 zufällige Zeilen aus Klammern, Trennzeichen und Leerraum und gut 66.000
Zeiten, Tage und Uhrzeiten, echte und verfälschte. Beträge deckt die gemeinsame Tabelle ab,
dazu sind alle 1.204 echten lesbar. Vier Abweichungen sind gewollt, jede andere ist ein Fehler:

1. Ein einzelnes CR beendet die Zeile, `\r\r\n` ebenso. In 1.2.0 gehört das CR zum Inhalt.
2. Leerraum hinter dem letzten Semikolon ergibt kein zusätzliches leeres Feld.
3. Steht vor dem ersten Semikolon U+2028 oder U+2029, wird ein Element hinter einem Kommentar
   trotzdem gelesen.
4. Hinter einem Kommentar zählt die Schreibweise des Elementnamens nicht (seit Paket 4).

**Gleiches Verhalten in beiden Sprachen** sichert eine Tabelle,
`crates/dsv/tests/werte.json`, die Rust, TypeScript und der Vergleich mit 1.2.0 lesen.

**Speicher:** `DsvDocument` schickt den Text nicht mehr zurück und zählt Zeilen ohne Element
nicht auf. 10 MB Leerzeilen scheiterten vorher. Jetzt wächst der Speicher des Prozesses
(`rss`, Node.js 26, Linux) durch `parse`, `elements()` und `text` um rund 31 MB, gemessen in
`npm/tests/document.ts`. `lines()` ist darin nicht enthalten: Es legt je Zeile ein Objekt an,
bei zehn Millionen Zeilen zusammen gut 500 MB.

**Für 2.0 festgelegt:** Ein `DsvElement` ist eine Kopie, deren Angaben `structuredClone` und
`postMessage` überstehen; `field(name)` steht am Prototyp und bleibt dabei zurück. Seine
`fieldNames` sind eingefroren. Eingaben sind `Uint8Array`, `ArrayBuffer` und Text; alles andere
ergibt `invalid-input`. Zeilen, die mit `(*` beginnen und nicht eindeutig sind, heißen
`LineKind::MalformedComment` und `'malformed-comment'`.

### 13.3 Was Paket 4 ergeben hat

**Befunde gegen 1.2.0** (`npm/tests/befunde.ts`, in jedem Lauf): 137 echte Dateien in DSV7,
verglichen nach Zeile, Element, Feld, Code und Schwere. Alle 328 Befunde aus 1.2.0 gibt es auch
hier. Die fünf übrigen der 142 Dateien sind DSV6 und in Version 2 ein `ReadError`. Neu sind, jeder
mit Zahl im Test:

- Finals in Meldelisten: 170 Hinweise in 8 Dateien. Die Norm nennt diese Art dort nicht.
- `implausible-value`: 12 fünfstellige DSV-IDs und 25-mal die Nation `DK`.
- `repeated-row`: ein Hinweis je Datei und Element, 69 insgesamt.
- 9 Plätze mit `0` ohne Grund.
- Eine Wertung zu einem Wettkampf, den es nicht gibt, steht zusätzlich als `row-skipped` da: Sie
  hat keinen Platz im Modell.

**Jedes Feld aller vier Listen** wird in `crates/xtask/tests/felder.rs` einmal verfälscht und
einmal geleert, auch ohne Modell. Beides ergibt einen Fehler, oder der Text bleibt stehen, oder
es gilt der Unterlassungswert.

**Die vier Fälle, die Paket 1 trotz Regelverstoß schrieb:**

| Fall                                             | Entscheidung     | Grund                                                                                                                                                                                                     |
| ------------------------------------------------ | ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Finale ohne Qualifikation                        | bleibt Warnung   | 36 Wettkämpfe in vier echten Protokollen und 22 in zwei echten Ausschreibungen. Direkte Finals haben keinen Lauf, der davor lag.                                                                          |
| Wertung zu Aus- und Nachschwimmen (Vereinsliste) | bleibt erlaubt   | Die Norm widerspricht sich: Jedes Ergebnis nennt eine Wertung, auch das eines Ausschwimmens. Ohne die Wertung ließe es sich nicht schreiben.                                                              |
| Unvollständige Staffel                           | **jetzt Fehler** | Die Norm verlangt alle oder keins, und keine echte Datei weicht ab. Wer die Namen nicht kennt, lässt die Besetzung leer. Beim Lesen bleibt es eine Warnung.                                               |
| Verein nicht in der Liste                        | bleibt Warnung   | Die Zeile nennt Name und Kennzahl selbst, es geht also nichts verloren und nichts ist mehrdeutig. Keine echte Datei enthält den Fall; die frühere Angabe von 1.753 Zeilen ließ sich nicht nachvollziehen. |

**Kommentare:** Hinter einem Kommentar zählt die Schreibweise des Elementnamens nicht mehr. Steht
dort erkennbar ein Element, das wegen unklarer Klammern nicht gelesen wird, steht die Zeile in
`losses`. Schließt die äußere Klammer erst am Zeilenende, ist alles gestrichen und bleibt
Kommentar.

**Prüfprogramm, unveränderte Fassung.** Ein Zwischenstand von Paket 4 besteht 526 von 2.769
geprüften Regeln: 480 der 534 Regeln zur Ausschreibung und 46 allgemeine. Das Programm vergleicht
geschriebene Dateien Zeichen für Zeichen. Weil das Modell Zeilen ordnet und
Unterlassungswerte einsetzt, scheitern daran alle Regeln der beiden Ergebnislisten; bei der
Meldeliste fehlen `bauen` und der Dateiname (Paket 5). An etwas anderem scheitern 190 Regeln.
Danach kamen Hinweise auf Verweise vor ihrem Ziel in den Ergebnislisten dazu; der Lauf auf dem
Endstand steht aus. Offen sind vor allem:

- Reihenfolge beim Schreiben von Ausschreibung und Meldeliste: Sie stellt erst das Modell her.
- Plausible Klassengrenzen: vertauschte Jahrgänge, `AK;2010`, `JG;10`, Staffeln ohne `+`.
- Gemischte Wettkämpfe ohne Zahl der Teilnehmenden, ein Nachweiszeitraum, der vor seinem Beginn
  endet, und Zwischenzeiten jenseits der Strecke.

**Gemessen** (`messen.yml`, gegen 1.2.0): Alle acht Ziele bauen, auch macOS ARM, zusammen 10,2 MB
und 4,5 MB gepackt. Im Browser lädt `init()` 241 KB. `read()` brauchte 0,54 bis 0,64 der Zeit von
1.2.0 und `write()` 1,09. Nach einer Nacharbeit sind es 0,43 bis 0,56 und 0,68, vor Paket 4 waren
es 0,48 bis 0,54 und 1,05. Das Schreiben war schon seit den Korrekturen an Paket 1 langsam: Die
Prüfung der Eingabe baute zu jeder Angabe einen Pfad als Text und sah nach jedem Zeichen nach
falschen Listen. Seither prüft `probes/bench.mjs` für beide Wege eine Grenze.

### 13.4 Was Paket 5 ergeben hat

**Eine Eingabe statt zweier.** `buildVereinsmeldeliste` hatte eigene Eingabetypen neben denen zum
Lesen. Jetzt ist das gelesene Modell auch die Eingabe. In Rust verlangt `new`, was die Norm
verlangt, alles Weitere kommt mit gleichnamigen Methoden dazu; in TypeScript ist es ein
Objekt vom Typ `Input<Vereinsmeldeliste>`. Beide nennen zu jedem Fehler den Pfad.

**Bewusst anders als 1.2.0:**

- Eine Angabe, die es erst ab DSV8 gibt, ist in DSV7 ein Fehler (`not-in-version`), wenn sie
  verloren ginge: das Geschlecht von Kampfrichtern und Trainern und eine erteilte Lastschrift.
  1.2.0 ließ sie still weg. `lastschrift: false` ist zulässig, denn ohne das Feld gilt dasselbe.
- Zwischenlauf und Finale dürfen im Modell stehen, denn echte Meldelisten führen sie. 1.2.0
  lehnte sie beim Bauen ab. Eine Meldung darauf lehnt auch Version 2 ab.
- Fehlt einem Kampfrichter die Nummer, vergibt der Schreiber die nächste freie.
- Eine fehlende Zahl der Teilnehmenden bleibt leer. Bei einem gemischten Wettkampf ist das ein
  Fehler: Das leere Feld hieße Einzelwettkampf, und den nennen echte Dateien dort ausdrücklich.
- Die Listenart in anderer Schreibweise ergibt eine Warnung.
- Eine DSV-ID unter 100000 lehnt `write` ab, auch eine mit führender Null. Aufgefüllt sähe eine
  vertippte ID richtig aus und könnte jemand anderem gehören. In den Ergebnislisten bleibt sie
  unverändert stehen, mit einer Warnung.

**Verglichen mit 1.2.0** (`npm/tests/meldung.ts`, in jedem Lauf): dieselben Bytes wie
`buildVereinsmeldeliste` in beiden Versionen, dieselben Zeilen für alle 34 echten Meldelisten, und
bei 8.000 zufällig veränderten Dateien nimmt Version 2 an, was 1.2.0 ablehnt, nur in einem
Fall: Steht die zweite Nationalität ohne die erste da, rückt sie beim Lesen mit einer Warnung auf.

**Gemessen** (`messen.yml`): Mit drei von vier Listenarten lädt `init()` im Browser 303 KB, die acht
nativen Dateien haben 12,4 MB, gepackt 5,4 MB. Damit waren die ersten Grenzen überschritten; sie
sind jetzt 350 KB (Abschnitt 10.2), 16 und 8 MB (Abschnitt 11.3). Paket 8 sucht nach Einsparungen
für den Browser. `read()` braucht 0,40 bis 0,48 der Zeit von 1.2.0, `write()` 0,74.

**Prüfprogramm:** Bei der Meldeliste bestehen in DSV8 276 von 280 Regeln, in DSV7 265 von 269. 1.2.0
bestand 275 und 264.

**Warnungen für Verdächtiges**, das die Norm nicht verbietet: Eine Person startet in einem
Einzelwettkampf eines anderen Geschlechts, zwei Personen haben dieselbe DSV-ID, zwei Staffeln
dieselbe Mannschaftsnummer im selben Wettkampf. Die doppelte DSV-ID steht so in drei der 34
echten Meldelisten, jedes Mal bei verschiedenen Personen.

**Der Dateiname verhindert keine Datei.** Bleibt von Ort oder Verein kein lateinisches Zeichen
übrig, steht dort `Ort` und die Kennzahl oder `Verein`, dazu eine Warnung mit dem echten Namen.

**Falsche Eingaben** erklärt die Brücke in der Sprache des Aufrufs und mit einem Hinweis, etwa auf
`Zeit.parse`. `invalid-input` nennt alle Stellen mit falscher Form auf einmal, höchstens 50, und
dazu, was an den übrigen Angaben fachlich falsch ist: Jede kaputte Angabe bekommt einen Ersatzwert,
und das Lesen beginnt von vorn (`dsv-bridge/src/repair.rs`). Was von einem Ersatzwert herrühren
kann, etwa ein Verweis ins Leere, bleibt weg. Ein Test setzt an jede Stelle zweier Modelle neun
falsche Werte und verlangt, dass ein zweiter Fehler sichtbar bleibt. Doppelte Einträge nennen den Start oder die Stelle in der Besetzung.

Verweise, doppelte Einträge und Regeln über mehrere Angaben warten bis zum nächsten Aufruf; das
sagt der Hinweis `checks-skipped`.

**Ein Kommentar am Wettkampf** steht als `kommentar` im Modell. Für den Namen einer Sonderform hat
die Norm kein Feld; 24 der 31 echten Ausschreibungen beschreiben ihre Wettkämpfe hinter der Zeile.
Die Norm erlaubt Kommentare „innerhalb einer Datei“, solange sie in einer Zeile bleiben; wo in der
Zeile, sagt sie nicht. Geschrieben wird er nur, wenn er angegeben ist. Ein Semikolon, `(*`, `*)` und
Steuerzeichen lehnt `write` ab, weil sie die Zeile für andere Programme verändern könnten. Beim
Lesen werden sie mit der Warnung `forbidden-character` ersetzt: Was gelesen ist, soll nicht an
einer Bemerkung scheitern. `neue_meldung` übernimmt den Kommentar nicht.

**Gepackte Dateien** erkennen `read` und `Document` am Inhalt; `unpack` gibt Namen und Text heraus.
Jeder Grund, aus dem das scheitert, hat seinen eigenen Code: `archive-damaged`,
`archive-encrypted`, `archive-unsupported`, `archive-file-count`, `archive-file-name`,
`archive-nested` und `too-large`. Einzelheiten stehen am `DsvError` in denselben Feldern wie an einem
Befund: `line`, `value` und `expected`, etwa die gefundene Version. Gelesen wird auch eine gepackte
DSV7-Datei, geschrieben nicht: Die Norm erlaubt das Packen erst seit DSV8. Der Name darf höchstens
255 Bytes haben und keine Zeichen, die die Schreibrichtung ändern.

**Größe.** Jede Datei darf höchstens 16 MiB haben, bei einer gepackten zählt der Inhalt, nach der
Angabe und nach der tatsächlichen Menge. `maxBytes` ändert die Grenze.

**Datenschutz.** Werte aus der Datei können Namen und DSV-IDs enthalten. `value` hat höchstens 200
Zeichen, ein Satz nennt höchstens 40 davon. Für Protokolle unbedenklich sind nur `code`, `path` und
`line`.

### 13.5 Was Paket 6 ergeben hat

**`convert` errät nichts.** Je Liste stehen nur die Angaben im Code, die eine Version anders
versteht oder nicht kennt. Alles Übrige fragt es beim Schreiber der Zielversion ab. Ein neuer Code
erscheint so von selbst im Bericht.

**Entschieden:**

- `neue_meldung` übernimmt Vorläufe und Entscheidungen, denn auf Zwischenläufe und Finals meldet
  niemand. Ist die Art unbekannt, kommt der Wettkampf mit, und `write` verlangt sie. Verluste gehen
  mit über, außer sie betreffen nur einen Lauf, der fehlt.
- Ein Meldeschluss mit unlesbarer Uhrzeit behält sein Datum, etwa bei `24:00`.
- Beträge wie `5`, `5,0` und `5.00` werden mit Warnung gelesen und immer als `5,00` geschrieben.
  `1.234` bleibt ein Verlust, denn der Punkt kann Tausender trennen.
- Ein Jahrgang `12` ist beim Lesen eine Warnung und beim Schreiben ein Fehler, in jeder Liste.
- Unwahrscheinliches ist in beiden Richtungen eine Warnung: Klassen von `E` bis `A` oder `30` bis `25`, eine Pflichtzeit von 0, eine Wertung für Frauen in einem Wettkampf für Männer und ein
  Meldeschluss nach dem letzten Abschnitt. Fehlt die Zahl der Teilnehmenden, obwohl eine Wertung auf
  eine Staffel deutet, gibt es einen Hinweis. Keine der 31 echten Ausschreibungen ist betroffen.
- Vertauschte Jahrgänge gelten und stehen im Modell, wie sie dastehen. Echte Dateien tun das
  hundertfach; gemeldet wird es einmal je Liste (`swapped-bounds`). `write` nennt den ältesten
  zuerst, die Bedeutung bleibt gleich. Nur die Meldeliste lehnt sie bei Staffelklassen ab, wie schon
  1.2.0.
- Beide Ergebnislisten prüfen Wettkämpfe und Klassen mit demselben Code wie die Ausschreibung
  (`check/wettkampf.rs`). Ein Verein im Ausland hat weder Kennzahl noch Landesverband. In
  der Meldeliste ist das ein Fehler, in den Ergebnislisten eine Warnung: 13 Vereine in 8 echten
  Protokollen verstoßen dagegen, und meist ist wohl die Nation falsch.
- Zwischenzeiten liegen auf der geschwommenen Strecke, sonst gibt es eine Warnung. Keine echte
  verstößt dagegen.
- Eine Altersklasse ab 1000 ist ein Jahrgang, und eine gemischte Strecke ohne Zahl der
  Teilnehmenden ist unklar. Beides ist beim Lesen eine Warnung und beim Schreiben ein Fehler.
- Eine Zeile `BESONDERES` ohne Text ergibt beim Lesen einen Befund und entfällt beim Schreiben.
- `not-yet-supported` gibt es nicht mehr: Jede Listenart hat ihr Modell.
- `fuer_verein` rechnet Starts einer Startgemeinschaft nie den Vereinen dahinter zu
  (Abschnitt 6.6).

**Verglichen mit 1.2.0** (`npm/tests/ausschreibung.ts`, in jedem Lauf): dieselben Werte für alle 31
echten Ausschreibungen. 28 davon lassen sich wieder schreiben und ergeben beim Lesen dasselbe
Modell. Die übrigen drei verstoßen gegen die Norm: ein Verweis auf einen Wettkampf, den es nicht
gibt, eine Wertung ohne ihren Wettkampf und eine doppelte Kennung.

**Prüfprogramm**, bestandene Regeln mit dem berichtigten Programm:

| Liste                  | DSV8        | DSV7        |
| ---------------------- | ----------- | ----------- |
| Ausschreibung          | 265 von 272 | 255 von 262 |
| Meldeliste             | 276 von 280 | 265 von 269 |
| Vereinsergebnisliste   | 376 von 398 | 375 von 397 |
| Wettkampfergebnisliste | 369 von 389 | 368 von 388 |

Bei der Ausschreibung sind es in beiden Versionen dieselben sieben, und sie sind so gewollt:

- Aus- und Nachschwimmen nimmt auch die Ausschreibung an, mit Hinweis (drei Regeln).
- Ein Finale ohne Qualifikation ist nur eine Warnung (Abschnitt 13.3).
- Eine leere Zahl der Teilnehmenden wird nicht zu 1. Sie könnte auch bei einer Staffel fehlen.
- Fehlt die Pflichtzeile `AUSSCHREIBUNGIMNETZ`, ergänzt der Schreiber sie leer.
- Eine leere Zeile `BESONDERES` entfällt, statt das Schreiben zu verhindern.

Bei den Ergebnislisten bleiben vor allem Formen, die `write` nur anmahnt, weil echte Protokolle
dagegen verstoßen: kurze DSV-IDs, Nationen und Landesverbände, auch bei Vereinen im Ausland. Auch
Zwischenzeiten jenseits der Strecke mahnt `write` nur an; das Programm verlangt eine Ablehnung. Ob jede passende
Wertung eine Zeile hat, wird nicht geprüft; die Norm ist dort mehrdeutig.

**Fuzzing** fand einen stillen Fehler: `Technik::Unbekannt(" R")` wurde als `R` geschrieben und kam
als Rücken zurück. Das lehnt der Schreiber jetzt ab.

**Gemessen** (`messen.yml`), mit allen vier Listenarten: Die acht nativen Dateien haben 13,1 MB,
gepackt 5,6 MB. Im Browser lädt `init()` 267 KB. Eine Ausschreibung von 90 KB liest Version 2 in
0,72 bis 0,89 der Zeit von 1.2.0 und schreibt sie in 0,70 bis 0,85. Das ist weniger Vorsprung als
bei Protokollen, weil 1.2.0 hier schneller ist; `probes/bench.mjs` hat deshalb eigene Grenzen.

### 13.6 Was Paket 8 ergeben hat

**Größe.** Zwei Einsparungen ohne Verlust, jeweils einzeln gemessen am Stand mit den beiden
Ergebnislisten (WebAssembly mit gzip, vorher 239 KB):

| Änderung                                        | danach | Ersparnis | Entscheidung                 |
| ----------------------------------------------- | ------ | --------- | ---------------------------- |
| kleine Buchstabentabelle statt Unicode-Tabellen | 179 KB | 25 %      | umgesetzt                    |
| `zopfli` statt `gzip -9` beim Bauen             | 227 KB | 5 %       | umgesetzt                    |
| `panic = immediate-abort`                       | 227 KB | 5 %       | nein, bindet an Rust Nightly |
| `wasm-opt -Oz`                                  | 244 KB | −2 %      | nein                         |
| `opt-level = "s"`                               | 263 KB | −10 %     | nein                         |

Zusammen lädt `init()`:

|                               | vorher  | jetzt   |
| ----------------------------- | ------- | ------- |
| beide Ergebnislisten          | 247 KB  | 177 KB  |
| dazu die Meldeliste (Paket 5) | 303 KB  | 235 KB  |
| alle vier Listen (Paket 6)    | 331 KB  | 267 KB  |
| acht native Dateien, entpackt | 12,4 MB | 11,6 MB |
| acht native Dateien, mit gzip | 5,4 MB  | 5,0 MB  |

- **Die Tabellen von `unicode-normalization`** dienten allein dazu, Akzente aus Ort und Verein im
  Dateinamen zu entfernen. Jetzt genügt eine Tabelle der lateinischen Buchstaben. Ein Test
  vergleicht sie für jedes Unicode-Zeichen und jeden Buchstaben mit einem kombinierenden Zeichen
  mit dem Crate. Buchstaben, die sich nicht zerlegen lassen, bleiben anders als in 1.2.0 erhalten:
  `þ` wird `th`, `ı` wird `i`, `ﬁ` wird `fi`.
- **Was bleibt,** wächst mit jeder Listenart: das Lesen des Modells aus JSON (bei zwei Listen rund
  100 KB entpackt), Leser und Schreiber. `npm/scripts/wasm-groesse.mjs` schlüsselt es auf.

**Geprüft** in Chromium 161, Firefox 162 und WebKit 27 auf GitHub: 173 Dateien ergeben dasselbe wie
nativ, auch beim Umwandeln und beim Anlegen einer Meldung. `init()`
dauert dort 27 bis 48 ms ohne Netz.

**Vite und Worker:** Vite baut Worker ohne `worker: { format: 'es' }` laut seiner Dokumentation in
einem Format, das keine nachgeladenen Teile kennt. Das steht in der LIESMICH und im Beispiel.

### 13.7 Was Paket 7 ergeben hat

- **Ein eigener Lader** (`npm/dsv/lader.cjs`) statt des von napi-rs erzeugten: acht wörtliche
  `require`, damit Next.js die Dateien findet. Fehlt das System, sagt schon der Import mit
  `unsupported-platform`, welche acht es gibt und dass `/web` überall läuft.
- **`pakete.yml`** baut acht Dateien, vergleicht ihren Commit, packt einmal und prüft genau diesen
  Tarball: Windows, macOS und Linux je x64 und ARM64 mit Node.js 22, 24 und 26, dazu Alpine und
  glibc 2.28. Überall ergeben 173 Dateien dieselben Prüfsummen für Lesen, Prüfen, Schreiben und
  Packen. Für macOS mit ARM fragen bis zu drei weitere Versuche nach einem Gerät; ohne
  bestandenen Versuch bleibt der Lauf rot.
- **`THIRD-PARTY-LICENSES`** nennt alle eingebauten Bibliotheken samt denen der
  Standardbibliothek. `npm run licenses` erzeugt die Datei, die CI vergleicht sie.
- **Windows** bindet die C-Laufzeit fest ein. Ohne das verlangte die Datei eine Bibliothek, die auf
  einem frischen Windows fehlt.
- **Größe mit allen vier Listenarten:** 5,9 MB gepackt, 13,4 MB entpackt; erlaubt sind 8 und 16.
- **Gleichheit:** Beide Ergebnislisten liefern in 82 Dateien dieselben 93.373 Angaben wie 1.2.0
  (`npm/tests/ergebnisse.ts`). Einzige Abweichung: Wörtlich wiederholte Zwischenzeiten stehen nur
  noch einmal da.
- **Anleitungen:** `npm/tests/doku.ts` führt jedes Beispiel aus, die alten gegen 1.2.0, und
  verlangt für jede der 420 exportierten Angaben eine Beschreibung.

## 14. Risiken

| Risiko                                                                                                      | Umgang                                                                                                                |
| ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| **Kein Tempogewinn für bestehende Nutzer.** 1.x ist schnell genug; 2.0 bringt Umstellung und native Dateien | Der Gewinn ist die Rust-Bibliothek und die bessere Schnittstelle. So auch in der README sagen, kein Tempo versprechen |
| **DSV8 ohne echte Dateien.** DSV7 ist nur bis 31.12.2026 zulässig                                           | Die ersten echten DSV8-Dateien ab Januar anonymisiert aufnehmen, vor 2.0.0                                            |
| **Das gemeinsame Ergebnismodell** ruht für die Vereinsliste allein auf der Norm                             | P1 prüft es zuerst, mit festgelegter Folge                                                                            |
| **`losses` wird aus Gewohnheit geleert**                                                                    | Die Meldung nennt Zeile und Wert; die Doku zeigt, wie man nachträgt statt löscht                                      |
| **Das Paket wird für acht Binärdateien zu groß**                                                            | Nach Paket 5 und 6 messen; der Wechsel zu Plattformpaketen ändert für Nutzer nichts, braucht aber acht Namen bei npm  |
| **Zwei Hüllen, drei Browser, acht Ziele** sind mehr Bau- und Prüfaufwand als ein TypeScript-Paket           | Keine Logik in den Hüllen, eine gemeinsame Testreihe, volle Matrix nur vor Releases und wöchentlich                   |
| **`v2` und `main` laufen auseinander**                                                                      | `main` bekommt nur Korrekturen an 1.x; jede wird als Testfall nach `v2` übernommen                                    |
| **Native Module in fremden Umgebungen** (Bundler, Container, gehärtete Systeme)                             | Klare Meldung beim Laden, Probe im Zielcontainer schon in P1                                                          |

## 15. Abweichungen von Issue #15

Vom Eigentümer beziehungsweise in der Durchsicht entschieden, begründet im genannten
Abschnitt:

- **Ein npm-Paket für alle nativen Dateien** statt optionaler Plattformpakete, solange
  es klein genug ist (11.3).
- **WebAssembly ohne Threads** statt `wasm32-wasip1-threads`, als eigenes Paket und
  nicht als automatischer Rückfall (10.2).
- **`preservingDefects` wird keine Option**, sondern durch das Ändern im `Document`
  ersetzt (5.3).
- **Drei Modelle statt vier** (2.2).
- **Crate `dsv-schwimmen` mit Bibliotheksname `dsv`**, Einbindung über Git;
  crates.io vielleicht später (3.2).
- **Zusätzlicher Crate `dsv-bridge`**, damit beide Hüllen denselben Code benutzen (3).
