//! Ausschreibung: Zeilen ↔ [`Wettkampfdefinitionsliste`].

use alloc::{collections::BTreeMap, vec::Vec};

use super::common::{
    self, KontaktCells, MitWertungen, Rows, WettkampfCells, WettkampfKern, only, optional_text,
    optional_text_cell, read_ausrichter, read_erzeuger, read_veranstalter, read_veranstaltung,
    read_wertung, skip, text, text_cell, wettkampf_key, write_ausrichter, write_erzeuger,
    write_veranstalter, write_veranstaltung, write_wertungen,
};
use super::{RowSource, RowWriter};
use crate::diagnostic::{Place, Report};
use crate::format::reader::SourceRow;
use crate::model::wettkampfdefinitionsliste::{
    Abschnitt, Bankverbindung, Meldegeld, Meldeschluss, Nachweis, Pflichtzeit, Schwimmhalle,
    Wettkampf,
};
use crate::model::{Wertung, WettkampfKey, Wettkampfdefinitionsliste};
use crate::schema::Cell;
use crate::schema::codes::{Bestenliste, Geschlecht, Meldegeldtyp, Nachweisbahn};
use crate::schema::wettkampfdefinitionsliste::{
    AbschnittRow, AusrichterRow, AusschreibungimnetzRow, BankverbindungRow, BesonderesRow,
    DefinitionRow, ErzeugerRow, LastschriftRow, MeldeadresseRow, MeldegeldRow, MeldeschlussRow,
    NachweisRow, PflichtzeitRow, VeranstalterRow, VeranstaltungRow, VeranstaltungsortRow,
    WertungRow, WettkampfRow,
};
use crate::value::Wertungsklasse;

/// Feldname im Modell zu einem Feld der Norm; `None`, wenn das Feld nur ein Verweis auf den
/// Wettkampf ist, zu dem die Zeile gehört.
pub(crate) fn model_field(element: &str, field: &str) -> Option<&'static str> {
    Some(match (element, field) {
        ("VERANSTALTUNGSORT", "nameSchwimmhalle") => "name",
        ("VERANSTALTUNGSORT" | "MELDEADRESSE", field) => return common::kontakt_field(field),
        ("AUSSCHREIBUNGIMNETZ", _) => "ausschreibungImNetz",
        ("MELDESCHLUSS", "datum") => "datum",
        ("MELDESCHLUSS", "uhrzeit") => "uhrzeit",
        ("BANKVERBINDUNG", "nameDerBank") => "bank",
        ("BANKVERBINDUNG", "iban") => "iban",
        ("BANKVERBINDUNG", "bic") => "bic",
        ("BANKVERBINDUNG", "kontoinhaber") => "kontoinhaber",
        ("LASTSCHRIFT", _) => "lastschrift",
        ("BESONDERES", _) => "besonderes",
        ("NACHWEIS", "nachweisVon") => "von",
        ("NACHWEIS", "nachweisBis") => "bis",
        ("NACHWEIS", "bahnlaenge") => "bahnlaenge",
        ("ABSCHNITT", "einlass") => "einlass",
        ("ABSCHNITT", "kampfrichtersitzung") => "kampfrichtersitzung",
        ("PFLICHTZEIT", "pflichtzeit") => "zeit",
        ("MELDEGELD", "meldegeldTyp") => "art",
        ("MELDEGELD", "betrag") => "betrag",
        ("MELDEGELD", "wettkampfnr") => "wettkampf",
        _ => return common::model_field(element, field),
    })
}

impl MitWertungen for Wettkampf {
    fn key(&self) -> WettkampfKey {
        self.key()
    }

    fn geschlecht(&self) -> &Geschlecht {
        &self.geschlecht
    }

    fn wertungen(&self) -> &[Wertung] {
        &self.wertungen
    }

    fn wertungen_mut(&mut self) -> &mut Vec<Wertung> {
        &mut self.wertungen
    }
}

