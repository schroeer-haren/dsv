use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report};
use crate::format::RowSource;
use crate::format::reader::SourceRow;
use crate::model::ergebnisliste::{
    Abloese, Abschnitt, Disqualifiziert, Ergebnisart, Kampfrichter, Person, Platzierung, Reaktion,
    Staffel, Staffelschwimmer, Staffelstart, Staffelzwischenzeit, Start, Verein, Vereinsbezug,
    Wettkampf, Zwischenzeit,
};
use crate::model::{
    Ausrichter, Ergebnisliste, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Wertung,
    WettkampfKey,
};
use crate::schema::Cell;
use crate::schema::codes::{
    Ausuebung, Bahnlaenge, Bestenliste, Enm, Geschlecht, Kampfrichterposition, Nichtwertung,
    Technik, Wettkampfart, Zeitmessung,
};
use crate::schema::ergebnisliste::{
    AbschnittRow, AusrichterRow, ErgebnisRow, ErzeugerRow, KampfgerichtRow, PersonRow,
    PersonenergebnisRow, PnergebnisRow, PnreaktionRow, PnzwischenzeitRow, StabloeseRow, StaffelRow,
    StaffelergebnisRow, StaffelpersonRow, StergebnisRow, StzwischenzeitRow, VeranstalterRow,
    VeranstaltungRow, VereinRow, WertungRow, WettkampfRow,
};
use crate::value::{Strecke, Wertungsklasse, Zeit};

type Rows<'a, T> = Vec<(SourceRow<'a>, T)>;

/// Alle Zeilen, nach Element getrennt. Zeiten und Besetzung verweisen auf ein Ergebnis,
/// Wertungen auf einen Wettkampf; die Datei darf sie davor nennen.
#[derive(Default)]
struct Sorted<'a> {
    erzeuger: Rows<'a, ErzeugerRow<'a>>,
    veranstaltung: Rows<'a, VeranstaltungRow<'a>>,
    veranstalter: Rows<'a, VeranstalterRow<'a>>,
    ausrichter: Rows<'a, AusrichterRow<'a>>,
    abschnitte: Rows<'a, AbschnittRow<'a>>,
    kampfgericht: Rows<'a, KampfgerichtRow<'a>>,
    wettkaempfe: Rows<'a, WettkampfRow<'a>>,
    wertungen: Rows<'a, WertungRow<'a>>,
    vereine: Rows<'a, VereinRow<'a>>,
    pnergebnisse: Rows<'a, PnergebnisRow<'a>>,
    personen: Rows<'a, PersonRow<'a>>,
    personenergebnisse: Rows<'a, PersonenergebnisRow<'a>>,
    pnzwischenzeiten: Rows<'a, PnzwischenzeitRow<'a>>,
    pnreaktionen: Rows<'a, PnreaktionRow<'a>>,
    stergebnisse: Rows<'a, StergebnisRow<'a>>,
    staffeln: Rows<'a, StaffelRow<'a>>,
    staffelergebnisse: Rows<'a, StaffelergebnisRow<'a>>,
    staffelpersonen: Rows<'a, StaffelpersonRow<'a>>,
    stzwischenzeiten: Rows<'a, StzwischenzeitRow<'a>>,
    stabloesen: Rows<'a, StabloeseRow<'a>>,
}

impl<'a> Sorted<'a> {
    fn push(&mut self, source: SourceRow<'a>, row: ErgebnisRow<'a>) {
        match row {
            ErgebnisRow::ErzeugerRow(row) => self.erzeuger.push((source, row)),
            ErgebnisRow::VeranstaltungRow(row) => self.veranstaltung.push((source, row)),
            ErgebnisRow::VeranstalterRow(row) => self.veranstalter.push((source, row)),
            ErgebnisRow::AusrichterRow(row) => self.ausrichter.push((source, row)),
            ErgebnisRow::AbschnittRow(row) => self.abschnitte.push((source, row)),
            ErgebnisRow::KampfgerichtRow(row) => self.kampfgericht.push((source, row)),
            ErgebnisRow::WettkampfRow(row) => self.wettkaempfe.push((source, row)),
            ErgebnisRow::WertungRow(row) => self.wertungen.push((source, row)),
            ErgebnisRow::VereinRow(row) => self.vereine.push((source, row)),
            ErgebnisRow::PnergebnisRow(row) => self.pnergebnisse.push((source, row)),
            ErgebnisRow::PersonRow(row) => self.personen.push((source, row)),
            ErgebnisRow::PersonenergebnisRow(row) => self.personenergebnisse.push((source, row)),
            ErgebnisRow::PnzwischenzeitRow(row) => self.pnzwischenzeiten.push((source, row)),
            ErgebnisRow::PnreaktionRow(row) => self.pnreaktionen.push((source, row)),
            ErgebnisRow::StergebnisRow(row) => self.stergebnisse.push((source, row)),
            ErgebnisRow::StaffelRow(row) => self.staffeln.push((source, row)),
            ErgebnisRow::StaffelergebnisRow(row) => self.staffelergebnisse.push((source, row)),
            ErgebnisRow::StaffelpersonRow(row) => self.staffelpersonen.push((source, row)),
            ErgebnisRow::StzwischenzeitRow(row) => self.stzwischenzeiten.push((source, row)),
            ErgebnisRow::StabloeseRow(row) => self.stabloesen.push((source, row)),
        }
    }
}

