//! Regeln der Vereinsmeldeliste, die sich erst am Modell zeigen: ob Starts zum Wettkampf
//! passen, Staffeln zu ihrer Klasse und der Verein zu seiner Nation.
//!
//! Neu gegenüber 1.2.0 ist nur, dass sie auch beim Lesen gelten, dort als Warnung.

use alloc::{
    borrow::ToOwned,
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::check_klasse;
use crate::diagnostic::{DiagnosticCode, Finding, Place, Report, Severity};
use crate::model::Vereinsmeldeliste;
use crate::model::vereinsmeldeliste::{Staffel, Verein, Wettkampf};
use crate::schema::Format;
use crate::schema::codes::Geschlecht;
use crate::value::{Altersklasse, Wertungsklasse};

/// Frühere Jahre gelten als Tippfehler.
const EARLIEST_YEAR: u16 = 1900;

pub(crate) fn check(liste: &Vereinsmeldeliste, report: &mut Report) {
    let events = Events::new(&liste.wettkaempfe);
    wettkaempfe(&liste.wettkaempfe, report);
    check_verein(&liste.verein, report);
    jahrgaenge(liste, report);
    einzelstarts(liste, &events, report);
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        let place = Place::ROOT.at("staffeln", index);
        check_staffelklasse(staffel, place, report);
    }
    staffelstarts(liste, &events, report);
    doppelte(liste, report);
}

/// Was zu einer Wettkampfnummer bekannt ist.
struct Event {
    /// Wie viele zusammen starten, je Vorlauf und Entscheidung. Andere Arten zählen nicht: Trägt
    /// ein Finale die Nummer seines Vorlaufs, meint ein Start den Vorlauf.
    starter: Vec<u16>,
    /// Wer startet, je Vorlauf und Entscheidung.
    geschlechter: Vec<Geschlecht>,
    /// Die Art des ersten Eintrags, falls kein Vorlauf und keine Entscheidung dabei ist.
    art: String,
}

struct Events(BTreeMap<u16, Event>);

impl Events {
    fn new(wettkaempfe: &[Wettkampf]) -> Self {
        let mut events = BTreeMap::new();
        for wettkampf in wettkaempfe {
            let event = events.entry(wettkampf.nummer).or_insert_with(|| Event {
                starter: Vec::new(),
                geschlechter: Vec::new(),
                art: wettkampf.art.code().to_owned(),
            });
            if wettkampf.accepts_entries() {
                // Nach der Norm heißt ein leeres Feld 1, also Einzelwettkampf.
                event.starter.push(wettkampf.strecke.starter.unwrap_or(1));
                event.geschlechter.push(wettkampf.geschlecht.clone());
            }
        }
        Self(events)
    }

    /// Warnt, wenn der Wettkampf einem anderen Geschlecht offensteht. Wer als divers gemeldet
    /// ist, darf überall starten; das regelt die Wettkampfordnung.
    fn check_geschlecht(
        &self,
        nummer: u16,
        geschlecht: &Geschlecht,
        place: Place,
        report: &mut Report,
    ) {
        use Geschlecht::{Gemischt, Maennlich, Weiblich};
        let Some(event) = self.0.get(&nummer) else { return };
        let fits = event.geschlechter.iter().any(|open_to| {
            open_to == geschlecht || matches!(open_to, Gemischt | Geschlecht::Unbekannt(_))
        });
        if let Some(open_to) = event.geschlechter.first()
            && matches!(geschlecht, Maennlich | Weiblich)
            && !fits
        {
            report.push(
                Startart::Einzel
                    .finding(place)
                    .severity(Severity::Warning)
                    .value(nummer.to_string())
                    .expected(format!("geschlecht {}", open_to.code())),
            );
        }
    }