/// Alle Zeilen, nach Element getrennt. Wertungen und Pflichtzeiten verweisen auf einen
/// Wettkampf; die Datei darf sie davor nennen.
#[derive(Default)]
struct Sorted<'a> {
    erzeuger: Rows<'a, ErzeugerRow<'a>>,
    veranstaltung: Rows<'a, VeranstaltungRow<'a>>,
    veranstaltungsort: Rows<'a, VeranstaltungsortRow<'a>>,
    ausschreibungimnetz: Rows<'a, AusschreibungimnetzRow<'a>>,
    veranstalter: Rows<'a, VeranstalterRow<'a>>,
    ausrichter: Rows<'a, AusrichterRow<'a>>,
    meldeadresse: Rows<'a, MeldeadresseRow<'a>>,
    meldeschluss: Rows<'a, MeldeschlussRow<'a>>,
    bankverbindung: Rows<'a, BankverbindungRow<'a>>,
    lastschrift: Rows<'a, LastschriftRow<'a>>,
    besonderes: Rows<'a, BesonderesRow<'a>>,
    nachweis: Rows<'a, NachweisRow<'a>>,
    abschnitte: Rows<'a, AbschnittRow<'a>>,
    wettkaempfe: Rows<'a, WettkampfRow<'a>>,
    wertungen: Rows<'a, WertungRow<'a>>,
    pflichtzeiten: Rows<'a, PflichtzeitRow<'a>>,
    meldegelder: Rows<'a, MeldegeldRow<'a>>,
}

impl<'a> Sorted<'a> {
    fn push(&mut self, source: SourceRow<'a>, row: DefinitionRow<'a>) {
        match row {
            DefinitionRow::ErzeugerRow(row) => self.erzeuger.push((source, row)),
            DefinitionRow::VeranstaltungRow(row) => self.veranstaltung.push((source, row)),
            DefinitionRow::VeranstaltungsortRow(row) => self.veranstaltungsort.push((source, row)),
            DefinitionRow::AusschreibungimnetzRow(row) => {
                self.ausschreibungimnetz.push((source, row));
            }
            DefinitionRow::VeranstalterRow(row) => self.veranstalter.push((source, row)),
            DefinitionRow::AusrichterRow(row) => self.ausrichter.push((source, row)),
            DefinitionRow::MeldeadresseRow(row) => self.meldeadresse.push((source, row)),
            DefinitionRow::MeldeschlussRow(row) => self.meldeschluss.push((source, row)),
            DefinitionRow::BankverbindungRow(row) => self.bankverbindung.push((source, row)),
            DefinitionRow::LastschriftRow(row) => self.lastschrift.push((source, row)),
            DefinitionRow::BesonderesRow(row) => self.besonderes.push((source, row)),
            DefinitionRow::NachweisRow(row) => self.nachweis.push((source, row)),
            DefinitionRow::AbschnittRow(row) => self.abschnitte.push((source, row)),
            DefinitionRow::WettkampfRow(row) => self.wettkaempfe.push((source, row)),
            DefinitionRow::WertungRow(row) => self.wertungen.push((source, row)),
            DefinitionRow::PflichtzeitRow(row) => self.pflichtzeiten.push((source, row)),
            DefinitionRow::MeldegeldRow(row) => self.meldegelder.push((source, row)),
        }
    }
}

