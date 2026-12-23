//! Formatreferenz: das Schema als Markdown, je Listenart eine Seite und eine für die Codes.

use std::fmt::Write as _;

use dsv::tooling::{
    CodeInfo, CodeRow, Codes, ElementInfo, FieldInfo, Note, code_types, elements, file_only_codes,
};
use dsv::{Listenart, Version};

const HEADER: &str = "<!-- Erzeugt von `cargo xtask generate`. Nicht von Hand ändern. -->\n\n";

/// Die Seite einer Listenart.
pub fn list(listenart: Listenart) -> String {
    let elements = elements(listenart);
    let mut out = format!("{HEADER}# {listenart}\n\n");
    out.push_str(
        "Zeichen und Datentypen erklärt der [Überblick](README.md), die Klartexte der Codes \
         stehen [hier](codes.md).\n\n\
         | Element | Vorkommen | Bedeutung |\n| --- | --- | --- |\n",
    );
    for element in &elements {
        let ElementInfo { name, doc, .. } = element;
        let link = name.to_lowercase();
        let _ = writeln!(out, "| [`{name}`](#{link}) | {} | {doc} |", occurrence(element));
    }
    for element in &elements {
        let ElementInfo { name, doc, spec, fields, .. } = element;
        let _ = write!(out, "\n## {name}\n\n{doc}\n\n");
        let _ = writeln!(out, "Vorkommen: {}. Norm DSV8: {spec}.\n", occurrence(element));
        out.push_str("| Nr. | Feld | Datentyp | Pflicht | Werte | Bedeutung |\n");
        out.push_str("| --: | --- | --- | --- | --- | --- |\n");
        for (index, field) in fields.iter().enumerate() {
            let required = if field.required { "ja" } else { "–" };
            let _ = writeln!(
                out,
                "| {} | `{}` | {} | {required} | {} | {} |",
                index + 1,
                field.name,
                kind(field),
                values(field),
                meaning(field),
            );
        }
    }
    out
}

fn occurrence(element: &ElementInfo) -> String {
    let count = match (element.min, element.max) {
        (1, Some(1)) => "genau einmal".to_owned(),
        (0, Some(1)) => "höchstens einmal".to_owned(),
        (0, None) => "beliebig oft".to_owned(),
        (1, None) => "mindestens einmal".to_owned(),
        (min, Some(max)) => format!("{min}- bis {max}-mal"),
        (min, None) => format!("mindestens {min}-mal"),
    };
    match element.since {
        Some(version) => format!("{count}, ab {version}"),
        None => count,
    }
}

fn kind(field: &FieldInfo) -> String {
    match field.code_type {
        Some(name) => format!("[{name}](codes.md#{})", name.to_lowercase()),
        None => field.kind.to_owned(),
    }
}

/// Zulässige Codes oder der Zahlenbereich.
fn values(field: &FieldInfo) -> String {
    if let Some((min, max)) = field.range {
        return format!("{min} bis {max}");
    }
    let codes: Vec<_> = field.codes.iter().map(code).collect();
    codes.join(", ")
}

fn code(CodeInfo { code, dsv7, dsv8 }: &CodeInfo) -> String {
    let mark = match dsv8.or(*dsv7) {
        Some(Note::Gap) => " ¹",
        Some(Note::Tolerated) => " ²",
        Some(Note::Regular) | None => "",
    };
    let since = if dsv7.is_none() { " (ab DSV8)" } else { "" };
    format!("`{code}`{since}{mark}")
}

/// Was das Feld bedeutet und was gilt, wenn es leer ist.
fn meaning(field: &FieldInfo) -> String {
    let mut out = field.doc.to_owned();
    if let Some(none) = field.none {
        let _ = write!(out, " Keine Angabe: `{none}`.");
    }
    if let Some(default) = field.default {
        let _ = write!(out, " Leer heißt `{default}`.");
    }
    if field.any_case {
        out.push_str(" Groß- und Kleinschreibung zählen beim Lesen nicht.");
    }
    if let Some((alias, code)) = field.alias {
        let _ = write!(out, " `{alias}` wird als `{code}` gelesen, aber nie geschrieben.");
    }
    if let Some(format) = field.format {
        let _ = write!(out, " Übliche Form: `{format}`.");
    }
    if let Some(version) = field.since {
        let _ = write!(out, " Ab {version}.");
    }
    out
}

/// Die Seite mit allen Codes.
pub fn codes() -> String {
    let mut out = format!("{HEADER}# Codes\n\n");
    out.push_str(
        "Welche Codes ein Feld zulässt, steht beim Feld: Nicht jedes erlaubt alle. Die Spalte \
         „In JSON“ nennt den Wert im Modell der JavaScript-Pakete.\n",
    );
    for Codes { name, docs, rows, aliases, .. } in
        code_types().into_iter().chain([file_only_codes()])
    {
        let docs: Vec<_> = docs
            .lines()
            .map(|line| line.trim().trim_start_matches(['/', '*']).trim())
            .filter(|line| !line.is_empty())
            .collect();
        let _ = write!(out, "\n## {name}\n\n{}\n\n", docs.join(" "));
        out.push_str("| Code | Bedeutung | In JSON | Gilt |\n| --- | --- | --- | --- |\n");
        for row in rows {
            let CodeRow { code, json, label, .. } = row;
            let _ = writeln!(out, "| `{code}` | {label} | `{json}` | {} |", validity(row, rows));
        }
        for (alias, code) in aliases {
            let _ = writeln!(out, "\n`{alias}` wird als `{code}` gelesen, aber nie geschrieben.");
        }
    }
    out
}

/// In welchen Versionen eine Zeile gilt. Steht ihr Code noch einmal mit `since` da, endet sie
/// vor dieser Version.
fn validity(row: &CodeRow, rows: &[CodeRow]) -> String {
    let replaced =
        rows.iter().any(|other| other.code == row.code && other.since == Some(Version::Dsv8));
    match row.since {
        Some(version) => format!("ab {version}"),
        None if replaced => format!("nur {}", Version::Dsv7),
        None => "immer".to_owned(),
    }
}