/// Baut das Modell aus den Zeilen einer der beiden Ergebnislisten.
pub(crate) fn read(source: &RowSource<'_>, art: Ergebnisart, report: &mut Report) -> Ergebnisliste {
    let mut rows = Sorted::default();
    source.for_each(report, |source, report| {
        let row = source.read(report, |name, cells| ErgebnisRow::read(name, cells));
        if let Some(row) = row {
            rows.push(source, row);
        }
    });

    let mut builder = Builder::new(art);
    builder.head(rows.erzeuger, rows.veranstaltung, rows.veranstalter, rows.ausrichter, report);
    builder.abschnitte(rows.abschnitte, rows.kampfgericht, report);
    builder.wettkaempfe(rows.wettkaempfe, rows.wertungen, report);
    builder.vereine(rows.vereine, report);

    builder.pnergebnisse(rows.pnergebnisse, report);
    builder.personen(rows.personen, report);
    builder.personenergebnisse(rows.personenergebnisse, report);
    builder.pnzwischenzeiten(rows.pnzwischenzeiten, report);
    builder.pnreaktionen(rows.pnreaktionen, report);

    builder.stergebnisse(rows.stergebnisse, report);
    builder.staffeln(rows.staffeln, report);
    builder.staffelergebnisse(rows.staffelergebnisse, report);
    builder.staffelpersonen(rows.staffelpersonen, report);
    builder.stzwischenzeiten(rows.stzwischenzeiten, report);
    builder.stabloesen(rows.stabloesen, report);
    builder.liste
}

/// Verwirft eine Zeile, die sich nicht zuordnen lässt.
fn skip(row: SourceRow<'_>, report: &mut Report) {
    report.skip(row.line, row.def.name, row.text, DiagnosticCode::RowSkipped);
}

/// Verwirft eine Zeile, die einer früheren widerspricht.
fn conflict(row: SourceRow<'_>, report: &mut Report) {
    report.skip(row.line, row.def.name, row.text, DiagnosticCode::ConflictingRows);
}

fn text(cell: Cell<'_, &str>) -> String {
    cell.value().unwrap_or_default().to_owned()
}

fn optional_text(cell: Cell<'_, &str>) -> Option<String> {
    cell.value().map(ToOwned::to_owned)
}

/// Eine Pflichtzahl, deren Ersatzwert `0` eine gültige Aussage wäre: Fehlt sie, ist das ein
/// Verlust. Einen unlesbaren Wert hat der Leser schon verzeichnet.
fn number<T: Default>(
    cell: Cell<'_, T>,
    row: SourceRow<'_>,
    field: &'static str,
    report: &mut Report,
) -> T {
    if matches!(cell, Cell::Empty) {
        report.lose(row.line, row.def.name, Some(field), "");
    }
    cell.value().unwrap_or_default()
}

fn wettkampf_key(nummer: Cell<'_, u16>, art: Cell<'_, Wettkampfart>) -> Option<WettkampfKey> {
    Some(WettkampfKey::new(nummer.value()?, art.value()?))
}

/// Angaben zur Person, wie sie in drei verschiedenen Zeilen stehen.
struct PersonData<'a> {
    name: &'a str,
    dsv_id: Option<u32>,
    geschlecht: Geschlecht,
    jahrgang: Option<u16>,
    altersklasse: Option<u16>,
    nationen: [Cell<'a, &'a str>; 3],
}

impl PersonData<'_> {
    fn nationen(&self) -> impl Iterator<Item = &str> {
        self.nationen.iter().filter_map(|cell| match cell {
            Cell::Value(nation) => Some(*nation),
            Cell::Empty | Cell::Invalid(_) => None,
        })
    }

    fn describes(&self, person: &Person, verein: &str, kennzahl: Option<u16>) -> bool {
        person.name == self.name
            && person.dsv_id == self.dsv_id
            && person.geschlecht == self.geschlecht
            && person.jahrgang == self.jahrgang
            && person.altersklasse == self.altersklasse
            && person.verein.name == verein
            && person.verein.kennzahl == kennzahl
            && self.nationen().eq(person.nationen.iter().map(String::as_str))
    }

    fn into_person(self, id: u32, verein: Vereinsbezug) -> Person {
        Person {
            id,
            name: self.name.to_owned(),
            dsv_id: self.dsv_id,
            nationen: self.nationen().map(ToOwned::to_owned).collect(),
            geschlecht: self.geschlecht,
            jahrgang: self.jahrgang,
            altersklasse: self.altersklasse,
            verein,
            starts: Vec::new(),
        }
    }
}