/// Baut das Modell aus den Zeilen.
pub(crate) fn read(source: &RowSource<'_>, report: &mut Report) -> Wettkampfdefinitionsliste {
    let mut rows = Sorted::default();
    source.for_each(report, |source, report| {
        let row = source.read(report, |name, cells| DefinitionRow::read(name, cells));
        if let Some(row) = row {
            rows.push(source, row);
        }
    });

    let erzeuger = read_erzeuger(rows.erzeuger, report);
    let veranstaltung = read_veranstaltung(rows.veranstaltung, report);
    let veranstalter = read_veranstalter(rows.veranstalter, report);
    let mut liste = Wettkampfdefinitionsliste::new(erzeuger, veranstaltung, veranstalter);
    liste.schwimmhalle = read_schwimmhalle(rows.veranstaltungsort, report);
    if let Some((source, row)) = only(rows.ausschreibungimnetz, report) {
        let AusschreibungimnetzRow { internetadresse } = row;
        report.locate(source.line, Place::ROOT);
        liste.ausschreibung_im_netz = optional_text(internetadresse);
    }
    liste.ausrichter = read_ausrichter(rows.ausrichter, report);
    if let Some((source, row)) = only(rows.meldeadresse, report) {
        let MeldeadresseRow { name, strasse, plz, ort, land, telefon, fax, email } = row;
        report.locate(source.line, Place::ROOT.field("meldeadresse"));
        let cells = KontaktCells { name, strasse, plz, ort, land, telefon, fax, email };
        liste.meldeadresse = Some(cells.read());
    }
    if let Some((source, row)) = only(rows.meldeschluss, report) {
        let MeldeschlussRow { datum, uhrzeit } = row;
        report.locate(source.line, Place::ROOT.field("meldeschluss"));
        liste.meldeschluss = Some(Meldeschluss { datum: datum.value(), uhrzeit: uhrzeit.value() });
    }
    if let Some((source, row)) = only(rows.bankverbindung, report) {
        let BankverbindungRow { name_der_bank, iban, bic, kontoinhaber } = row;
        report.locate(source.line, Place::ROOT.field("bankverbindung"));
        liste.bankverbindung = Some(Bankverbindung {
            iban: text(iban),
            bank: optional_text(name_der_bank),
            bic: optional_text(bic),
            kontoinhaber: optional_text(kontoinhaber),
        });
    }
    if let Some((source, row)) = only(rows.lastschrift, report) {
        let LastschriftRow { hinweis } = row;
        report.locate(source.line, Place::ROOT);
        liste.lastschrift = hinweis.value();
    }
    if let Some((source, row)) = only(rows.besonderes, report) {
        let BesonderesRow { anmerkungen } = row;
        report.locate(source.line, Place::ROOT);
        // Eine leere Bemerkung ist keine. Dass die Zeile leer ist, ist schon gemeldet.
        liste.besonderes = optional_text(anmerkungen);
    }
    if let Some((source, row)) = only(rows.nachweis, report) {
        let NachweisRow { nachweis_von, nachweis_bis, bahnlaenge } = row;
        report.locate(source.line, Place::ROOT.field("nachweis"));
        liste.nachweis = Some(Nachweis {
            von: nachweis_von.value(),
            bis: nachweis_bis.value(),
            bahnlaenge: bahnlaenge.value().unwrap_or_else(Nachweisbahn::missing),
        });
    }
    liste.abschnitte = read_abschnitte(rows.abschnitte, report);
    let index = read_wettkaempfe(rows.wettkaempfe, &mut liste.wettkaempfe, report);
    for (source, row) in rows.wertungen {
        read_wertung(row, source, &mut liste.wettkaempfe, &index, report);
    }
    for (source, row) in rows.pflichtzeiten {
        read_pflichtzeit(row, source, &mut liste.wettkaempfe, &index, report);
    }
    for (source, row) in rows.meldegelder {
        let MeldegeldRow { meldegeld_typ, betrag, wettkampfnr } = row;
        // Ohne Betrag bliebe nur die Aussage „kostenlos“ oder gar keine.
        let Some(betrag) = betrag.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("meldegelder", liste.meldegelder.len()));
        liste.meldegelder.push(Meldegeld {
            art: meldegeld_typ.value().unwrap_or_else(Meldegeldtyp::missing),
            betrag,
            wettkampf: wettkampfnr.value(),
        });
    }
    liste
}

fn read_schwimmhalle(
    rows: Rows<'_, VeranstaltungsortRow<'_>>,
    report: &mut Report,
) -> Option<Schwimmhalle> {
    let (source, row) = only(rows, report)?;
    let VeranstaltungsortRow { name_schwimmhalle, strasse, plz, ort, land, telefon, fax, email } =
        row;
    report.locate(source.line, Place::ROOT.field("schwimmhalle"));
    Some(Schwimmhalle {
        name: text(name_schwimmhalle),
        ort: text(ort),
        land: text(land),
        strasse: optional_text(strasse),
        plz: optional_text(plz),
        telefon: optional_text(telefon),
        fax: optional_text(fax),
        email: optional_text(email),
    })
}

fn read_abschnitte(rows: Rows<'_, AbschnittRow<'_>>, report: &mut Report) -> Vec<Abschnitt> {
    let mut abschnitte = Vec::new();
    for (source, row) in rows {
        let AbschnittRow {
            abschnittsnr,
            abschnittsdatum,
            einlass,
            kampfrichtersitzung,
            anfangszeit,
            relative_angabe,
        } = row;
        let Some(nummer) = abschnittsnr.value() else {
            skip(source, report);
            continue;
        };
        report.locate(source.line, Place::ROOT.at("abschnitte", abschnitte.len()));
        abschnitte.push(Abschnitt {
            nummer,
            datum: abschnittsdatum.value(),
            einlass: einlass.value(),
            kampfrichtersitzung: kampfrichtersitzung.value(),
            anfangszeit: anfangszeit.value(),
            relativ: relative_angabe.value().unwrap_or_default(),
        });
    }
    abschnitte
}

