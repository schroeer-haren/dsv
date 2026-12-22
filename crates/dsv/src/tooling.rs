//! Was `cargo xtask` aus dem Schema braucht. Kein Teil der Schnittstelle.

use std::string::String;
use std::vec::Vec;

use crate::schema::{Listenart, Version, codes, list_def};

/// Eine Zeile einer Code-Tabelle.
#[derive(Debug, Clone, Copy)]
pub struct CodeRow {
    /// Der Code, wie er in der Datei steht.
    pub code: &'static str,
    /// Name in JSON und TypeScript.
    pub json: &'static str,
    /// Klartext.
    pub label: &'static str,
    /// Gilt erst ab dieser Version.
    pub since: Option<Version>,
}

impl CodeRow {
    pub(crate) const fn new(code: &'static str, json: &'static str, label: &'static str) -> Self {
        Self { code, json, label, since: None }
    }

    pub(crate) const fn since(self, version: Version) -> Self {
        Self { since: Some(version), ..self }
    }
}


/// Tabelle eines Code-Typs, dazu abweichende Schreibweisen mit der Variante, für die sie
/// stehen.
pub trait CodeTable: ts_rs::TS {
    /// Die Codes in der Reihenfolge der Norm.
    const ROWS: &'static [CodeRow];
    /// Abweichende Schreibweise und ihr üblicher Code.
    const ALIASES: &'static [(&'static str, &'static str)];
}

/// Ein Code-Typ, fertig zum Ausgeben.
#[derive(Debug)]
pub struct Codes {
    /// Name des Typs.
    pub name: String,
    /// Doku-Kommentar.
    pub docs: String,
    /// Der Typ als Union.
    pub union: String,
    /// Die Codes in der Reihenfolge der Norm.
    pub rows: &'static [CodeRow],
    /// Abweichende Schreibweise und ihr üblicher Code.
    pub aliases: &'static [(&'static str, &'static str)],
}

fn table<T: CodeTable>() -> Codes {
    let config = ts_rs::Config::new();
    Codes {
        name: T::name(&config),
        docs: T::docs().unwrap_or_default(),
        union: T::inline(&config),
        rows: T::ROWS,
        aliases: T::ALIASES,
    }
}

/// Alle öffentlichen Code-Typen.
#[must_use]
pub fn code_types() -> Vec<Codes> {
    std::vec![
        table::<codes::Bahnlaenge>(),
        table::<codes::Zeitmessung>(),
        table::<codes::Technik>(),
        table::<codes::Ausuebung>(),
        table::<codes::Wettkampfart>(),
        table::<codes::Geschlecht>(),
        table::<codes::Bestenliste>(),
        table::<codes::Nichtwertung>(),
        table::<codes::Enm>(),
        table::<codes::Kampfrichterposition>(),
        table::<codes::Meldegeldtyp>(),
    ]
}

/// Die Stelle eines Felds in seinem Element, ab 1.
#[must_use]
pub fn field_position(
    listenart: Listenart,
    version: Version,
    element: &str,
    field: &str,
) -> Option<usize> {
    let def = list_def(listenart)?.find(element)?;
    let mut fields = def.fields.iter().filter(|f| f.exists_in(version));
    fields.position(|f| f.name == field).map(|index| index + 1)
}