    /// Prüft, ob der Wettkampf eine Meldung dieser Art annimmt. Eine unbekannte Nummer melden
    /// schon die Zeilenregeln.
    fn check(&self, nummer: u16, start: Startart, place: Place, report: &mut Report) -> bool {
        let Some(event) = self.0.get(&nummer) else { return true };
        let expected = if event.starter.is_empty() {
            "wettkampfart V, E"
        } else if start.fits(&event.starter) {
            return true;
        } else {
            start.expected()
        };
        let value = if event.starter.is_empty() {
            format!("{nummer} {}", event.art)
        } else {
            nummer.to_string()
        };
        report.push(start.finding(place).value(value).expected(expected));
        false
    }
}

#[derive(Clone, Copy)]
enum Startart {
    Einzel,
    Staffel,
}

impl Startart {
    /// Führen ein Vorlauf und eine Entscheidung dieselbe Nummer, genügt einer, der passt.
    fn fits(self, starter: &[u16]) -> bool {
        starter.iter().any(|&starter| match self {
            Self::Einzel => starter <= 1,
            Self::Staffel => starter != 1,
        })
    }

    const fn expected(self) -> &'static str {
        match self {
            Self::Einzel => "anzahlStarter 1",
            Self::Staffel => "anzahlStarter 2..",
        }
    }

    fn finding(self, place: Place) -> Finding {
        let element = match self {
            Self::Einzel => "STARTPN",
            Self::Staffel => "STARTST",
        };
        Finding::new(DiagnosticCode::StartTypeMismatch)
            .place(place)
            .element(element)
            .field("wettkampfnummer")
    }
}

fn wettkaempfe(wettkaempfe: &[Wettkampf], report: &mut Report) {
    for (index, wettkampf) in wettkaempfe.iter().enumerate() {
        // Ohne Angabe hieße es Einzelwettkampf. Bei gemischten ist das fast nie gemeint; wo es
        // stimmt, sagen echte Dateien ausdrücklich 1.
        if wettkampf.geschlecht == Geschlecht::Gemischt && wettkampf.strecke.starter.is_none() {
            let severity = if report.is_reading() { Severity::Warning } else { Severity::Error };
            report.push(
                Finding::new(DiagnosticCode::ConditionalFieldRequired)
                    .severity(severity)
                    .place(Place::ROOT.at("wettkaempfe", index))
                    .element("WETTKAMPF")
                    .field("anzahlStarter"),
            );
        }
    }
}

/// Vereine im Ausland haben weder Kennzahl noch Landesverband. Ein deutscher Verein mit
/// Kennzahl gehört dem DSV an und damit einem Landesverband.
///
/// Deutsche Vereine ohne beides gibt es: Echte Dateien führen Gliederungen der DLRG so.
fn check_verein(verein: &Verein, report: &mut Report) {
    // Ein Kürzel in falscher Form ist schon gemeldet.
    if !Format::Nation.matches(&verein.nation) {
        return;
    }
    let mut wrong = |field, value: String, expected: &str| {
        report.push(
            Finding::new(DiagnosticCode::ImplausibleValue)
                .place(Place::ROOT.field("verein"))
                .element("VEREIN")
                .field(field)
                .value(value)
                .expected(format!("{}: {expected}", verein.nation)),
        );
    };
    let kennzahl = verein.kennzahl.filter(|kennzahl| kennzahl.is_some());
    let landesverband = verein.landesverband;
    if verein.nation == "GER" {
        if kennzahl.is_some() && landesverband == Some(0) {
            wrong("landesschwimmverband", "0".to_owned(), "1..18, 99");
        }
        return;
    }
    if let Some(kennzahl) = kennzahl {
        wrong("vereinskennzahl", kennzahl.to_string(), "0");
    }
    if let Some(landesverband) = landesverband.filter(|&landesverband| landesverband != 0) {
        wrong("landesschwimmverband", landesverband.to_string(), "0");
    }
}