/// Liest die Wettkämpfe und liefert zu Nummer und Art die Stelle des ersten.
fn read_wettkaempfe(
    rows: Rows<'_, WettkampfRow<'_>>,
    wettkaempfe: &mut Vec<Wettkampf>,
    report: &mut Report,
) -> BTreeMap<WettkampfKey, usize> {
    let mut index = BTreeMap::new();
    for (source, row) in rows {
        let (cells, bestenliste) = WettkampfCells::split(row);
        let Some(kern) = cells.read(source, report) else { continue };
        let WettkampfKern {
            key,
            abschnitt,
            strecke,
            technik,
            ausuebung,
            geschlecht,
            qualifikation,
        } = kern;
        let position = wettkaempfe.len();
        let place = Place::ROOT.at("wettkaempfe", position);
        report.locate(source.line, place);
        wettkaempfe.push(Wettkampf {
            nummer: key.nummer,
            art: key.art.clone(),
            abschnitt,
            strecke,
            technik,
            ausuebung,
            geschlecht,
            bestenliste: bestenliste.value().unwrap_or_else(Bestenliste::missing),
            qualifikation,
            kommentar: source.kommentar(place, report),
            wertungen: Vec::new(),
            pflichtzeiten: Vec::new(),
        });
        index.entry(key).or_insert(position);
    }
    index
}

fn read_pflichtzeit(
    row: PflichtzeitRow<'_>,
    source: SourceRow<'_>,
    wettkaempfe: &mut [Wettkampf],
    index: &BTreeMap<WettkampfKey, usize>,
    report: &mut Report,
) {
    let PflichtzeitRow {
        wettkampfnr,
        wettkampfart,
        wertungsklasse_typ,
        mindest_jg_ak,
        maximal_jg_ak,
        pflichtzeit,
        geschlecht,
    } = row;
    let position =
        wettkampf_key(wettkampfnr, wettkampfart).and_then(|key| index.get(&key).copied());
    let wettkampf = position.and_then(|p| Some((p, wettkaempfe.get_mut(p)?)));
    let (Some((position, wettkampf)), Some(zeit)) = (wettkampf, pflichtzeit.value()) else {
        skip(source, report);
        return;
    };
    let pflichtzeiten = &mut wettkampf.pflichtzeiten;
    let place = Place::ROOT.at("wettkaempfe", position).at("pflichtzeiten", pflichtzeiten.len());
    report.locate(source.line, place);
    pflichtzeiten.push(Pflichtzeit {
        klasse: Wertungsklasse::from_cells(
            wertungsklasse_typ.value(),
            mindest_jg_ak.raw(),
            maximal_jg_ak.raw(),
        ),
        zeit,
        geschlecht: geschlecht.value(),
    });
}

/// Schreibt das Modell in der Reihenfolge der Norm.
pub(crate) fn write(liste: &Wettkampfdefinitionsliste, w: &mut RowWriter<'_>) {
    write_erzeuger(&liste.erzeuger, w);
    write_veranstaltung(&liste.veranstaltung, w);
    if let Some(schwimmhalle) = &liste.schwimmhalle {
        write_schwimmhalle(schwimmhalle, w);
    }
    // Die Zeile ist auch ohne Adresse vorgeschrieben.
    let internetadresse = optional_text_cell(liste.ausschreibung_im_netz.as_ref());
    w.row(Place::ROOT, &AusschreibungimnetzRow { internetadresse });
    write_veranstalter(&liste.veranstalter, w);
    if let Some(ausrichter) = &liste.ausrichter {
        write_ausrichter(ausrichter, w);
    }
    write_termine_und_konto(liste, w);
    for (index, abschnitt) in liste.abschnitte.iter().enumerate() {
        let Abschnitt { nummer, datum, einlass, kampfrichtersitzung, anfangszeit, relativ } =
            abschnitt;
        w.row(
            Place::ROOT.at("abschnitte", index),
            &AbschnittRow {
                abschnittsnr: Cell::Value(*nummer),
                abschnittsdatum: (*datum).into(),
                einlass: (*einlass).into(),
                kampfrichtersitzung: (*kampfrichtersitzung).into(),
                anfangszeit: (*anfangszeit).into(),
                relative_angabe: Cell::Value(*relativ),
            },
        );
    }
    write_wettkaempfe(&liste.wettkaempfe, w);
    for (index, meldegeld) in liste.meldegelder.iter().enumerate() {
        let Meldegeld { art, betrag, wettkampf } = meldegeld;
        w.row(
            Place::ROOT.at("meldegelder", index),
            &MeldegeldRow {
                meldegeld_typ: Cell::Value(art.clone()),
                betrag: Cell::Value(*betrag),
                wettkampfnr: (*wettkampf).into(),
            },
        );
    }
}

