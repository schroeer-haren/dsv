//! Was `cargo xtask` aus dem Schema braucht. Kein Teil der Schnittstelle.

use std::string::String;
use std::vec::Vec;

use crate::schema::{Listenart, Version, codes, list_def};

/// Tabelle eines Code-Typs: Code, Name in JSON, Klartext; dazu abweichende Schreibweisen
/// mit der Variante, für die sie stehen.
pub trait CodeTable: ts_rs::TS {
    /// Code, Name in JSON, Klartext.
    const ROWS: &'static [(&'static str, &'static str, &'static str)];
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
    /// Code, Name in JSON, Klartext.
    pub rows: &'static [(&'static str, &'static str, &'static str)],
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