/// Das Ergebnis einer Zeile, unabhängig davon, in welchem Element es steht.
struct Ergebnis {
    wettkampf: WettkampfKey,
    platzierung: Platzierung,
    endzeit: Option<Zeit>,
    nichtwertung: Option<Nichtwertung>,
    bemerkung: Option<String>,
    enm: Option<Enm>,
    /// Nur bei Staffeln.
    disqualifiziert: Option<Disqualifiziert>,
}

/// Was Einzel- und Staffelstart gemeinsam haben.
trait Gewertet {
    fn new(ergebnis: &Ergebnis) -> Self;
    fn wettkampf(&self) -> &WettkampfKey;
    /// Ob die Zeile dasselbe Ergebnis nennt, abgesehen von der Platzierung.
    fn matches(&self, ergebnis: &Ergebnis) -> bool;
    fn platzierungen(&mut self) -> &mut Vec<Platzierung>;
}

impl Gewertet for Start {
    fn new(ergebnis: &Ergebnis) -> Self {
        Self {
            wettkampf: ergebnis.wettkampf.clone(),
            endzeit: ergebnis.endzeit,
            nichtwertung: ergebnis.nichtwertung.clone(),
            bemerkung: ergebnis.bemerkung.clone(),
            platzierungen: Vec::new(),
            enm: ergebnis.enm.clone(),
            zwischenzeiten: Vec::new(),
            reaktion: None,
        }
    }

    fn wettkampf(&self) -> &WettkampfKey {
        &self.wettkampf
    }

    fn matches(&self, ergebnis: &Ergebnis) -> bool {
        self.endzeit == ergebnis.endzeit
            && self.nichtwertung == ergebnis.nichtwertung
            && self.bemerkung == ergebnis.bemerkung
            && self.enm == ergebnis.enm
    }

    fn platzierungen(&mut self) -> &mut Vec<Platzierung> {
        &mut self.platzierungen
    }
}

impl Gewertet for Staffelstart {
    fn new(ergebnis: &Ergebnis) -> Self {
        Self {
            wettkampf: ergebnis.wettkampf.clone(),
            endzeit: ergebnis.endzeit,
            nichtwertung: ergebnis.nichtwertung.clone(),
            bemerkung: ergebnis.bemerkung.clone(),
            platzierungen: Vec::new(),
            enm: ergebnis.enm.clone(),
            disqualifiziert: ergebnis.disqualifiziert,
            besetzung: Vec::new(),
            zwischenzeiten: Vec::new(),
            abloesen: Vec::new(),
        }
    }

    fn wettkampf(&self) -> &WettkampfKey {
        &self.wettkampf
    }

    fn matches(&self, ergebnis: &Ergebnis) -> bool {
        self.endzeit == ergebnis.endzeit
            && self.nichtwertung == ergebnis.nichtwertung
            && self.bemerkung == ergebnis.bemerkung
            && self.enm == ergebnis.enm
            && self.disqualifiziert == ergebnis.disqualifiziert
    }

    fn platzierungen(&mut self) -> &mut Vec<Platzierung> {
        &mut self.platzierungen
    }
}

/// Trägt ein Ergebnis bei Person oder Staffel ein. Die Datei wiederholt es je Wertung; im
/// Modell ist es ein Start mit mehreren Platzierungen.
fn add_result<S: Gewertet>(
    starts: &mut Vec<S>,
    owner: Place,
    ergebnis: Ergebnis,
    row: SourceRow<'_>,
    report: &mut Report,
) {
    let found = starts.iter().position(|start| *start.wettkampf() == ergebnis.wettkampf);
    let index = found.unwrap_or_else(|| {
        starts.push(S::new(&ergebnis));
        starts.len() - 1
    });
    let Some(start) = starts.get_mut(index) else {
        return;
    };
    if !start.matches(&ergebnis) {
        conflict(row, report);
        return;
    }
    let place = owner.at("starts", index);
    let platzierungen = start.platzierungen();
    let known = platzierungen.iter().position(|p| p.wertung == ergebnis.platzierung.wertung);
    if let Some(position) = known {
        if platzierungen.get(position) == Some(&ergebnis.platzierung) {
            report.push(
                Finding::new(DiagnosticCode::DuplicateEntry)
                    .line(row.line)
                    .place(place.at("platzierungen", position))
                    .element(row.def.name)
                    .value(row.text),
            );
        } else {
            conflict(row, report);
        }
        return;
    }
    report.locate(row.line, place.at("platzierungen", platzierungen.len()));
    platzierungen.push(ergebnis.platzierung);
}