/// Niemand startet vor seiner Geburt.
fn jahrgaenge(liste: &Vereinsmeldeliste, report: &mut Report) {
    // Ohne glaubhaftes Datum bleibt die Obergrenze offen.
    let latest = liste
        .abschnitte
        .iter()
        .filter_map(|abschnitt| Some(abschnitt.datum?.jahr()))
        .max()
        .filter(|&jahr| jahr >= EARLIEST_YEAR)
        .unwrap_or(9999);
    for (index, person) in liste.personen.iter().enumerate() {
        // Was keine vier Stellen hat, meldet schon das Schema.
        let four_digits = person.jahrgang.filter(|jahrgang| (1000..=9999).contains(jahrgang));
        if let Some(jahrgang) = four_digits.filter(|j| !(EARLIEST_YEAR..=latest).contains(j)) {
            report.push(
                Finding::new(DiagnosticCode::ImplausibleValue)
                    .place(Place::ROOT.at("personen", index))
                    .element("PNMELDUNG")
                    .field("jahrgang")
                    .value(jahrgang.to_string())
                    .expected(format!("{EARLIEST_YEAR}..{latest}")),
            );
        }
    }
}

fn einzelstarts(liste: &Vereinsmeldeliste, events: &Events, report: &mut Report) {
    for (index, person) in liste.personen.iter().enumerate() {
        let place = Place::ROOT.at("personen", index);
        for (index, start) in person.starts.iter().enumerate() {
            let place = place.at("starts", index);
            if events.check(start.wettkampf, Startart::Einzel, place, report) {
                events.check_geschlecht(start.wettkampf, &person.geschlecht, place, report);
            }
        }
    }
}

fn staffelstarts(liste: &Vereinsmeldeliste, events: &Events, report: &mut Report) {
    let individual: BTreeSet<u16> =
        liste.personen.iter().flat_map(|p| &p.starts).map(|start| start.wettkampf).collect();
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        let place = Place::ROOT.at("staffeln", index);
        for (index, start) in staffel.starts.iter().enumerate() {
            let place = place.at("starts", index);
            let fits = events.check(start.wettkampf, Startart::Staffel, place, report);
            let starter = events.0.get(&start.wettkampf).map_or(&[][..], |e| &e.starter);
            // Starts nennen nur die Nummer. Unter einer Nummer einzeln und als Staffel zu melden,
            // ist deshalb immer falsch, auch wenn es beide Wettkämpfe gibt.
            if fits && individual.contains(&start.wettkampf) && Startart::Einzel.fits(starter) {
                report.push(
                    Startart::Staffel
                        .finding(place)
                        .value(start.wettkampf.to_string())
                        .expected("STARTPN | STARTST"),
                );
            }
            // Eine 1 heißt Einzelwettkampf; dann ist schon der Start beanstandet.
            let last = starter.iter().copied().max().filter(|&starter| starter > 1);
            for (index, schwimmer) in start.besetzung.iter().enumerate() {
                let position = u16::from(schwimmer.position);
                if position == 0 || last.is_some_and(|last| position > last) {
                    let last = last.map(|last| last.to_string()).unwrap_or_default();
                    report.push(
                        Finding::new(DiagnosticCode::InvalidValue)
                            .place(place.at("besetzung", index))
                            .element("STAFFELPERSON")
                            .field("startnummer")
                            .value(position.to_string())
                            .expected(format!("1..{last}")),
                    );
                }
            }
        }
    }
}