fn write_schwimmhalle(schwimmhalle: &Schwimmhalle, w: &mut RowWriter<'_>) {
    let Schwimmhalle { name, ort, land, strasse, plz, telefon, fax, email } = schwimmhalle;
    w.row(
        Place::ROOT.field("schwimmhalle"),
        &VeranstaltungsortRow {
            name_schwimmhalle: text_cell(name),
            strasse: optional_text_cell(strasse.as_ref()),
            plz: optional_text_cell(plz.as_ref()),
            ort: text_cell(ort),
            land: text_cell(land),
            telefon: optional_text_cell(telefon.as_ref()),
            fax: optional_text_cell(fax.as_ref()),
            email: optional_text_cell(email.as_ref()),
        },
    );
}

/// Alles zwischen Ausrichter und Abschnitten.
fn write_termine_und_konto(liste: &Wettkampfdefinitionsliste, w: &mut RowWriter<'_>) {
    if let Some(kontakt) = &liste.meldeadresse {
        let KontaktCells { name, strasse, plz, ort, land, telefon, fax, email } =
            KontaktCells::new(kontakt);
        w.row(
            Place::ROOT.field("meldeadresse"),
            &MeldeadresseRow { name, strasse, plz, ort, land, telefon, fax, email },
        );
    }
    if let Some(Meldeschluss { datum, uhrzeit }) = liste.meldeschluss {
        w.row(
            Place::ROOT.field("meldeschluss"),
            &MeldeschlussRow { datum: datum.into(), uhrzeit: uhrzeit.into() },
        );
    }
    if let Some(Bankverbindung { iban, bank, bic, kontoinhaber }) = &liste.bankverbindung {
        w.row(
            Place::ROOT.field("bankverbindung"),
            &BankverbindungRow {
                name_der_bank: optional_text_cell(bank.as_ref()),
                iban: text_cell(iban),
                bic: optional_text_cell(bic.as_ref()),
                kontoinhaber: optional_text_cell(kontoinhaber.as_ref()),
            },
        );
    }
    if let Some(lastschrift) = liste.lastschrift {
        w.row(Place::ROOT, &LastschriftRow { hinweis: Cell::Value(lastschrift) });
    }
    if let Some(besonderes) = &liste.besonderes {
        w.row(Place::ROOT, &BesonderesRow { anmerkungen: text_cell(besonderes) });
    }
    if let Some(Nachweis { von, bis, bahnlaenge }) = &liste.nachweis {
        w.row(
            Place::ROOT.field("nachweis"),
            &NachweisRow {
                nachweis_von: (*von).into(),
                nachweis_bis: (*bis).into(),
                bahnlaenge: Cell::Value(bahnlaenge.clone()),
            },
        );
    }
}

fn write_wettkaempfe(wettkaempfe: &[Wettkampf], w: &mut RowWriter<'_>) {
    for (index, wettkampf) in wettkaempfe.iter().enumerate() {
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
    write_wertungen(wettkaempfe, w);
    for (index, wettkampf) in wettkaempfe.iter().enumerate() {
        let place = Place::ROOT.at("wettkaempfe", index);
        for (position, pflichtzeit) in wettkampf.pflichtzeiten.iter().enumerate() {
            let Pflichtzeit { klasse, zeit, geschlecht } = pflichtzeit;
            let (typ, von, bis) = klasse.to_cells();
            w.row(
                place.at("pflichtzeiten", position),
                &PflichtzeitRow {
                    wettkampfnr: Cell::Value(wettkampf.nummer),
                    wettkampfart: Cell::Value(wettkampf.art.clone()),
                    wertungsklasse_typ: Cell::Value(typ),
                    mindest_jg_ak: text_cell(&von),
                    maximal_jg_ak: text_cell(&bis),
                    pflichtzeit: Cell::Value(*zeit),
                    geschlecht: geschlecht.clone().into(),
                },
            );
        }
    }
}