/// Hängt einen Eintrag an, den die Datei je Wertung wiederholen darf.
///
/// `same_key` erkennt Einträge zur selben Sache. Steht dort dasselbe, ist die Zeile eine
/// bloße Wiederholung; steht dort etwas anderes, widerspricht sie.
fn add_repeated<T: PartialEq>(
    list: &mut Vec<T>,
    entry: T,
    same_key: impl Fn(&T, &T) -> bool,
    place: impl FnOnce(usize) -> Place,
    row: SourceRow<'_>,
    report: &mut Report,
) {
    match list.iter().find(|known| same_key(known, &entry)) {
        Some(known) if *known == entry => {}
        Some(_) => conflict(row, report),
        None => {
            report.locate(row.line, place(list.len()));
            list.push(entry);
        }
    }
}

struct Builder {
    liste: Ergebnisliste,
    /// Erster Wettkampf zu Nummer und Art.
    wettkaempfe: BTreeMap<WettkampfKey, usize>,
    /// Alle Personen zu einer Kennung; mehr als eine nur, wenn sich Zeilen widersprechen.
    personen: BTreeMap<u32, Vec<usize>>,
    /// Alle Staffeln zu einer Kennung. Sie ist im Protokoll nur je Wettkampf eindeutig.
    staffeln: BTreeMap<u32, Vec<usize>>,
}

impl Builder {
    fn new(art: Ergebnisart) -> Self {
        let erzeuger = Erzeuger::new("", "", "");
        let veranstaltung =
            Veranstaltung::new("", "", Bahnlaenge::missing(), Zeitmessung::missing());
        Self {
            liste: Ergebnisliste::new(art, erzeuger, veranstaltung, ""),
            wettkaempfe: BTreeMap::new(),
            personen: BTreeMap::new(),
            staffeln: BTreeMap::new(),
        }
    }

    fn head(
        &mut self,
        erzeuger: Rows<'_, ErzeugerRow<'_>>,
        veranstaltung: Rows<'_, VeranstaltungRow<'_>>,
        veranstalter: Rows<'_, VeranstalterRow<'_>>,
        ausrichter: Rows<'_, AusrichterRow<'_>>,
        report: &mut Report,
    ) {
        if let Some((source, row)) = only(erzeuger, report) {
            let ErzeugerRow { software, version, kontakt } = row;
            report.locate(source.line, Place::ROOT.field("erzeuger"));
            self.liste.erzeuger = Erzeuger::new(text(software), text(version), text(kontakt));
        }
        if let Some((source, row)) = only(veranstaltung, report) {
            let VeranstaltungRow {
                veranstaltungsbezeichnung,
                veranstaltungsort,
                bahnlaenge,
                zeitmessung,
            } = row;
            report.locate(source.line, Place::ROOT.field("veranstaltung"));
            self.liste.veranstaltung = Veranstaltung::new(
                text(veranstaltungsbezeichnung),
                text(veranstaltungsort),
                bahnlaenge.value().unwrap_or_else(Bahnlaenge::missing),
                zeitmessung.value().unwrap_or_else(Zeitmessung::missing),
            );
        }
        if let Some((source, row)) = only(veranstalter, report) {
            let VeranstalterRow { name_des_veranstalters } = row;
            report.locate(source.line, Place::ROOT);
            self.liste.veranstalter = text(name_des_veranstalters);
        }
        if let Some((source, row)) = only(ausrichter, report) {
            let AusrichterRow {
                name_des_ausrichters,
                name,
                strasse,
                plz,
                ort,
                land,
                telefon,
                fax,
                email,
            } = row;
            report.locate(source.line, Place::ROOT.field("ausrichter"));
            let kontakt = Kontakt {
                name: text(name),
                email: text(email),
                strasse: optional_text(strasse),
                plz: optional_text(plz),
                ort: optional_text(ort),
                land: optional_text(land),
                telefon: optional_text(telefon),
                fax: optional_text(fax),
            };
            self.liste.ausrichter = Some(Ausrichter::new(text(name_des_ausrichters), kontakt));
        }
    }

    fn abschnitte(
        &mut self,
        abschnitte: Rows<'_, AbschnittRow<'_>>,
        kampfgericht: Rows<'_, KampfgerichtRow<'_>>,
        report: &mut Report,
    ) {
        for (source, row) in abschnitte {
            let AbschnittRow { abschnittsnr, abschnittsdatum, anfangszeit, relative_angabe } = row;
            let Some(nummer) = abschnittsnr.value() else {
                skip(source, report);
                continue;
            };
            report.locate(source.line, Place::ROOT.at("abschnitte", self.liste.abschnitte.len()));
            self.liste.abschnitte.push(Abschnitt::new(
                nummer,
                abschnittsdatum.value(),
                anfangszeit.value(),
                relative_angabe.value().unwrap_or_default(),
            ));
        }
        for (source, row) in kampfgericht {
            let KampfgerichtRow {
                abschnittsnr,
                position,
                name_kampfrichter,
                verein_des_kampfrichters,
            } = row;
            let Some(abschnitt) = abschnittsnr.value() else {
                skip(source, report);
                continue;
            };
            report
                .locate(source.line, Place::ROOT.at("kampfgericht", self.liste.kampfgericht.len()));
            self.liste.kampfgericht.push(Kampfrichter::new(
                abschnitt,
                position.value().unwrap_or_else(Kampfrichterposition::missing),
                text(name_kampfrichter),
                text(verein_des_kampfrichters),
            ));
        }
    }

