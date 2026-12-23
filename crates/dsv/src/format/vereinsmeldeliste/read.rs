use alloc::{collections::BTreeMap, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Place, Report};
use crate::format::RowSource;
use crate::format::common::{
    KontaktCells, Rows, WettkampfCells, only, optional_text, read_erzeuger, read_veranstaltung,
    skip, text,
};
use crate::format::reader::SourceRow;
use crate::model::vereinsmeldeliste::{
    Abschnitt, Einsatz, Handicap, Kampfrichter, Meldungsart, Person, Staffel, Staffelschwimmer,
    Staffelstart, Start, Trainer, Verein, Wettkampf,
};
use crate::model::{Kontakt, Vereinsmeldeliste};
use crate::schema::codes::{
    Geschlecht, Kampfrichtergruppe, Startklasse, StartklasseBrust, StartklasseLagen,
};
use crate::schema::vereinsmeldeliste::{
    AbschnittRow, AnsprechpartnerRow, ErzeugerRow, HandicapRow, KariabschnittRow, KarimeldungRow,
    MeldungRow, PnmeldungRow, StaffelpersonRow, StartpnRow, StartstRow, StmeldungRow, TrainerRow,
    VeranstaltungRow, VereinRow, WettkampfRow,
};
use crate::value::Wertungsklasse;

/// Alle Zeilen, nach Element getrennt: Eine Datei darf Verweise vor ihrem Ziel nennen.
#[derive(Default)]
struct Sorted<'a> {
    erzeuger: Rows<'a, ErzeugerRow<'a>>,
    veranstaltung: Rows<'a, VeranstaltungRow<'a>>,
    abschnitte: Rows<'a, AbschnittRow<'a>>,
    wettkaempfe: Rows<'a, WettkampfRow<'a>>,
    verein: Rows<'a, VereinRow<'a>>,
    ansprechpartner: Rows<'a, AnsprechpartnerRow<'a>>,
    kampfrichter: Rows<'a, KarimeldungRow<'a>>,
    einsaetze: Rows<'a, KariabschnittRow<'a>>,
    trainer: Rows<'a, TrainerRow<'a>>,
    personen: Rows<'a, PnmeldungRow<'a>>,
    handicaps: Rows<'a, HandicapRow<'a>>,
    starts: Rows<'a, StartpnRow<'a>>,
    staffeln: Rows<'a, StmeldungRow<'a>>,
    staffelstarts: Rows<'a, StartstRow<'a>>,
    staffelpersonen: Rows<'a, StaffelpersonRow<'a>>,
}

impl<'a> Sorted<'a> {
    fn push(&mut self, source: SourceRow<'a>, row: MeldungRow<'a>) {
        match row {
            MeldungRow::ErzeugerRow(row) => self.erzeuger.push((source, row)),
            MeldungRow::VeranstaltungRow(row) => self.veranstaltung.push((source, row)),
            MeldungRow::AbschnittRow(row) => self.abschnitte.push((source, row)),
            MeldungRow::WettkampfRow(row) => self.wettkaempfe.push((source, row)),
            MeldungRow::VereinRow(row) => self.verein.push((source, row)),
            MeldungRow::AnsprechpartnerRow(row) => self.ansprechpartner.push((source, row)),
            MeldungRow::KarimeldungRow(row) => self.kampfrichter.push((source, row)),
            MeldungRow::KariabschnittRow(row) => self.einsaetze.push((source, row)),
            MeldungRow::TrainerRow(row) => self.trainer.push((source, row)),
            MeldungRow::PnmeldungRow(row) => self.personen.push((source, row)),
            MeldungRow::HandicapRow(row) => self.handicaps.push((source, row)),
            MeldungRow::StartpnRow(row) => self.starts.push((source, row)),
            MeldungRow::StmeldungRow(row) => self.staffeln.push((source, row)),
            MeldungRow::StartstRow(row) => self.staffelstarts.push((source, row)),
            MeldungRow::StaffelpersonRow(row) => self.staffelpersonen.push((source, row)),
        }
    }
}

