//! Werkzeuge des Repositorys.
//!
//! - `cargo xtask generate` schreibt die TypeScript-Typen aus Modell und Schema und die
//!   Formatreferenz `docs/format/`. Umbrochen wird beides von Prettier (`npm run generate`
//!   in `npm/`).
//! - `cargo xtask adapter` beantwortet Anfragen eines Prüfprogramms, siehe [`adapter`].

mod adapter;
mod reference;

use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

use dsv::ergebnisliste as erg;
use dsv::tooling::{CodeRow, Codes, LISTENARTEN, code_types, error_codes};
use dsv::vereinsmeldeliste as meld;
use dsv::wettkampfdefinitionsliste as def;
use ts_rs::{Config, TS};

const HEADER: &str = "\
// Erzeugt von `cargo xtask generate`. Nicht von Hand ändern.
/* oxlint-disable typescript/no-namespace */
";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("generate") => generate(),
        Some("adapter") => adapter::run(std::io::stdin().lock(), std::io::stdout().lock()),
        _ => Err("Aufruf: cargo xtask generate|adapter".into()),
    }
}

fn generate() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = root.join("npm/shared/generated");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("types.ts"), types())?;
    std::fs::write(folder.join("codes.ts"), codes())?;

    let folder = root.join("docs/format");
    std::fs::create_dir_all(&folder)?;
    for listenart in LISTENARTEN {
        let file = format!("{}.md", listenart.name().to_lowercase());
        std::fs::write(folder.join(file), reference::list(listenart))?;
    }
    std::fs::write(folder.join("codes.md"), reference::codes())?;
    Ok(())
}

/// Modelltypen. Gemeinsame Bausteine liegen oben, die Typen einer Liste in ihrem Namensraum.
fn types() -> String {
    let mut out = String::new();
    declare::<dsv::Datum>(&mut out);
    declare::<dsv::Uhrzeit>(&mut out);
    declare::<dsv::Kennzahl>(&mut out);
    declare::<dsv::Zeit>(&mut out);
    declare::<dsv::Betrag>(&mut out);
    declare::<dsv::Strecke>(&mut out);
    declare::<dsv::Altersklasse>(&mut out);
    declare::<dsv::Wertungsklasse>(&mut out);

    declare::<dsv::Erzeuger>(&mut out);
    declare::<dsv::Veranstaltung>(&mut out);
    declare::<dsv::Kontakt>(&mut out);
    declare::<dsv::Ausrichter>(&mut out);
    declare::<dsv::Qualifikation>(&mut out);
    declare::<dsv::Wertung>(&mut out);
    declare::<dsv::WettkampfKey>(&mut out);

    declare::<dsv::DiagnosticCode>(&mut out);
    declare::<dsv::Severity>(&mut out);
    declare::<dsv::Diagnostic>(&mut out);
    let codes: Vec<_> = error_codes().iter().map(|code| format!("'{code}'")).collect();
    let _ = writeln!(out, "/** Stabile Kennung eines Fehlers. */");
    let _ = writeln!(out, "export type DsvErrorCode = {};\n", codes.join(" | "));
    declare::<dsv::Loss>(&mut out);
    declare::<dsv::ChangeKind>(&mut out);
    declare::<dsv::Change>(&mut out);

    declare::<dsv::Wettkampfdefinitionsliste>(&mut out);
    out.push_str("export namespace Wettkampfdefinitionsliste {\n");
    declare::<def::Schwimmhalle>(&mut out);
    declare::<def::Meldeschluss>(&mut out);
    declare::<def::Bankverbindung>(&mut out);
    declare::<def::Nachweis>(&mut out);
    declare::<def::Abschnitt>(&mut out);
    declare::<def::Wettkampf>(&mut out);
    declare::<def::Pflichtzeit>(&mut out);
    declare::<def::Meldegeld>(&mut out);
    out.push_str("}\n");

    declare::<erg::Ergebnisart>(&mut out);
    declare::<dsv::Ergebnisliste>(&mut out);
    out.push_str("export namespace Ergebnisliste {\n");
    declare::<erg::Abschnitt>(&mut out);
    declare::<erg::Kampfrichter>(&mut out);
    declare::<erg::Wettkampf>(&mut out);
    declare::<erg::Verein>(&mut out);
    declare::<erg::Vereinsbezug>(&mut out);
    declare::<erg::Person>(&mut out);
    declare::<erg::Start>(&mut out);
    declare::<erg::Platzierung>(&mut out);
    declare::<erg::Zwischenzeit>(&mut out);
    declare::<erg::Reaktion>(&mut out);
    declare::<erg::Staffel>(&mut out);
    declare::<erg::Staffelstart>(&mut out);
    declare::<erg::Staffelschwimmer>(&mut out);
    declare::<erg::Staffelzwischenzeit>(&mut out);
    declare::<erg::Abloese>(&mut out);
    declare::<erg::Disqualifiziert>(&mut out);
    out.push_str("}\n");

    declare::<dsv::Vereinsmeldeliste>(&mut out);
    out.push_str("export namespace Vereinsmeldeliste {\n");
    declare::<meld::Abschnitt>(&mut out);
    declare::<meld::Wettkampf>(&mut out);
    declare::<meld::Verein>(&mut out);
    declare::<meld::Kampfrichter>(&mut out);
    declare::<meld::Einsatz>(&mut out);
    declare::<meld::Trainer>(&mut out);
    declare::<meld::Person>(&mut out);
    declare::<meld::Handicap>(&mut out);
    declare::<meld::Start>(&mut out);
    declare::<meld::Staffel>(&mut out);
    declare::<meld::Staffelstart>(&mut out);
    declare::<meld::Staffelschwimmer>(&mut out);
    out.push_str("}\n");

    // Eingebunden wird nur, was ein Modell benutzt.
    let words: Vec<_> = out.split(|c: char| !c.is_alphanumeric()).collect();
    let mut used: Vec<_> = code_types().into_iter().map(|c| c.name).collect();
    used.retain(|name| words.contains(&name.as_str()));
    let import = format!("import type {{ {} }} from './codes.js';\n\n", used.join(", "));
    format!("{HEADER}{import}{}", tidy_docs(&out))
}

