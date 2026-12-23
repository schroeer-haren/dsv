use alloc::{collections::BTreeSet, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Finding, Place};
use crate::format::RowWriter;
use crate::format::common::{
    KontaktCells, WettkampfCells, WettkampfKern, optional_text_cell, text_cell, write_erzeuger,
    write_veranstaltung,
};
use crate::model::vereinsmeldeliste::{Kampfrichter, Person, Staffel};
use crate::model::{Vereinsmeldeliste, WettkampfKey};
use crate::schema::Cell;
use crate::schema::vereinsmeldeliste::{
    AbschnittRow, AnsprechpartnerRow, HandicapRow, KariabschnittRow, KarimeldungRow, PnmeldungRow,
    StaffelpersonRow, StartpnRow, StartstRow, StmeldungRow, TrainerRow, VereinRow, WettkampfRow,
};

/// Höchstens so viele Staatsangehörigkeiten passen in eine Zeile.
const MAX_NATIONEN: usize = 3;

/// Schreibt das Modell als Zeilen, in der Reihenfolge des Beispiels der Norm: Auf jede Person
/// folgen ihre Starts, auf jede Staffel ihr Start und dessen Besetzung.
pub(crate) fn write(liste: &Vereinsmeldeliste, w: &mut RowWriter<'_>) {
    head(liste, w);
    let nummern = nummern(&liste.kampfrichter);
    for (index, (kampfrichter, nummer)) in liste.kampfrichter.iter().zip(nummern).enumerate() {
        write_kampfrichter(kampfrichter, nummer, Place::ROOT.at("kampfrichter", index), w);
    }
    for (index, trainer) in liste.trainer.iter().enumerate() {
        w.row(
            Place::ROOT.at("trainer", index),
            &TrainerRow {
                nummer_trainer: Cell::Value(trainer.nummer),
                name: text_cell(&trainer.name),
                geschlecht: trainer.geschlecht.clone().into(),
            },
        );
    }
    for (index, person) in liste.personen.iter().enumerate() {
        write_person(person, Place::ROOT.at("personen", index), w);
    }
    for (index, staffel) in liste.staffeln.iter().enumerate() {
        write_staffel(staffel, Place::ROOT.at("staffeln", index), w);
    }
}

fn head(liste: &Vereinsmeldeliste, w: &mut RowWriter<'_>) {
    write_erzeuger(&liste.erzeuger, w);
    write_veranstaltung(&liste.veranstaltung, w);
    for (index, abschnitt) in liste.abschnitte.iter().enumerate() {
        w.row(
            Place::ROOT.at("abschnitte", index),
            &AbschnittRow {
                abschnittsnr: Cell::Value(abschnitt.nummer),
                abschnittsdatum: abschnitt.datum.into(),
                anfangszeit: abschnitt.anfangszeit.into(),
                relative_angabe: Cell::Value(abschnitt.relativ),
            },
        );
    }
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        let kern = WettkampfKern {
            key: WettkampfKey::new(wettkampf.nummer, wettkampf.art.clone()),
            abschnitt: wettkampf.abschnitt,
            strecke: wettkampf.strecke,
            technik: wettkampf.technik.clone(),
            ausuebung: wettkampf.ausuebung.clone(),
            geschlecht: wettkampf.geschlecht.clone(),
            qualifikation: wettkampf.qualifikation.clone(),
        };
        let WettkampfCells {
            wettkampfnr,
            wettkampfart,
            abschnittsnr,
            anzahl_starter,
            einzelstrecke,
            technik,
            ausuebung,
            geschlecht,
            qualifikationswettkampfnr,
            qualifikationswettkampfart,
        } = kern.cells();
        w.row(
            Place::ROOT.at("wettkaempfe", index),
            &WettkampfRow {
                wettkampfnr,
                wettkampfart,
                abschnittsnr,
                anzahl_starter,
                einzelstrecke,
                technik,
                ausuebung,
                geschlecht,
                qualifikationswettkampfnr,
                qualifikationswettkampfart,
            },
        );
        let place = Place::ROOT.at("wettkaempfe", index);
        w.kommentar(place, "WETTKAMPF", wettkampf.kommentar.as_ref());
    }
    let verein = &liste.verein;
    w.row(
        Place::ROOT.field("verein"),
        &VereinRow {
            vereinsbezeichnung: text_cell(&verein.name),
            vereinskennzahl: verein.kennzahl.into(),
            landesschwimmverband: verein.landesverband.into(),
            nationenkuerzel: text_cell(&verein.nation),
            lastschrift: verein.lastschrift.into(),
        },
    );
    let KontaktCells { name, strasse, plz, ort, land, telefon, fax, email } =
        KontaktCells::new(&liste.ansprechpartner);
    w.row(
        Place::ROOT.field("ansprechpartner"),
        &AnsprechpartnerRow { name, strasse, plz, ort, land, telefon, fax, email },
    );
}

