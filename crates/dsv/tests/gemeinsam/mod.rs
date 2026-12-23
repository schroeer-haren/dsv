//! Helfer, die mehrere Tests brauchen.

use dsv::{Ergebnisliste, Wertungsklasse, Wettkampfdefinitionsliste};

/// Der Schreiber nennt den ältesten Jahrgang zuerst. `9999` bliebe stehen: Als Obergrenze hieße es
/// „und jünger“.
fn ordnen(klasse: &mut Wertungsklasse) {
    if let Wertungsklasse::Jahrgang { von: Some(von), bis: Some(bis) } = klasse
        && von > bis
        && *von != 9999
    {
        std::mem::swap(von, bis);
    }
}

/// Eine Liste, wie sie nach dem Schreiben wieder gelesen wird.
pub trait Geordnet: Sized {
    #[must_use]
    fn geordnet(self) -> Self;
}

impl Geordnet for Ergebnisliste {
    fn geordnet(mut self) -> Self {
        let wertungen = self.wettkaempfe.iter_mut().flat_map(|w| &mut w.wertungen);
        wertungen.for_each(|wertung| ordnen(&mut wertung.klasse));
        self.staffeln.iter_mut().filter_map(|s| s.klasse.as_mut()).for_each(ordnen);
        self
    }
}

impl Geordnet for Wettkampfdefinitionsliste {
    fn geordnet(mut self) -> Self {
        for wettkampf in &mut self.wettkaempfe {
            wettkampf.wertungen.iter_mut().for_each(|w| ordnen(&mut w.klasse));
            wettkampf.pflichtzeiten.iter_mut().for_each(|p| ordnen(&mut p.klasse));
        }
        self
    }
}
