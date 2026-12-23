use alloc::string::String;

use crate::diagnostic::{DiagnosticCode, Finding, Place};
use crate::format::RowWriter;
use crate::format::common::{
    WettkampfKern, optional_text_cell, text_cell, write_ausrichter, write_erzeuger,
    write_veranstalter, write_veranstaltung, write_wertungen,
};
use crate::model::Ergebnisliste;
use crate::model::ergebnisliste::{
    Disqualifiziert, Ergebnisart, Person, Platzierung, Staffel, Staffelstart, Start,
};
use crate::schema::Cell;
use crate::schema::ergebnisliste::{
    AbschnittRow, KampfgerichtRow, PersonRow, PersonenergebnisRow, PnergebnisRow, PnreaktionRow,
    PnzwischenzeitRow, StabloeseRow, StaffelRow, StaffelergebnisRow, StaffelpersonRow,
    StergebnisRow, StzwischenzeitRow, VereinRow,
};
use crate::value::Wertungsklasse;

/// Höchstens so viele Staatsangehörigkeiten passen in eine Zeile.
const MAX_NATIONEN: usize = 3;

/// Schreibt das Modell als Zeilen der Listenart, die es nennt.
///
/// Zu jeder Person und Staffel stehen ihre Zeiten gleich dahinter, wie in den Beispielen
/// der Norm.
pub(crate) fn write(liste: &Ergebnisliste, w: &mut RowWriter<'_>) {
    head(liste, w);
    match liste.listenart {
        Ergebnisart::Wettkampfergebnisliste => {
            for (index, person) in liste.personen.iter().enumerate() {
                protokoll_person(person, Place::ROOT.at("personen", index), w);
            }
            for (index, staffel) in liste.staffeln.iter().enumerate() {
                protokoll_staffel(staffel, Place::ROOT.at("staffeln", index), w);
            }
        }
        Ergebnisart::Vereinsergebnisliste => {
            for (index, person) in liste.personen.iter().enumerate() {
                verein_person(person, Place::ROOT.at("personen", index), w);
            }
            for (index, staffel) in liste.staffeln.iter().enumerate() {
                verein_staffel(staffel, Place::ROOT.at("staffeln", index), w);
            }
        }
    }
}

fn head(liste: &Ergebnisliste, w: &mut RowWriter<'_>) {
    write_erzeuger(&liste.erzeuger, w);
    write_veranstaltung(&liste.veranstaltung, w);
    write_veranstalter(&liste.veranstalter, w);
    if let Some(ausrichter) = &liste.ausrichter {
        write_ausrichter(ausrichter, w);
    }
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
    for (index, kampfrichter) in liste.kampfgericht.iter().enumerate() {
        w.row(
            Place::ROOT.at("kampfgericht", index),
            &KampfgerichtRow {
                abschnittsnr: Cell::Value(kampfrichter.abschnitt),
                position: Cell::Value(kampfrichter.position.clone()),
                name_kampfrichter: text_cell(&kampfrichter.name),
                verein_des_kampfrichters: text_cell(&kampfrichter.verein),
            },
        );
    }
    wettkaempfe(liste, w);
    for (index, verein) in liste.vereine.iter().enumerate() {
        w.row(
            Place::ROOT.at("vereine", index),
            &VereinRow {
                vereinsbezeichnung: text_cell(&verein.name),
                vereinskennzahl: verein.kennzahl.into(),
                landesschwimmverband: verein.landesverband.into(),
                nationenkuerzel: text_cell(&verein.nation),
            },
        );
    }
}