/// Baut das Modell aus den Zeilen einer Vereinsmeldeliste.
pub(crate) fn read(source: &RowSource<'_>, report: &mut Report) -> Vereinsmeldeliste {
    let mut rows = Sorted::default();
    source.for_each(report, |source, report| {
        let row = source.read(report, |name, cells| MeldungRow::read(name, cells));
        if let Some(row) = row {
            rows.push(source, row);
        }
    });
    Vereinsmeldeliste {
        listenart: Meldungsart::Vereinsmeldeliste,
        erzeuger: read_erzeuger(rows.erzeuger, report),
        veranstaltung: read_veranstaltung(rows.veranstaltung, report),
        abschnitte: abschnitte(rows.abschnitte, report),
        wettkaempfe: wettkaempfe(rows.wettkaempfe, report),
        verein: verein(rows.verein, report),
        ansprechpartner: ansprechpartner(rows.ansprechpartner, report),
        kampfrichter: kampfrichter(rows.kampfrichter, rows.einsaetze, report),
        trainer: trainer(rows.trainer, report),
        personen: personen(rows.personen, rows.handicaps, rows.starts, report),
        staffeln: staffeln(rows.staffeln, rows.staffelstarts, rows.staffelpersonen, report),
        losses: Vec::new(),
    }
}

fn abschnitte(rows: Rows<'_, AbschnittRow<'_>>, report: &mut Report) -> Vec<Abschnitt> {
    let mut abschnitte = Vec::new();
    for (source, row) in rows {
        let AbschnittRow { abschnittsnr, abschnittsdatum, anfangszeit, relative_angabe } = row;
        let Some(nummer) = abschnittsnr.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("abschnitte", abschnitte.len()));
        abschnitte.push(Abschnitt {
            nummer,
            datum: abschnittsdatum.value(),
            anfangszeit: anfangszeit.value(),
            relativ: relative_angabe.value().unwrap_or_default(),
        });
    }
    abschnitte
}

fn wettkaempfe(rows: Rows<'_, WettkampfRow<'_>>, report: &mut Report) -> Vec<Wettkampf> {
    let mut wettkaempfe = Vec::new();
    for (source, row) in rows {
        let WettkampfRow {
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
        } = row;
        let cells = WettkampfCells {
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
        };
        let Some(kern) = cells.read(source, report) else { continue };
        let place = Place::ROOT.at("wettkaempfe", wettkaempfe.len());
        report.locate(source.line, place);
        wettkaempfe.push(Wettkampf {
            nummer: kern.key.nummer,
            art: kern.key.art,
            abschnitt: kern.abschnitt,
            strecke: kern.strecke,
            technik: kern.technik,
            ausuebung: kern.ausuebung,
            geschlecht: kern.geschlecht,
            qualifikation: kern.qualifikation,
            kommentar: source.kommentar(place, report),
        });
    }
    wettkaempfe
}

fn verein(rows: Rows<'_, VereinRow<'_>>, report: &mut Report) -> Verein {
    let Some((source, row)) = only(rows, report) else { return Verein::new("", "") };
    let VereinRow {
        vereinsbezeichnung,
        vereinskennzahl,
        landesschwimmverband,
        nationenkuerzel,
        lastschrift,
    } = row;
    report.locate(source.line, Place::ROOT.field("verein"));
    Verein {
        name: text(vereinsbezeichnung),
        kennzahl: vereinskennzahl.value(),
        landesverband: landesschwimmverband.value(),
        nation: text(nationenkuerzel),
        lastschrift: lastschrift.value(),
    }
}

fn ansprechpartner(rows: Rows<'_, AnsprechpartnerRow<'_>>, report: &mut Report) -> Kontakt {
    let Some((source, row)) = only(rows, report) else { return Kontakt::new("", "") };
    let AnsprechpartnerRow { name, strasse, plz, ort, land, telefon, fax, email } = row;
    report.locate(source.line, Place::ROOT.field("ansprechpartner"));
    KontaktCells { name, strasse, plz, ort, land, telefon, fax, email }.read()
}