/// Je Kampfrichter die Nummer in der Datei: die eigene oder die nächste, die niemand hat.
fn nummern(kampfrichter: &[Kampfrichter]) -> Vec<u32> {
    let taken: BTreeSet<u32> = kampfrichter.iter().filter_map(|k| k.nummer).collect();
    let mut free = (1..=u32::MAX).filter(|nummer| !taken.contains(nummer));
    // Mehr Kampfrichter, als `u32` zählt, passen in keine Datei.
    kampfrichter.iter().map(|k| k.nummer.or_else(|| free.next()).unwrap_or(u32::MAX)).collect()
}

fn write_kampfrichter(
    kampfrichter: &Kampfrichter,
    nummer: u32,
    place: Place,
    w: &mut RowWriter<'_>,
) {
    w.row(
        place,
        &KarimeldungRow {
            nummer_kampfrichter: Cell::Value(nummer),
            name: text_cell(&kampfrichter.name),
            kampfrichtergruppe: Cell::Value(kampfrichter.gruppe.clone()),
            geschlecht: kampfrichter.geschlecht.clone().into(),
        },
    );
    for (index, einsatz) in kampfrichter.einsaetze.iter().enumerate() {
        w.row(
            place.at("einsaetze", index),
            &KariabschnittRow {
                nummer_kampfrichter: Cell::Value(nummer),
                abschnittsnummer: Cell::Value(einsatz.abschnitt),
                einsatzwunsch: einsatz.wunsch.clone().into(),
            },
        );
    }
}

fn write_person(person: &Person, place: Place, w: &mut RowWriter<'_>) {
    if person.nationen.len() > MAX_NATIONEN {
        w.report.push(
            Finding::new(DiagnosticCode::InvalidValue)
                .place(place.field("nationen"))
                .value(person.nationen.join(", "))
                .expected("0..3"),
        );
    }
    let nation = |index: usize| optional_text_cell(person.nationen.get(index));
    w.row(
        place,
        &PnmeldungRow {
            name: text_cell(&person.name),
            dsv_id: person.dsv_id.into(),
            veranstaltungs_id: Cell::Value(person.id),
            geschlecht: Cell::Value(person.geschlecht.clone()),
            jahrgang: person.jahrgang.into(),
            altersklasse: person.altersklasse.into(),
            nummer_trainer: person.trainer.into(),
            nationalitaet_1: nation(0),
            nationalitaet_2: nation(1),
            nationalitaet_3: nation(2),
        },
    );
    if let Some(handicap) = &person.handicap {
        w.row(
            place.field("handicap"),
            &HandicapRow {
                veranstaltungs_id: Cell::Value(person.id),
                dbs_id: optional_text_cell(handicap.dbs_id.as_ref()),
                ipc_id: optional_text_cell(handicap.ipc_id.as_ref()),
                startklasse: Cell::Value(handicap.startklasse.clone()),
                startklasse_brust: Cell::Value(handicap.brust.clone()),
                startklasse_lagen: Cell::Value(handicap.lagen.clone()),
                exceptions: optional_text_cell(handicap.exceptions.as_ref()),
            },
        );
    }
    for (index, start) in person.starts.iter().enumerate() {
        w.row(
            place.at("starts", index),
            &StartpnRow {
                veranstaltungs_id: Cell::Value(person.id),
                wettkampfnummer: Cell::Value(start.wettkampf),
                meldezeit: start.meldezeit.into(),
            },
        );
    }
}

fn write_staffel(staffel: &Staffel, place: Place, w: &mut RowWriter<'_>) {
    let (typ, von, bis) = staffel.klasse.to_cells();
    w.row(
        place,
        &StmeldungRow {
            nummer_der_mannschaft: Cell::Value(staffel.mannschaft),
            veranstaltungs_id_staffel: Cell::Value(staffel.id),
            wertungsklasse_typ: Cell::Value(typ),
            mindest_jg_ak: text_cell(&von),
            maximal_jg_ak: text_cell(&bis),
            name_der_staffel: optional_text_cell(staffel.name.as_ref()),
        },
    );
    for (index, start) in staffel.starts.iter().enumerate() {
        let place = place.at("starts", index);
        w.row(
            place,
            &StartstRow {
                veranstaltungs_id_staffel: Cell::Value(staffel.id),
                wettkampfnummer: Cell::Value(start.wettkampf),
                meldezeit: start.meldezeit.into(),
            },
        );
        for (index, schwimmer) in start.besetzung.iter().enumerate() {
            w.row(
                place.at("besetzung", index),
                &StaffelpersonRow {
                    veranstaltungs_id_staffel: Cell::Value(staffel.id),
                    wettkampfnummer: Cell::Value(start.wettkampf),
                    veranstaltungs_id: Cell::Value(schwimmer.person),
                    startnummer: Cell::Value(schwimmer.position),
                },
            );
        }
    }
}