/// Schreibt einen Typ mit seinem Doku-Kommentar. Strukturen werden zum `interface`, weil
/// Editoren dessen Namen und Doku zeigen statt der ausgeschriebenen Felder.
fn declare<T: TS>(out: &mut String) {
    let config = Config::new();
    let name = T::name(&config);
    // `Ergebnisliste.Person` heißt innerhalb seines Namensraums nur `Person`.
    let name = name.rsplit('.').next().unwrap_or(&name);
    let body = T::inline(&config);
    out.push_str(&T::docs().unwrap_or_default());
    let is_struct = body.starts_with('{') && !T::IS_ENUM;
    let _ = if is_struct {
        writeln!(out, "export interface {name} {body}\n")
    } else {
        writeln!(out, "export type {name} = {body};\n")
    };
}

/// Code-Typen mit ihren Tabellen für `code`, `label` und `fromCode`.
fn codes() -> String {
    let mut out = String::from(HEADER);
    out.push_str("import { codeTable, type CodeTable } from '../src/code-table.js';\n\n");
    for Codes { name, docs, union, rows, aliases } in code_types() {
        let _ = writeln!(out, "{docs}export type {name} = {union};");
        let _ = writeln!(out, "{docs}export const {name}: CodeTable<{name}> = codeTable([");
        for CodeRow { code, json, label, since } in rows {
            let since = since.map(|v| format!(", {}", v.number())).unwrap_or_default();
            let _ = writeln!(out, "  ['{code}', '{json}', '{label}'{since}],");
        }
        out.push(']');
        if !aliases.is_empty() {
            let aliases: Vec<_> =
                aliases.iter().map(|(alias, code)| format!("{alias}: '{code}'")).collect();
            let _ = write!(out, ", {{ {} }}", aliases.join(", "));
        }
        out.push_str(");\n\n");
    }
    tidy_docs(&out)
}

/// Kürzt Doku-Kommentare: Rust-Beispiele entfallen, ein einzelner Satz braucht nur eine Zeile.
fn tidy_docs(source: &str) -> String {
    let mut out = String::new();
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        if line.trim() != "/**" {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let mut docs = Vec::new();
        let mut in_code = false;
        for line in lines.by_ref() {
            if line.trim() == "*/" {
                break;
            }
            let text = line.trim().trim_start_matches('*').trim();
            if text.starts_with("```") {
                in_code = !in_code;
            } else if !in_code {
                docs.push(text);
            }
        }
        while docs.last().is_some_and(|text| text.is_empty()) {
            docs.pop();
        }
        if let [text] = docs.as_slice() {
            let _ = writeln!(out, "/** {text} */");
            continue;
        }
        out.push_str("/**\n");
        for text in docs {
            out.push_str(format!(" * {text}").trim_end());
            out.push('\n');
        }
        out.push_str(" */\n");
    }
    out
}