/// Angaben, die zweimal dastehen und dann vermutlich einmal falsch sind. Die Datei bleibt
/// eindeutig, deshalb nur eine Warnung.
fn doppelte(liste: &Vereinsmeldeliste, report: &mut Report) {
    let finding = |place, element, field, value: String| {
        Finding::new(DiagnosticCode::DuplicateEntry)
            .severity(Severity::Warning)
            .place(place)
            .element(element)
            .field(field)
            .value(value)
    };
    let mut ids = BTreeSet::new();
    for (index, person) in liste.personen.iter().enumerate() {
        let known = person.dsv_id.filter(|&id| id != 0);
        if let Some(id) = known.filter(|&id| !ids.insert(id)) {
            let place = Place::ROOT.at("personen", index);
            report.push(finding(place, "PNMELDUNG", "dsvId", id.to_string()));
        }
    }
    let mut teams = BTreeSet::new();
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        let team = staffel.mannschaft;
        // Zwei Starts derselben Staffel im selben Wettkampf melden schon die Zeilenregeln.
        let events: BTreeSet<_> = staffel.starts.iter().map(|start| start.wettkampf).collect();
        let repeated = events.into_iter().filter(|&event| !teams.insert((event, team))).count();
        if repeated > 0 {
            let place = Place::ROOT.at("staffeln", index);
            report.push(finding(place, "STMELDUNG", "nummerDerMannschaft", team.to_string()));
        }
    }
}

/// Die Klasse einer Staffel: Jahrgänge vierstellig und in ihrer Reihenfolge, Altersklassen als
/// Buchstabe, Masters nach Gesamtalter mit Pluszeichen und ohne Spanne.
fn check_staffelklasse(staffel: &Staffel, place: Place, report: &mut Report) {
    check_klasse(&staffel.klasse, place, "STMELDUNG", report);
    let mut wrong = |field, value: String, expected: String| {
        report.push(
            Finding::new(DiagnosticCode::ImplausibleValue)
                .place(place)
                .element("STMELDUNG")
                .field(field)
                .value(value)
                .expected(expected),
        );
    };
    let (lower, upper) = ("mindestJgAk", "maximalJgAk");
    match &staffel.klasse {
        Wertungsklasse::Jahrgang { von, bis } => {
            let mut readable = true;
            for (field, bound) in [(lower, von), (upper, bis)] {
                // Eine 0 beanstandet schon `check_klasse`.
                if let Some(jahrgang) = bound.filter(|jahrgang| (1..1000).contains(jahrgang)) {
                    wrong(field, jahrgang.to_string(), "0, 1000..9999".to_owned());
                    readable = false;
                }
            }
            if let (Some(von), Some(bis)) = (von, bis)
                && readable
                && von > bis
            {
                wrong(upper, bis.to_string(), format!("{von}.."));
            }
        }
        Wertungsklasse::Altersklasse { von, bis } => {
            let mut readable = true;
            for (field, bound) in [(lower, von), (upper, bis)] {
                if let Some(Altersklasse::Masters(alter)) = bound {
                    // Eine 0 oder 9999 beanstandet schon `check_klasse`.
                    if !matches!(alter, 0 | 9999) {
                        wrong(field, alter.to_string(), "0, A..E, J, 100+".to_owned());
                    }
                    readable = false;
                }
            }
            let is_masters = |bound: &Option<Altersklasse>| {
                matches!(bound, Some(Altersklasse::MastersStaffel(_)))
            };
            let show = |bound: &Option<Altersklasse>| {
                bound.map_or_else(|| "0".to_owned(), |bound| bound.to_string())
            };
            if !readable {
                return;
            }
            if is_masters(von) || is_masters(bis) {
                if von != bis {
                    wrong(upper, show(bis), show(von));
                }
            } else if let (Some(first), Some(last)) = (von.and_then(rank), bis.and_then(rank))
                && first > last
            {
                // A ist die älteste Klasse und steht deshalb unten.
                wrong(upper, show(bis), format!("{}..E", show(von)));
            }
        }
        _ => {}
    }
}

/// Die Reihenfolge der Altersklassen von A bis E. Wo J steht, sagt die Norm nicht.
const fn rank(klasse: Altersklasse) -> Option<u8> {
    Some(match klasse {
        Altersklasse::A => 0,
        Altersklasse::B => 1,
        Altersklasse::C => 2,
        Altersklasse::D => 3,
        Altersklasse::E => 4,
        _ => return None,
    })
}