fn wettkaempfe(liste: &Ergebnisliste, w: &mut RowWriter<'_>) {
    for (index, wettkampf) in liste.wettkaempfe.iter().enumerate() {
        let kern = WettkampfKern {
            key: wettkampf.key(),
            abschnitt: wettkampf.abschnitt,
            strecke: wettkampf.strecke,
            technik: wettkampf.technik.clone(),
            ausuebung: wettkampf.ausuebung.clone(),
            geschlecht: wettkampf.geschlecht.clone(),
            qualifikation: wettkampf.qualifikation.clone(),
        };
        let row = kern.cells().join(wettkampf.bestenliste.clone());
        let place = Place::ROOT.at("wettkaempfe", index);
        w.row(place, &row);
        w.kommentar(place, "WETTKAMPF", wettkampf.kommentar.as_ref());
    }
    write_wertungen(&liste.wettkaempfe, w);
}

/// Meldet Staatsangehörigkeiten, für die kein Feld da ist.
fn check_nationen(nationen: &[String], place: Place, w: &mut RowWriter<'_>) {
    if nationen.len() > MAX_NATIONEN {
        w.report.push(
            Finding::new(DiagnosticCode::InvalidValue)
                .place(place.field("nationen"))
                .value(nationen.join(", "))
                .expected("0..3"),
        );
    }
}

/// Verteilt die Staatsangehörigkeiten auf die drei Felder.
fn nationen(nationen: &[String]) -> [Cell<'_, &str>; 3] {
    let nation = |index: usize| optional_text_cell(nationen.get(index));
    [nation(0), nation(1), nation(2)]
}

fn protokoll_person(person: &Person, place: Place, w: &mut RowWriter<'_>) {
    if person.starts.is_empty() {
        w.report
            .push(Finding::new(DiagnosticCode::NotInListenart).place(place).element("PNERGEBNIS"));
    }
    check_nationen(&person.nationen, place, w);
    for (index, start) in person.starts.iter().enumerate() {
        let place = place.at("starts", index);
        for (index, platzierung) in start.platzierungen.iter().enumerate() {
            let Platzierung { wertung, platz } = platzierung;
            let [nationalitaet_1, nationalitaet_2, nationalitaet_3] = nationen(&person.nationen);
            w.row(
                place.at("platzierungen", index),
                &PnergebnisRow {
                    wettkampfnr: Cell::Value(start.wettkampf.nummer),
                    wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                    wertungs_id: Cell::Value(*wertung),
                    platz: (*platz).into(),
                    grund_der_nichtwertung: start.nichtwertung.clone().into(),
                    name: text_cell(&person.name),
                    dsv_id: person.dsv_id.into(),
                    veranstaltungs_id: Cell::Value(person.id),
                    geschlecht: Cell::Value(person.geschlecht.clone()),
                    jahrgang: person.jahrgang.into(),
                    altersklasse: person.altersklasse.into(),
                    verein: text_cell(&person.verein.name),
                    vereinskennzahl: person.verein.kennzahl.into(),
                    endzeit: start.endzeit.into(),
                    disqualifikationsbemerkung: optional_text_cell(start.bemerkung.as_ref()),
                    erhoehtes_nachtraegliches_meldegeld: start.enm.clone().into(),
                    nationalitaet_1,
                    nationalitaet_2,
                    nationalitaet_3,
                },
            );
        }
        einzelzeiten(person.id, start, place, w);
    }
}

fn verein_person(person: &Person, place: Place, w: &mut RowWriter<'_>) {
    let [nationalitaet_1, nationalitaet_2, nationalitaet_3] = nationen(&person.nationen);
    check_nationen(&person.nationen, place, w);
    w.row(
        place,
        &PersonRow {
            name: text_cell(&person.name),
            dsv_id: person.dsv_id.into(),
            veranstaltungs_id: Cell::Value(person.id),
            geschlecht: Cell::Value(person.geschlecht.clone()),
            jahrgang: person.jahrgang.into(),
            altersklasse: person.altersklasse.into(),
            nationalitaet_1,
            nationalitaet_2,
            nationalitaet_3,
        },
    );
    for (index, start) in person.starts.iter().enumerate() {
        let place = place.at("starts", index);
        for (index, platzierung) in start.platzierungen.iter().enumerate() {
            let Platzierung { wertung, platz } = platzierung;
            w.row(
                place.at("platzierungen", index),
                &PersonenergebnisRow {
                    veranstaltungs_id: Cell::Value(person.id),
                    wettkampfnr: Cell::Value(start.wettkampf.nummer),
                    wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                    wertungs_id: Cell::Value(*wertung),
                    platz: (*platz).into(),
                    endzeit: start.endzeit.into(),
                    grund_der_nichtwertung: start.nichtwertung.clone().into(),
                    disqualifikationsbemerkung: optional_text_cell(start.bemerkung.as_ref()),
                    erhoehtes_nachtraegliches_meldegeld: start.enm.clone().into(),
                },
            );
        }
        einzelzeiten(person.id, start, place, w);
    }
}