    fn wettkaempfe(
        &mut self,
        wettkaempfe: Rows<'_, WettkampfRow<'_>>,
        wertungen: Rows<'_, WertungRow<'_>>,
        report: &mut Report,
    ) {
        for (source, row) in wettkaempfe {
            let WettkampfRow {
                wettkampfnr,
                wettkampfart,
                abschnittsnr,
                anzahl_starter,
                einzelstrecke,
                technik,
                ausuebung,
                geschlecht,
                zuordnung_bestenliste,
                qualifikationswettkampfnr,
                qualifikationswettkampfart,
            } = row;
            let Some(key) = wettkampf_key(wettkampfnr, wettkampfart) else {
                skip(source, report);
                continue;
            };
            let qualifikation = match qualifikationswettkampfnr.value() {
                Some(nummer) => {
                    Some(Qualifikation { nummer, art: qualifikationswettkampfart.value() })
                }
                None => {
                    // Eine Art ohne Nummer verweist auf nichts.
                    if let Some(art) = qualifikationswettkampfart.value() {
                        let field = "qualifikationswettkampfart";
                        report.lose(source.line, source.def.name, Some(field), art.code());
                    }
                    None
                }
            };
            let index = self.liste.wettkaempfe.len();
            self.liste.wettkaempfe.push(Wettkampf {
                nummer: key.nummer,
                art: key.art.clone(),
                abschnitt: number(abschnittsnr, source, "abschnittsnr", report),
                strecke: Strecke {
                    starter: anzahl_starter.value(),
                    meter: number(einzelstrecke, source, "einzelstrecke", report),
                },
                technik: technik.value().unwrap_or_else(Technik::missing),
                ausuebung: ausuebung.value().unwrap_or_else(Ausuebung::missing),
                geschlecht: geschlecht.value().unwrap_or_else(Geschlecht::missing),
                bestenliste: zuordnung_bestenliste.value().unwrap_or_else(Bestenliste::missing),
                qualifikation,
                wertungen: Vec::new(),
            });
            report.locate(source.line, Place::ROOT.at("wettkaempfe", index));
            self.wettkaempfe.entry(key).or_insert(index);
        }

        for (source, row) in wertungen {
            let WertungRow {
                wettkampfnr,
                wettkampfart,
                wertungs_id,
                wertungsklasse_typ,
                mindest_jg_ak,
                maximal_jg_ak,
                geschlecht,
                wertungsname,
            } = row;
            let index = wettkampf_key(wettkampfnr, wettkampfart)
                .and_then(|key| self.wettkaempfe.get(&key).copied());
            let wettkampf = index.and_then(|i| Some((i, self.liste.wettkaempfe.get_mut(i)?)));
            let (Some(id), Some((index, wettkampf))) = (wertungs_id.value(), wettkampf) else {
                skip(source, report);
                continue;
            };
            report.locate(
                source.line,
                Place::ROOT.at("wettkaempfe", index).at("wertungen", wettkampf.wertungen.len()),
            );
            wettkampf.wertungen.push(Wertung {
                id,
                klasse: Wertungsklasse::from_fields(
                    wertungsklasse_typ.value(),
                    mindest_jg_ak.raw(),
                    maximal_jg_ak.raw(),
                ),
                // Ohne Angabe gilt das Geschlecht des Wettkampfs.
                geschlecht: geschlecht.value().unwrap_or_else(|| wettkampf.geschlecht.clone()),
                name: text(wertungsname),
            });
        }
    }

