//! Das fachliche Modell: was in einer Datei gemeint ist, unabhängig von ihren Zeilen.

use alloc::{borrow::ToOwned, format, vec::Vec};

use crate::diagnostic::Loss;

mod common;
pub mod ergebnisliste;
pub mod vereinsmeldeliste;
pub mod wettkampfdefinitionsliste;

pub use common::{
    Ausrichter, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Wertung, WettkampfKey,
};
pub use ergebnisliste::Ergebnisliste;
pub use vereinsmeldeliste::Vereinsmeldeliste;
pub use wettkampfdefinitionsliste::Wettkampfdefinitionsliste;

/// Die neue Stelle jedes Eintrags, wenn ein Modell nur einen Teil einer Liste übernimmt.
fn positions(kept: impl Iterator<Item = bool>) -> Vec<Option<usize>> {
    let mut next = 0..;
    kept.map(|kept| if kept { next.next() } else { None }).collect()
}

/// Rechnet den Pfad eines Verlusts auf das neue Modell um. `None`, wenn er nur einen Eintrag von
/// `list` betrifft, den es dort nicht gibt.
fn moved(mut loss: Loss, list: &str, positions: &[Option<usize>]) -> Option<Loss> {
    let entry = loss.path.as_deref().and_then(|path| {
        let (index, rest) = path.strip_prefix(list)?.strip_prefix('[')?.split_once(']')?;
        Some((index.parse::<usize>().ok()?, rest.to_owned()))
    });
    if let Some((index, rest)) = entry {
        loss.path = match positions.get(index) {
            Some(Some(index)) => Some(format!("{list}[{index}]{rest}")),
            // Zu welchem Verein der Eintrag gehört, ist gerade die verlorene Angabe.
            Some(None) if rest.contains(".verein") || rest.contains(".kennzahl") => None,
            Some(None) => return None,
            None => None,
        };
    }
    Some(loss)
}