fn einzelzeiten(id: u32, start: &Start, place: Place, w: &mut RowWriter<'_>) {
    for (index, zwischenzeit) in start.zwischenzeiten.iter().enumerate() {
        w.row(
            place.at("zwischenzeiten", index),
            &PnzwischenzeitRow {
                veranstaltungs_id: Cell::Value(id),
                wettkampfnr: Cell::Value(start.wettkampf.nummer),
                wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                distanz: Cell::Value(zwischenzeit.meter),
                zwischenzeit: Cell::Value(zwischenzeit.zeit),
            },
        );
    }
    if let Some(reaktion) = &start.reaktion {
        w.row(
            place.field("reaktion"),
            &PnreaktionRow {
                veranstaltungs_id: Cell::Value(id),
                wettkampfnr: Cell::Value(start.wettkampf.nummer),
                wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                art: Cell::Value(reaktion.vor_signal),
                reaktionszeit: Cell::Value(reaktion.zeit),
            },
        );
    }
}

fn protokoll_staffel(staffel: &Staffel, place: Place, w: &mut RowWriter<'_>) {
    if staffel.starts.is_empty() {
        w.report
            .push(Finding::new(DiagnosticCode::NotInListenart).place(place).element("STERGEBNIS"));
    }
    if staffel.klasse.is_some() {
        w.report.push(
            Finding::new(DiagnosticCode::NotInListenart)
                .place(place)
                .element("STAFFEL")
                .field("wertungsklasseTyp"),
        );
    }
    for (index, start) in staffel.starts.iter().enumerate() {
        let place = place.at("starts", index);
        for (index, platzierung) in start.platzierungen.iter().enumerate() {
            let Platzierung { wertung, platz } = platzierung;
            w.row(
                place.at("platzierungen", index),
                &StergebnisRow {
                    wettkampfnr: Cell::Value(start.wettkampf.nummer),
                    wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                    wertungs_id: Cell::Value(*wertung),
                    platz: (*platz).into(),
                    grund_der_nichtwertung: start.nichtwertung.clone().into(),
                    nummer_der_mannschaft: Cell::Value(staffel.mannschaft),
                    veranstaltungs_id: Cell::Value(staffel.id),
                    verein: text_cell(&staffel.verein.name),
                    vereinskennzahl: staffel.verein.kennzahl.into(),
                    endzeit: start.endzeit.into(),
                    startnummer_disqualifiziert: startnummer(start.disqualifiziert),
                    disqualifikationsbemerkung: optional_text_cell(start.bemerkung.as_ref()),
                    erhoehtes_nachtraegliches_meldegeld: start.enm.clone().into(),
                },
            );
        }
        besetzung(staffel.id, start, place, w);
        staffelzeiten(staffel.id, start, place, w);
    }
}