    fn vereine(&mut self, rows: Rows<'_, VereinRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let VereinRow {
                vereinsbezeichnung,
                vereinskennzahl,
                landesschwimmverband,
                nationenkuerzel,
            } = row;
            report.locate(source.line, Place::ROOT.at("vereine", self.liste.vereine.len()));
            self.liste.vereine.push(Verein::new(
                text(vereinsbezeichnung),
                vereinskennzahl.value(),
                landesschwimmverband.value(),
                text(nationenkuerzel),
            ));
        }
    }

    /// Der eine Verein einer Vereinsergebnisliste.
    fn eigener_verein(&self) -> Vereinsbezug {
        self.liste.vereine.first().map_or_else(
            || Vereinsbezug::new("", None),
            |verein| Vereinsbezug::new(verein.name.as_str(), verein.kennzahl),
        )
    }

    fn pnergebnisse(&mut self, rows: Rows<'_, PnergebnisRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let PnergebnisRow {
                wettkampfnr,
                wettkampfart,
                wertungs_id,
                platz,
                grund_der_nichtwertung,
                name,
                dsv_id,
                veranstaltungs_id,
                geschlecht,
                jahrgang,
                altersklasse,
                verein,
                vereinskennzahl,
                endzeit,
                disqualifikationsbemerkung,
                erhoehtes_nachtraegliches_meldegeld,
                nationalitaet_1,
                nationalitaet_2,
                nationalitaet_3,
            } = row;
            let (Some(wettkampf), Some(wertung), Some(id)) = (
                wettkampf_key(wettkampfnr, wettkampfart),
                wertungs_id.value(),
                veranstaltungs_id.value(),
            ) else {
                skip(source, report);
                continue;
            };
            let data = PersonData {
                name: name.value().unwrap_or_default(),
                dsv_id: dsv_id.value(),
                geschlecht: geschlecht.value().unwrap_or_else(Geschlecht::missing),
                jahrgang: jahrgang.value(),
                altersklasse: altersklasse.value(),
                nationen: [nationalitaet_1, nationalitaet_2, nationalitaet_3],
            };
            let verein = verein.value().unwrap_or_default();
            let kennzahl = vereinskennzahl.value();

            let candidates = self.personen.entry(id).or_default();
            let known = candidates.iter().copied().find(|&index| {
                let person = self.liste.personen.get(index);
                person.is_some_and(|person| data.describes(person, verein, kennzahl))
            });
            let index = known.unwrap_or_else(|| {
                let index = self.liste.personen.len();
                candidates.push(index);
                let bezug = Vereinsbezug::new(verein, kennzahl);
                self.liste.personen.push(data.into_person(id, bezug));
                index
            });
            let Some(person) = self.liste.personen.get_mut(index) else {
                continue;
            };
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: None,
            };
            let owner = Place::ROOT.at("personen", index);
            add_result(&mut person.starts, owner, ergebnis, source, report);
        }
    }

    fn personen(&mut self, rows: Rows<'_, PersonRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let PersonRow {
                name,
                dsv_id,
                veranstaltungs_id,
                geschlecht,
                jahrgang,
                altersklasse,
                nationalitaet_1,
                nationalitaet_2,
                nationalitaet_3,
            } = row;
            let Some(id) = veranstaltungs_id.value() else {
                skip(source, report);
                continue;
            };
            let data = PersonData {
                name: name.value().unwrap_or_default(),
                dsv_id: dsv_id.value(),
                geschlecht: geschlecht.value().unwrap_or_else(Geschlecht::missing),
                jahrgang: jahrgang.value(),
                altersklasse: altersklasse.value(),
                nationen: [nationalitaet_1, nationalitaet_2, nationalitaet_3],
            };
            let index = self.liste.personen.len();
            report.locate(source.line, Place::ROOT.at("personen", index));
            self.personen.entry(id).or_default().push(index);
            let person = data.into_person(id, self.eigener_verein());
            self.liste.personen.push(person);
        }
    }

    fn personenergebnisse(&mut self, rows: Rows<'_, PersonenergebnisRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let PersonenergebnisRow {
                veranstaltungs_id,
                wettkampfnr,
                wettkampfart,
                wertungs_id,
                platz,
                endzeit,
                grund_der_nichtwertung,
                disqualifikationsbemerkung,
                erhoehtes_nachtraegliches_meldegeld,
            } = row;
            let index =
                veranstaltungs_id.value().and_then(|id| self.personen.get(&id)?.first().copied());
            let person = index.and_then(|i| Some((i, self.liste.personen.get_mut(i)?)));
            let (Some(wettkampf), Some(wertung), Some((index, person))) =
                (wettkampf_key(wettkampfnr, wettkampfart), wertungs_id.value(), person)
            else {
                skip(source, report);
                continue;
            };
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: None,
            };
            let owner = Place::ROOT.at("personen", index);
            add_result(&mut person.starts, owner, ergebnis, source, report);
        }
    }

    /// Der Start einer Person in einem Wettkampf und seine Stelle.
    fn start(&mut self, id: Option<u32>, key: Option<WettkampfKey>) -> Option<(Place, &mut Start)> {
        let key = key?;
        let position = |starts: &[Start]| starts.iter().position(|s| s.wettkampf == key);
        let (person, start) =
            self.personen.get(&id?)?.iter().find_map(|&index| {
                Some((index, position(&self.liste.personen.get(index)?.starts)?))
            })?;
        let place = Place::ROOT.at("personen", person).at("starts", start);
        Some((place, self.liste.personen.get_mut(person)?.starts.get_mut(start)?))
    }

    fn pnzwischenzeiten(&mut self, rows: Rows<'_, PnzwischenzeitRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let PnzwischenzeitRow {
                veranstaltungs_id,
                wettkampfnr,
                wettkampfart,
                distanz,
                zwischenzeit,
            } = row;
            let start =
                self.start(veranstaltungs_id.value(), wettkampf_key(wettkampfnr, wettkampfart));
            let (Some((place, start)), Some(meter), Some(zeit)) =
                (start, distanz.value(), zwischenzeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.zwischenzeiten,
                Zwischenzeit::new(meter, zeit),
                |a, b| a.meter == b.meter,
                |index| place.at("zwischenzeiten", index),
                source,
                report,
            );
        }
    }

    fn pnreaktionen(&mut self, rows: Rows<'_, PnreaktionRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let PnreaktionRow { veranstaltungs_id, wettkampfnr, wettkampfart, art, reaktionszeit } =
                row;
            let start =
                self.start(veranstaltungs_id.value(), wettkampf_key(wettkampfnr, wettkampfart));
            let (Some((place, start)), Some(vor_signal), Some(zeit)) =
                (start, art.value(), reaktionszeit.value())
            else {
                skip(source, report);
                continue;
            };
            let reaktion = Reaktion::new(zeit, vor_signal);
            match &start.reaktion {
                Some(known) if *known == reaktion => {}
                Some(_) => conflict(source, report),
                None => {
                    report.locate(source.line, place.field("reaktion"));
                    start.reaktion = Some(reaktion);
                }
            }
        }
    }

    fn stergebnisse(&mut self, rows: Rows<'_, StergebnisRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StergebnisRow {
                wettkampfnr,
                wettkampfart,
                wertungs_id,
                platz,
                grund_der_nichtwertung,
                nummer_der_mannschaft,
                veranstaltungs_id,
                verein,
                vereinskennzahl,
                endzeit,
                startnummer_disqualifiziert,
                disqualifikationsbemerkung,
                erhoehtes_nachtraegliches_meldegeld,
            } = row;
            let (Some(wettkampf), Some(wertung), Some(id), Some(mannschaft)) = (
                wettkampf_key(wettkampfnr, wettkampfart),
                wertungs_id.value(),
                veranstaltungs_id.value(),
                nummer_der_mannschaft.value(),
            ) else {
                skip(source, report);
                continue;
            };
            let verein = verein.value().unwrap_or_default();
            let kennzahl = vereinskennzahl.value();

            let candidates = self.staffeln.entry(id).or_default();
            let known = candidates.iter().copied().find(|&index| {
                self.liste.staffeln.get(index).is_some_and(|staffel| {
                    staffel.mannschaft == mannschaft
                        && staffel.verein.name == verein
                        && staffel.verein.kennzahl == kennzahl
                })
            });
            let index = known.unwrap_or_else(|| {
                let index = self.liste.staffeln.len();
                candidates.push(index);
                let bezug = Vereinsbezug::new(verein, kennzahl);
                self.liste.staffeln.push(Staffel::new(id, mannschaft, bezug));
                index
            });
            let Some(staffel) = self.liste.staffeln.get_mut(index) else {
                continue;
            };
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: disqualifiziert(startnummer_disqualifiziert),
            };
            let owner = Place::ROOT.at("staffeln", index);
            add_result(&mut staffel.starts, owner, ergebnis, source, report);
        }
    }

    fn staffeln(&mut self, rows: Rows<'_, StaffelRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StaffelRow {
                nummer_der_mannschaft,
                veranstaltungs_id_staffel,
                wertungsklasse_typ,
                mindest_jg_ak,
                maximal_jg_ak,
            } = row;
            let (Some(id), Some(mannschaft)) =
                (veranstaltungs_id_staffel.value(), nummer_der_mannschaft.value())
            else {
                skip(source, report);
                continue;
            };
            let klasse = Wertungsklasse::from_fields(
                wertungsklasse_typ.value(),
                mindest_jg_ak.raw(),
                maximal_jg_ak.raw(),
            );
            let index = self.liste.staffeln.len();
            report.locate(source.line, Place::ROOT.at("staffeln", index));
            self.staffeln.entry(id).or_default().push(index);
            let verein = self.eigener_verein();
            let staffel = Staffel { klasse: Some(klasse), ..Staffel::new(id, mannschaft, verein) };
            self.liste.staffeln.push(staffel);
        }
    }

    fn staffelergebnisse(&mut self, rows: Rows<'_, StaffelergebnisRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StaffelergebnisRow {
                veranstaltungs_id_staffel,
                wettkampfnr,
                wettkampfart,
                wertungs_id,
                platz,
                endzeit,
                grund_der_nichtwertung,
                startnummer_disqualifiziert,
                disqualifikationsbemerkung,
                erhoehtes_nachtraegliches_meldegeld,
            } = row;
            let index = veranstaltungs_id_staffel
                .value()
                .and_then(|id| self.staffeln.get(&id)?.first().copied());
            let staffel = index.and_then(|i| Some((i, self.liste.staffeln.get_mut(i)?)));
            let (Some(wettkampf), Some(wertung), Some((index, staffel))) =
                (wettkampf_key(wettkampfnr, wettkampfart), wertungs_id.value(), staffel)
            else {
                skip(source, report);
                continue;
            };
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: disqualifiziert(startnummer_disqualifiziert),
            };
            let owner = Place::ROOT.at("staffeln", index);
            add_result(&mut staffel.starts, owner, ergebnis, source, report);
        }
    }

    /// Der Start einer Staffel in einem Wettkampf und seine Stelle.
    fn staffelstart(
        &mut self,
        id: Option<u32>,
        key: Option<WettkampfKey>,
    ) -> Option<(Place, &mut Staffelstart)> {
        let key = key?;
        let position = |starts: &[Staffelstart]| starts.iter().position(|s| s.wettkampf == key);
        let (staffel, start) =
            self.staffeln.get(&id?)?.iter().find_map(|&index| {
                Some((index, position(&self.liste.staffeln.get(index)?.starts)?))
            })?;
        let place = Place::ROOT.at("staffeln", staffel).at("starts", start);
        Some((place, self.liste.staffeln.get_mut(staffel)?.starts.get_mut(start)?))
    }

    fn staffelpersonen(&mut self, rows: Rows<'_, StaffelpersonRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StaffelpersonRow {
                veranstaltungs_id_staffel,
                wettkampfnr,
                wettkampfart,
                name,
                dsv_id,
                startnummer,
                geschlecht,
                jahrgang,
                altersklasse,
                nationalitaet_1,
                nationalitaet_2,
                nationalitaet_3,
            } = row;
            let key = wettkampf_key(wettkampfnr, wettkampfart);
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key);
            let (Some((place, start)), Some(position)) = (start, startnummer.value()) else {
                skip(source, report);
                continue;
            };
            let data = PersonData {
                name: name.value().unwrap_or_default(),
                dsv_id: dsv_id.value(),
                geschlecht: geschlecht.value().unwrap_or_else(Geschlecht::missing),
                jahrgang: jahrgang.value(),
                altersklasse: altersklasse.value(),
                nationen: [nationalitaet_1, nationalitaet_2, nationalitaet_3],
            };
            let schwimmer = Staffelschwimmer {
                position,
                name: data.name.to_owned(),
                dsv_id: data.dsv_id,
                nationen: data.nationen().map(ToOwned::to_owned).collect(),
                geschlecht: data.geschlecht,
                jahrgang: data.jahrgang,
                altersklasse: data.altersklasse,
            };
            add_repeated(
                &mut start.besetzung,
                schwimmer,
                |a, b| a.position == b.position,
                |index| place.at("besetzung", index),
                source,
                report,
            );
        }
    }

    fn stzwischenzeiten(&mut self, rows: Rows<'_, StzwischenzeitRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StzwischenzeitRow {
                veranstaltungs_id_staffel,
                wettkampfnr,
                wettkampfart,
                startnummer,
                distanz,
                zwischenzeit,
            } = row;
            let key = wettkampf_key(wettkampfnr, wettkampfart);
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key);
            let (Some((place, start)), Some(position), Some(meter), Some(zeit)) =
                (start, startnummer.value(), distanz.value(), zwischenzeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.zwischenzeiten,
                Staffelzwischenzeit::new(position, meter, zeit),
                |a, b| (a.position, a.meter) == (b.position, b.meter),
                |index| place.at("zwischenzeiten", index),
                source,
                report,
            );
        }
    }

    fn stabloesen(&mut self, rows: Rows<'_, StabloeseRow<'_>>, report: &mut Report) {
        for (source, row) in rows {
            let StabloeseRow {
                veranstaltungs_id_staffel,
                wettkampfnr,
                wettkampfart,
                startnummer,
                art,
                reaktionszeit,
            } = row;
            let key = wettkampf_key(wettkampfnr, wettkampfart);
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key);
            let (Some((place, start)), Some(position), Some(vor_signal), Some(zeit)) =
                (start, startnummer.value(), art.value(), reaktionszeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.abloesen,
                Abloese::new(position, zeit, vor_signal),
                |a, b| a.position == b.position,
                |index| place.at("abloesen", index),
                source,
                report,
            );
        }
    }
}

/// Die eine Zeile eines Elements, das nur einmal vorkommen darf. Weitere entfallen; dass es
/// zu viele sind, meldet die Prüfung der Häufigkeiten.
fn only<'a, T>(rows: Rows<'a, T>, report: &mut Report) -> Option<(SourceRow<'a>, T)> {
    let mut rows = rows.into_iter();
    let first = rows.next();
    for (source, _) in rows {
        skip(source, report);
    }
    first
}

/// Die `0` steht für einen Fehler der ganzen Staffel, ein leeres Feld sagt nichts.
fn disqualifiziert(startnummer: Cell<'_, u8>) -> Option<Disqualifiziert> {
    startnummer.value().map(|position| match position {
        0 => Disqualifiziert::Staffel,
        _ => Disqualifiziert::Position(position),
    })
}