fn kampfrichter(
    rows: Rows<'_, KarimeldungRow<'_>>,
    einsaetze: Rows<'_, KariabschnittRow<'_>>,
    report: &mut Report,
) -> Vec<Kampfrichter> {
    let mut list = Vec::new();
    let mut known = BTreeMap::new();
    for (source, row) in rows {
        let KarimeldungRow { nummer_kampfrichter, name, kampfrichtergruppe, geschlecht } = row;
        let Some(nummer) = nummer_kampfrichter.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("kampfrichter", list.len()));
        known.entry(nummer).or_insert(list.len());
        list.push(Kampfrichter {
            nummer: Some(nummer),
            name: text(name),
            gruppe: kampfrichtergruppe.value().unwrap_or_else(Kampfrichtergruppe::missing),
            geschlecht: geschlecht.value(),
            einsaetze: Vec::new(),
        });
    }
    for (source, row) in einsaetze {
        let KariabschnittRow { nummer_kampfrichter, abschnittsnummer, einsatzwunsch } = row;
        let index = nummer_kampfrichter.value().and_then(|nummer| known.get(&nummer).copied());
        let person = index.and_then(|index| Some((index, list.get_mut(index)?)));
        let (Some((index, person)), Some(abschnitt)) = (person, abschnittsnummer.value()) else {
            skip(source, report);
            continue;
        };
        let place = Place::ROOT.at("kampfrichter", index).at("einsaetze", person.einsaetze.len());
        report.locate(source.line, place);
        person.einsaetze.push(Einsatz { abschnitt, wunsch: einsatzwunsch.value() });
    }
    list
}

fn trainer(rows: Rows<'_, TrainerRow<'_>>, report: &mut Report) -> Vec<Trainer> {
    let mut list = Vec::new();
    for (source, row) in rows {
        let TrainerRow { nummer_trainer, name, geschlecht } = row;
        let Some(nummer) = nummer_trainer.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("trainer", list.len()));
        list.push(Trainer { nummer, name: text(name), geschlecht: geschlecht.value() });
    }
    list
}

fn personen(
    rows: Rows<'_, PnmeldungRow<'_>>,
    handicaps: Rows<'_, HandicapRow<'_>>,
    starts: Rows<'_, StartpnRow<'_>>,
    report: &mut Report,
) -> Vec<Person> {
    let mut list = Vec::new();
    let mut known = BTreeMap::new();
    for (source, row) in rows {
        let PnmeldungRow {
            name,
            dsv_id,
            veranstaltungs_id,
            geschlecht,
            jahrgang,
            altersklasse,
            nummer_trainer,
            nationalitaet_1,
            nationalitaet_2,
            nationalitaet_3,
        } = row;
        let Some(id) = veranstaltungs_id.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("personen", list.len()));
        known.entry(id).or_insert(list.len());
        let nationen = [nationalitaet_1, nationalitaet_2, nationalitaet_3];
        list.push(Person {
            id,
            name: text(name),
            dsv_id: dsv_id.value(),
            geschlecht: geschlecht.value().unwrap_or_else(Geschlecht::missing),
            jahrgang: jahrgang.value(),
            altersklasse: altersklasse.value(),
            trainer: nummer_trainer.value(),
            nationen: nationen.into_iter().filter_map(optional_text).collect(),
            handicap: None,
            starts: Vec::new(),
        });
    }
    let find = |id: Option<u32>| id.and_then(|id| known.get(&id).copied());
    for (source, row) in handicaps {
        let HandicapRow {
            veranstaltungs_id,
            dbs_id,
            ipc_id,
            startklasse,
            startklasse_brust,
            startklasse_lagen,
            exceptions,
        } = row;
        let index = find(veranstaltungs_id.value());
        let Some((index, person)) = index.and_then(|i| Some((i, list.get_mut(i)?))) else {
            skip(source, report);
            continue;
        };
        let handicap = Handicap {
            dbs_id: optional_text(dbs_id),
            ipc_id: optional_text(ipc_id),
            startklasse: startklasse.value().unwrap_or_else(Startklasse::missing),
            brust: startklasse_brust.value().unwrap_or_else(StartklasseBrust::missing),
            lagen: startklasse_lagen.value().unwrap_or_else(StartklasseLagen::missing),
            exceptions: optional_text(exceptions),
        };
        match &person.handicap {
            None => {
                report.locate(source.line, Place::ROOT.at("personen", index).field("handicap"));
                person.handicap = Some(handicap);
            }
            Some(first) if *first == handicap => {}
            Some(_) => {
                let code = DiagnosticCode::ConflictingRows;
                report.skip(source.line, source.def.name, source.text, code);
            }
        }
    }
    for (source, row) in starts {
        let StartpnRow { veranstaltungs_id, wettkampfnummer, meldezeit } = row;
        let index = find(veranstaltungs_id.value());
        let person = index.and_then(|i| Some((i, list.get_mut(i)?)));
        let (Some((index, person)), Some(wettkampf)) = (person, wettkampfnummer.value()) else {
            skip(source, report);
            continue;
        };
        let place = Place::ROOT.at("personen", index).at("starts", person.starts.len());
        report.locate(source.line, place);
        // Ein doppelter Start bleibt stehen; dass es ihn zweimal gibt, melden die Zeilenregeln.
        person.starts.push(Start { wettkampf, meldezeit: meldezeit.value() });
    }
    list
}