fn verein_staffel(staffel: &Staffel, place: Place, w: &mut RowWriter<'_>) {
    let fields = staffel.klasse.as_ref().map(Wertungsklasse::to_cells);
    let (typ, von, bis) = match fields {
        Some((typ, von, bis)) => (Some(typ), Some(von), Some(bis)),
        None => (None, None, None),
    };
    w.row(
        place,
        &StaffelRow {
            nummer_der_mannschaft: Cell::Value(staffel.mannschaft),
            veranstaltungs_id_staffel: Cell::Value(staffel.id),
            wertungsklasse_typ: typ.into(),
            mindest_jg_ak: optional_text_cell(von.as_ref()),
            maximal_jg_ak: optional_text_cell(bis.as_ref()),
        },
    );
    for (index, start) in staffel.starts.iter().enumerate() {
        let place = place.at("starts", index);
        besetzung(staffel.id, start, place, w);
        for (index, platzierung) in start.platzierungen.iter().enumerate() {
            let Platzierung { wertung, platz } = platzierung;
            w.row(
                place.at("platzierungen", index),
                &StaffelergebnisRow {
                    veranstaltungs_id_staffel: Cell::Value(staffel.id),
                    wettkampfnr: Cell::Value(start.wettkampf.nummer),
                    wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                    wertungs_id: Cell::Value(*wertung),
                    platz: (*platz).into(),
                    endzeit: start.endzeit.into(),
                    grund_der_nichtwertung: start.nichtwertung.clone().into(),
                    startnummer_disqualifiziert: startnummer(start.disqualifiziert),
                    disqualifikationsbemerkung: optional_text_cell(start.bemerkung.as_ref()),
                    erhoehtes_nachtraegliches_meldegeld: start.enm.clone().into(),
                },
            );
        }
        staffelzeiten(staffel.id, start, place, w);
    }
}

fn startnummer(disqualifiziert: Option<Disqualifiziert>) -> Cell<'static, u8> {
    disqualifiziert
        .map(|who| match who {
            Disqualifiziert::Staffel => 0,
            Disqualifiziert::Position(position) => position,
        })
        .into()
}

fn besetzung(id: u32, start: &Staffelstart, place: Place, w: &mut RowWriter<'_>) {
    for (index, schwimmer) in start.besetzung.iter().enumerate() {
        let place = place.at("besetzung", index);
        check_nationen(&schwimmer.nationen, place, w);
        let [nationalitaet_1, nationalitaet_2, nationalitaet_3] = nationen(&schwimmer.nationen);
        w.row(
            place,
            &StaffelpersonRow {
                veranstaltungs_id_staffel: Cell::Value(id),
                wettkampfnr: Cell::Value(start.wettkampf.nummer),
                wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                name: text_cell(&schwimmer.name),
                dsv_id: schwimmer.dsv_id.into(),
                startnummer: Cell::Value(schwimmer.position),
                geschlecht: Cell::Value(schwimmer.geschlecht.clone()),
                jahrgang: schwimmer.jahrgang.into(),
                altersklasse: schwimmer.altersklasse.into(),
                nationalitaet_1,
                nationalitaet_2,
                nationalitaet_3,
            },
        );
    }
}

fn staffelzeiten(id: u32, start: &Staffelstart, place: Place, w: &mut RowWriter<'_>) {
    for (index, zwischenzeit) in start.zwischenzeiten.iter().enumerate() {
        w.row(
            place.at("zwischenzeiten", index),
            &StzwischenzeitRow {
                veranstaltungs_id_staffel: Cell::Value(id),
                wettkampfnr: Cell::Value(start.wettkampf.nummer),
                wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                startnummer: Cell::Value(zwischenzeit.position),
                distanz: Cell::Value(zwischenzeit.meter),
                zwischenzeit: Cell::Value(zwischenzeit.zeit),
            },
        );
    }
    for (index, abloese) in start.abloesen.iter().enumerate() {
        w.row(
            place.at("abloesen", index),
            &StabloeseRow {
                veranstaltungs_id_staffel: Cell::Value(id),
                wettkampfnr: Cell::Value(start.wettkampf.nummer),
                wettkampfart: Cell::Value(start.wettkampf.art.clone()),
                startnummer: Cell::Value(abloese.position),
                art: Cell::Value(abloese.vor_signal),
                reaktionszeit: Cell::Value(abloese.zeit),
            },
        );
    }
}
