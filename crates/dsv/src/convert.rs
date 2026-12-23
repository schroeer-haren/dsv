//! Wechsel zwischen den Versionen des Standards.

use alloc::{
    borrow::ToOwned,
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};

use crate::api::{Model, not_in_version};
use crate::model::{Ergebnisliste, Vereinsmeldeliste, Wettkampfdefinitionsliste};
use crate::schema::Version;
use crate::schema::codes::{Geschlecht, Meldegeldtyp};

/// Ein umgewandeltes Modell und was sich dabei geändert hat.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Conversion<L> {
    /// Das Modell für die andere Version.
    pub liste: L,
    /// Alles, was sich geändert hat oder noch offen ist.
    pub changes: Vec<Change>,
}

/// Eine Stelle, an der sich die Versionen unterscheiden.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Change {
    /// Was zu tun ist.
    pub kind: ChangeKind,
    /// Stelle im Modell, etwa `meldegelder[0].art`.
    pub path: String,
    /// Der Wert davor, wie er in JSON heißt. Fehlt bei `InputNeeded`: Dort steht er noch im
    /// Modell.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub before: Option<String>,
    /// Der Wert danach; nur bei `MeaningChanged`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub after: Option<String>,
}

/// Was eine Änderung bedeutet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS))]
#[non_exhaustive]
pub enum ChangeKind {
    /// Die Datei schreibt dasselbe, meint aber etwas anderes. Bitte prüfen, ob es noch stimmt.
    MeaningChanged,
    /// Die Zielversion kennt die Angabe nicht; im Modell fehlt sie jetzt.
    Dropped,
    /// Die Zielversion verlangt hier eine Angabe oder kennt den Wert nicht. Das Modell ist
    /// unverändert, und `write` lehnt es ab, bis das behoben ist.
    InputNeeded,
}

/// Bereitet ein Modell für eine andere Version vor und nennt jede Änderung.
///
/// Geraten wird nichts: Was die Zielversion verlangt oder nicht ausdrücken kann, bleibt offen
/// und steht als [`ChangeKind::InputNeeded`] im Bericht. Andere Mängel des Modells nennt
/// [`check`](fn@crate::check). `losses` bleiben, wie sie sind.
///
/// ```
/// use dsv::{ChangeKind, Version, Wettkampfdefinitionsliste};
///
/// # let bytes = include_bytes!("../../../test/fixtures/synth/bankverbindung-dsv7.dsv7");
/// let alt = dsv::read_as::<Wettkampfdefinitionsliste>(bytes)?.liste;
/// let neu = dsv::convert(alt, Version::Dsv8);
///
/// // Die Pauschale gilt in DSV7 je Meldung, in DSV8 je Verein.
/// assert_eq!(neu.changes[0].kind, ChangeKind::MeaningChanged);
/// assert_eq!(neu.changes[0].path, "meldegelder[0].art");
/// # Ok::<(), dsv::ReadError>(())
/// ```
#[must_use]
pub fn convert<L: Model>(mut liste: L, version: Version) -> Conversion<L> {
    let mut changes = Changes { list: Vec::new() };
    liste.convert(version, &mut changes);
    // Was dann noch nicht passt, weiß der Schreiber. So fehlt hier auch künftig nichts.
    let mut seen = BTreeSet::new();
    for path in not_in_version(&liste, version) {
        if seen.insert(path.clone()) {
            changes.list.push(Change {
                kind: ChangeKind::InputNeeded,
                path,
                before: None,
                after: None,
            });
        }
    }
    Conversion { liste, changes: changes.list }
}

/// Sammelt, was eine Liste an sich ändert.
pub(crate) struct Changes {
    list: Vec<Change>,
}

impl Changes {
    /// Nimmt eine Angabe heraus, die die Zielversion nicht kennt.
    pub(crate) fn dropped<T>(
        &mut self,
        value: &mut Option<T>,
        path: impl Into<String>,
        show: impl FnOnce(&T) -> String,
    ) {
        if let Some(value) = value.take() {
            self.list.push(Change {
                kind: ChangeKind::Dropped,
                path: path.into(),
                before: Some(show(&value)),
                after: None,
            });
        }
    }
}

/// Die Ergebnislisten haben in beiden Versionen dieselben Felder. Codes, die es erst ab DSV8
/// gibt, meldet der Schreiber.
pub(crate) fn ergebnisliste(_: &mut Ergebnisliste, _: Version, _: &mut Changes) {}

/// Lastschrift und Geschlecht im Kampfgericht und bei Trainern gibt es erst ab DSV8, und auch dort
/// sind sie freiwillig.
pub(crate) fn vereinsmeldeliste(
    liste: &mut Vereinsmeldeliste,
    version: Version,
    changes: &mut Changes,
) {
    if version != Version::Dsv7 {
        return;
    }
    let show = |geschlecht: &Geschlecht| geschlecht.json_name().to_owned();
    // Ohne Angabe liest DSV8 „nein“. Das sagt in DSV7 dasselbe wie keine Angabe und bleibt stehen.
    if liste.verein.lastschrift == Some(true) {
        changes.dropped(&mut liste.verein.lastschrift, "verein.lastschrift", ToString::to_string);
    }
    for (index, person) in liste.kampfrichter.iter_mut().enumerate() {
        let path = format!("kampfrichter[{index}].geschlecht");
        changes.dropped(&mut person.geschlecht, path, show);
    }
    for (index, person) in liste.trainer.iter_mut().enumerate() {
        changes.dropped(&mut person.geschlecht, format!("trainer[{index}].geschlecht"), show);
    }
}

pub(crate) fn wettkampfdefinitionsliste(
    liste: &mut Wettkampfdefinitionsliste,
    version: Version,
    changes: &mut Changes,
) {
    use Meldegeldtyp::{PauschaleJeMeldung, PauschaleJeVerein};
    let (from, to) = match version {
        Version::Dsv7 => (PauschaleJeVerein, PauschaleJeMeldung),
        Version::Dsv8 => (PauschaleJeMeldung, PauschaleJeVerein),
    };
    for (index, meldegeld) in liste.meldegelder.iter_mut().enumerate() {
        if meldegeld.art == from {
            meldegeld.art = to.clone();
            changes.list.push(Change {
                kind: ChangeKind::MeaningChanged,
                path: format!("meldegelder[{index}].art"),
                before: Some(from.json_name().to_owned()),
                after: Some(to.json_name().to_owned()),
            });
        }
    }
    if version == Version::Dsv7 {
        if let Some(bankverbindung) = &mut liste.bankverbindung {
            let kontoinhaber = &mut bankverbindung.kontoinhaber;
            changes.dropped(kontoinhaber, "bankverbindung.kontoinhaber", Clone::clone);
        }
        // Auch ein „nein“: Die Zeile steht nur da, wenn jemand sie wollte, und entfällt.
        changes.dropped(&mut liste.lastschrift, "lastschrift", ToString::to_string);
    }
}