fn staffeln(
    rows: Rows<'_, StmeldungRow<'_>>,
    starts: Rows<'_, StartstRow<'_>>,
    besetzung: Rows<'_, StaffelpersonRow<'_>>,
    report: &mut Report,
) -> Vec<Staffel> {
    let mut list = Vec::new();
    let mut known = BTreeMap::new();
    for (source, row) in rows {
        let StmeldungRow {
            nummer_der_mannschaft,
            veranstaltungs_id_staffel,
            wertungsklasse_typ,
            mindest_jg_ak,
            maximal_jg_ak,
            name_der_staffel,
        } = row;
        let (Some(id), Some(mannschaft)) =
            (veranstaltungs_id_staffel.value(), nummer_der_mannschaft.value())
        else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("staffeln", list.len()));
        known.entry(id).or_insert(list.len());
        list.push(Staffel {
            id,
            mannschaft,
            klasse: Wertungsklasse::from_cells(
                wertungsklasse_typ.value(),
                mindest_jg_ak.raw(),
                maximal_jg_ak.raw(),
            ),
            name: optional_text(name_der_staffel),
            starts: Vec::new(),
        });
    }
    // Die Besetzung nennt Staffel und Wettkampf; gemeint ist deren erster Start.
    let mut known_starts = BTreeMap::new();
    for (source, row) in starts {
        let StartstRow { veranstaltungs_id_staffel, wettkampfnummer, meldezeit } = row;
        let index = veranstaltungs_id_staffel.value().and_then(|id| known.get(&id).copied());
        let staffel = index.and_then(|i| Some((i, list.get_mut(i)?)));
        let (Some((index, staffel)), Some(wettkampf)) = (staffel, wettkampfnummer.value()) else {
            skip(source, report);
            continue;
        };
        let position = staffel.starts.len();
        report.locate(source.line, Place::ROOT.at("staffeln", index).at("starts", position));
        known_starts.entry((index, wettkampf)).or_insert(position);
        staffel.starts.push(Staffelstart {
            wettkampf,
            meldezeit: meldezeit.value(),
            besetzung: Vec::new(),
        });
    }
    for (source, row) in besetzung {
        let StaffelpersonRow {
            veranstaltungs_id_staffel,
            wettkampfnummer,
            veranstaltungs_id,
            startnummer,
        } = row;
        let key = veranstaltungs_id_staffel
            .value()
            .and_then(|id| known.get(&id).copied())
            .zip(wettkampfnummer.value());
        let start = key.and_then(|key| {
            let position = *known_starts.get(&key)?;
            Some((key.0, position, list.get_mut(key.0)?.starts.get_mut(position)?))
        });
        let (Some((index, number, start)), Some(person), Some(position)) =
            (start, veranstaltungs_id.value(), startnummer.value())
        else {
            skip(source, report);
            continue;
        };
        let place = Place::ROOT.at("staffeln", index).at("starts", number);
        report.locate(source.line, place.at("besetzung", start.besetzung.len()));
        start.besetzung.push(Staffelschwimmer { position, person });
    }
    list
}
