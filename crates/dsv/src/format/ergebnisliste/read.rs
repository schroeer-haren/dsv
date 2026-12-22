use alloc::{
    borrow::ToOwned,
    collections::{BTreeMap, btree_map::Entry},
    string::String,
    vec::Vec,
};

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

/// Was eine Person ausmacht. Stimmen zwei Zeilen darin überein, meinen sie dieselbe.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct PersonKey<'a> {
    id: u32,
    name: &'a str,
    dsv_id: Option<u32>,
    geschlecht: Geschlecht,
    jahrgang: Option<u16>,
    altersklasse: Option<u16>,
    verein: &'a str,
    kennzahl: Option<u16>,
    nationen: [Option<&'a str>; 3],
}

impl<'a> PersonData<'a> {
    fn nationen(&self) -> impl Iterator<Item = &'a str> {
        self.nationen.iter().filter_map(|cell| match cell {
            Cell::Value(nation) => Some(*nation),
            Cell::Empty | Cell::Invalid(_) => None,
        })
    }

    fn key(&self, id: u32, verein: &'a str, kennzahl: Option<u16>) -> PersonKey<'a> {
        let mut nationen = self.nationen();
        PersonKey {
            id,
            name: self.name,
            dsv_id: self.dsv_id,
            geschlecht: self.geschlecht.clone(),
            jahrgang: self.jahrgang,
            altersklasse: self.altersklasse,
            verein,
            kennzahl,
            nationen: [nationen.next(), nationen.next(), nationen.next()],
        }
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

/// Bis zu dieser Länge ist Durchsuchen schneller als ein Verzeichnis. Echte Listen sind fast
/// immer kürzer.
const SHORT_LIST: usize = 32;

/// Sucht den Eintrag zu `key` und hängt ihn an, wenn es ihn noch nicht gibt. Liefert seine
/// Stelle und ob er neu ist.
///
/// Lange Listen bekommen ein Verzeichnis. Ohne es wüchse die Laufzeit mit dem Quadrat der
/// Zeilen, und eine kleine Datei könnte einen Server lange aufhalten. `index` darf für viele
/// Listen gelten; der Schlüssel muss dann die Liste mit nennen.
fn find_or_push<T, K: Ord>(
    list: &mut Vec<T>,
    index: &mut BTreeMap<K, usize>,
    key: K,
    key_of: impl Fn(&T) -> K,
    entry: impl FnOnce() -> T,
) -> (usize, bool) {
    let new = list.len();
    if new < SHORT_LIST {
        if let Some(known) = list.iter().position(|item| key_of(item) == key) {
            return (known, false);
        }
    } else {
        if new == SHORT_LIST {
            index.extend(list.iter().enumerate().map(|(at, item)| (key_of(item), at)));
        }
        match index.entry(key) {
            Entry::Occupied(known) => return (*known.get(), false),
            Entry::Vacant(vacant) => vacant.insert(new),
        };
    }
    list.push(entry());
    (new, true)
}

/// Index der Person oder Staffel und ihres Starts.
type StartPosition = (usize, usize);

/// Die ersten Zeilen der Ziele eines Verweises. Die Norm empfiehlt, ein Ziel vor dem Verweis zu
/// nennen; wer das umkehrt, bekommt einen Hinweis.
struct Targets<K> {
    element: &'static str,
    lines: BTreeMap<K, u32>,
    /// Zeile des letzten Ziels. Dahinter kann kein Verweis mehr zu früh kommen, und so ist es
    /// in fast jeder Datei.
    last: u32,
}

impl<K: Ord> Targets<K> {
    const fn new(element: &'static str) -> Self {
        Self { element, lines: BTreeMap::new(), last: 0 }
    }

    fn insert(&mut self, key: K, line: u32) {
        self.last = self.last.max(line);
        self.lines.entry(key).or_insert(line);
    }

    /// Zeile und Element eines Ziels.
    fn row(&self, key: &K) -> Option<(u32, &'static str)> {
        self.lines.get(key).map(|&line| (line, self.element))
    }

    fn check(&self, key: &K, row: SourceRow<'_>, report: &mut Report) {
        if row.line < self.last && self.lines.get(key).is_some_and(|&line| line > row.line) {
            report.note_early(row.line, row.def.name, self.element);
        }
    }
}

/// Worauf ein Ergebnis verweist, mit den Zeilen dazu.
struct Lines {
    wettkaempfe: Targets<WettkampfKey>,
    wertungen: Targets<u32>,
    vereine: Targets<u16>,
    personen: Targets<u32>,
    staffeln: Targets<u32>,
}

impl Lines {
    const fn new() -> Self {
        Self {
            wettkaempfe: Targets::new("WETTKAMPF"),
            wertungen: Targets::new("WERTUNG"),
            vereine: Targets::new("VEREIN"),
            personen: Targets::new("PERSON"),
            staffeln: Targets::new("STAFFEL"),
        }
    }

    fn check(
        &self,
        wettkampf: &WettkampfKey,
        wertung: u32,
        row: SourceRow<'_>,
        report: &mut Report,
    ) {
        self.wettkaempfe.check(wettkampf, row, report);
        self.wertungen.check(&wertung, row, report);
    }
}

/// Findet Starts und Platzierungen wieder.
#[derive(Default)]
struct StartIndex {
    /// Erster Start zu Kennung und Wettkampf. So verweisen Zeiten und Besetzung.
    by_id: BTreeMap<(u32, WettkampfKey), StartRow>,
    /// Der zuletzt gesuchte Start: Zeiten eines Starts stehen fast immer beieinander.
    last: Option<(u32, WettkampfKey, StartRow)>,
    /// Verzeichnisse für lange Listen, siehe [`find_or_push`].
    starts: BTreeMap<(usize, WettkampfKey), usize>,
    platzierungen: BTreeMap<(StartPosition, u32), usize>,
}

/// Ein Start und die Zeile, auf die seine Zeiten und seine Besetzung verweisen: im Protokoll das
/// erste Ergebnis, in der Vereinsergebnisliste die Person oder Staffel.
#[derive(Clone, Copy)]
struct StartRow {
    position: StartPosition,
    line: u32,
    element: &'static str,
}

impl StartIndex {
    /// Sucht den Start zu einer Zeile mit Zeiten oder Besetzung.
    fn find(
        &mut self,
        id: Option<u32>,
        key: Option<WettkampfKey>,
        row: SourceRow<'_>,
        report: &mut Report,
    ) -> Option<StartPosition> {
        let (id, key) = (id?, key?);
        let start = match &self.last {
            Some((last_id, last_key, start)) if *last_id == id && *last_key == key => *start,
            _ => {
                let start = *self.by_id.get(&(id, key.clone()))?;
                self.last = Some((id, key, start));
                start
            }
        };
        if start.line > row.line {
            report.note_early(row.line, row.def.name, start.element);
        }
        Some(start.position)
    }
}

/// Person oder Staffel, zu der ein Ergebnis gehört.
struct Owner {
    list: &'static str,
    index: usize,
    id: u32,
    /// Zeile und Element von Person oder Staffel, falls sie eine eigene haben.
    row: Option<(u32, &'static str)>,
}

/// Trägt ein Ergebnis bei Person oder Staffel ein. Die Datei wiederholt es je Wertung; im
/// Modell ist es ein Start mit mehreren Platzierungen.
fn add_result<S: Gewertet>(
    starts: &mut Vec<S>,
    index: &mut StartIndex,
    owner: &Owner,
    ergebnis: Ergebnis,
    row: SourceRow<'_>,
    report: &mut Report,
) {
    let (number, new) = find_or_push(
        starts,
        &mut index.starts,
        (owner.index, ergebnis.wettkampf.clone()),
        |start| (owner.index, start.wettkampf().clone()),
        || S::new(&ergebnis),
    );
    let position = (owner.index, number);
    if new {
        let (line, element) = owner.row.unwrap_or((row.line, row.def.name));
        let start = StartRow { position, line, element };
        index.by_id.entry((owner.id, ergebnis.wettkampf.clone())).or_insert(start);
    }
    let Some(start) = starts.get_mut(number) else {
        return;
    };
    if !start.matches(&ergebnis) {
        conflict(row, report);
        return;
    }
    let place = Place::ROOT.at(owner.list, owner.index).at("starts", number);
    let platzierungen = start.platzierungen();
    let platzierung = ergebnis.platzierung;
    let (at, new) = find_or_push(
        platzierungen,
        &mut index.platzierungen,
        (position, platzierung.wertung),
        |known| (position, known.wertung),
        || platzierung.clone(),
    );
    let place = place.at("platzierungen", at);
    if new {
        report.locate(row.line, place);
    } else if platzierungen.get(at) == Some(&platzierung) {
        report.push(
            Finding::new(DiagnosticCode::DuplicateEntry)
                .line(row.line)
                .place(place)
                .element(row.def.name)
                .value(row.text),
        );
    } else {
        conflict(row, report);
    }
}

/// Hängt einen Eintrag an, den die Datei je Wertung wiederholen darf.
///
/// `key_of` erkennt Einträge zur selben Sache. Steht dort dasselbe, ist die Zeile eine bloße
/// Wiederholung; steht dort etwas anderes, widerspricht sie.
fn add_repeated<T: PartialEq + Clone, K: Ord>(
    list: &mut Vec<T>,
    index: &mut BTreeMap<K, usize>,
    entry: &T,
    key_of: impl Fn(&T) -> K,
    place: impl FnOnce(usize) -> Place,
    row: SourceRow<'_>,
    report: &mut Report,
) {
    let (at, new) = find_or_push(list, index, key_of(entry), &key_of, || entry.clone());
    if new {
        report.locate(row.line, place(at));
    } else if list.get(at) != Some(entry) {
        conflict(row, report);
    }
}

struct Builder {
    liste: Ergebnisliste,
    /// Erster Wettkampf zu Nummer und Art.
    wettkaempfe: BTreeMap<WettkampfKey, usize>,
    /// Erste Person und erste Staffel zu einer Kennung. Nur in der Vereinsergebnisliste, wo
    /// beide eine eigene Zeile haben.
    personen: BTreeMap<u32, usize>,
    staffeln: BTreeMap<u32, usize>,
    einzelstarts: StartIndex,
    staffelstarts: StartIndex,
    lines: Lines,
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
            einzelstarts: StartIndex::default(),
            staffelstarts: StartIndex::default(),
            lines: Lines::new(),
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
            self.lines.wettkaempfe.insert(key.clone(), source.line);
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
            self.lines.wertungen.insert(id, source.line);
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
            let kennzahl = vereinskennzahl.value();
            if let Some(kennzahl) = kennzahl {
                self.lines.vereine.insert(kennzahl, source.line);
            }
            self.liste.vereine.push(Verein::new(
                text(vereinsbezeichnung),
                kennzahl,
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
        let mut known = BTreeMap::new();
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

            let index = *known.entry(data.key(id, verein, kennzahl)).or_insert_with(|| {
                let bezug = Vereinsbezug::new(verein, kennzahl);
                self.liste.personen.push(data.into_person(id, bezug));
                self.liste.personen.len() - 1
            });
            let Some(person) = self.liste.personen.get_mut(index) else {
                continue;
            };
            self.lines.check(&wettkampf, wertung, source, report);
            if let Some(kennzahl) = &kennzahl {
                self.lines.vereine.check(kennzahl, source, report);
            }
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: None,
            };
            let owner = Owner { list: "personen", index, id, row: None };
            let verzeichnis = &mut self.einzelstarts;
            add_result(&mut person.starts, verzeichnis, &owner, ergebnis, source, report);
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
            self.lines.personen.insert(id, source.line);
            self.personen.entry(id).or_insert(index);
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
                veranstaltungs_id.value().and_then(|id| Some((id, *self.personen.get(&id)?)));
            let person = index.and_then(|(id, i)| Some((id, i, self.liste.personen.get_mut(i)?)));
            let (Some(wettkampf), Some(wertung), Some((id, index, person))) =
                (wettkampf_key(wettkampfnr, wettkampfart), wertungs_id.value(), person)
            else {
                skip(source, report);
                continue;
            };
            self.lines.check(&wettkampf, wertung, source, report);
            self.lines.personen.check(&id, source, report);
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: None,
            };
            let row = self.lines.personen.row(&id);
            let owner = Owner { list: "personen", index, id, row };
            let verzeichnis = &mut self.einzelstarts;
            add_result(&mut person.starts, verzeichnis, &owner, ergebnis, source, report);
        }
    }

    /// Der Start einer Person in einem Wettkampf und seine Stelle.
    fn start(
        &mut self,
        id: Option<u32>,
        key: Option<WettkampfKey>,
        row: SourceRow<'_>,
        report: &mut Report,
    ) -> Option<(StartPosition, Place, &mut Start)> {
        if let Some(key) = &key {
            self.lines.wettkaempfe.check(key, row, report);
        }
        let (person, start) = self.einzelstarts.find(id, key, row, report)?;
        let place = Place::ROOT.at("personen", person).at("starts", start);
        let found = self.liste.personen.get_mut(person)?.starts.get_mut(start)?;
        Some(((person, start), place, found))
    }

    fn pnzwischenzeiten(&mut self, rows: Rows<'_, PnzwischenzeitRow<'_>>, report: &mut Report) {
        let mut seen = BTreeMap::new();
        for (source, row) in rows {
            let PnzwischenzeitRow {
                veranstaltungs_id,
                wettkampfnr,
                wettkampfart,
                distanz,
                zwischenzeit,
            } = row;
            let start = self.start(
                veranstaltungs_id.value(),
                wettkampf_key(wettkampfnr, wettkampfart),
                source,
                report,
            );
            let (Some((at, place, start)), Some(meter), Some(zeit)) =
                (start, distanz.value(), zwischenzeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.zwischenzeiten,
                &mut seen,
                &Zwischenzeit::new(meter, zeit),
                |zeit| (at, zeit.meter),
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
            let start = self.start(
                veranstaltungs_id.value(),
                wettkampf_key(wettkampfnr, wettkampfart),
                source,
                report,
            );
            let (Some((_, place, start)), Some(vor_signal), Some(zeit)) =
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
        let mut known = BTreeMap::new();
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

            // Die Kennung allein genügt nicht: Sie ist im Protokoll nur je Wettkampf eindeutig.
            let index = *known.entry((id, mannschaft, verein, kennzahl)).or_insert_with(|| {
                let bezug = Vereinsbezug::new(verein, kennzahl);
                self.liste.staffeln.push(Staffel::new(id, mannschaft, bezug));
                self.liste.staffeln.len() - 1
            });
            let Some(staffel) = self.liste.staffeln.get_mut(index) else {
                continue;
            };
            self.lines.check(&wettkampf, wertung, source, report);
            if let Some(kennzahl) = &kennzahl {
                self.lines.vereine.check(kennzahl, source, report);
            }
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: disqualifiziert(startnummer_disqualifiziert),
            };
            let owner = Owner { list: "staffeln", index, id, row: None };
            let verzeichnis = &mut self.staffelstarts;
            add_result(&mut staffel.starts, verzeichnis, &owner, ergebnis, source, report);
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
            self.lines.staffeln.insert(id, source.line);
            self.staffeln.entry(id).or_insert(index);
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
                .and_then(|id| Some((id, *self.staffeln.get(&id)?)));
            let staffel = index.and_then(|(id, i)| Some((id, i, self.liste.staffeln.get_mut(i)?)));
            let (Some(wettkampf), Some(wertung), Some((id, index, staffel))) =
                (wettkampf_key(wettkampfnr, wettkampfart), wertungs_id.value(), staffel)
            else {
                skip(source, report);
                continue;
            };
            self.lines.check(&wettkampf, wertung, source, report);
            self.lines.staffeln.check(&id, source, report);
            let ergebnis = Ergebnis {
                wettkampf,
                platzierung: Platzierung::new(wertung, platz.value()),
                endzeit: endzeit.value(),
                nichtwertung: grund_der_nichtwertung.value(),
                bemerkung: optional_text(disqualifikationsbemerkung),
                enm: erhoehtes_nachtraegliches_meldegeld.value(),
                disqualifiziert: disqualifiziert(startnummer_disqualifiziert),
            };
            let row = self.lines.staffeln.row(&id);
            let owner = Owner { list: "staffeln", index, id, row };
            let verzeichnis = &mut self.staffelstarts;
            add_result(&mut staffel.starts, verzeichnis, &owner, ergebnis, source, report);
        }
    }

    /// Der Start einer Staffel in einem Wettkampf und seine Stelle.
    fn staffelstart(
        &mut self,
        id: Option<u32>,
        key: Option<WettkampfKey>,
        row: SourceRow<'_>,
        report: &mut Report,
    ) -> Option<(StartPosition, Place, &mut Staffelstart)> {
        if let Some(key) = &key {
            self.lines.wettkaempfe.check(key, row, report);
        }
        let (staffel, start) = self.staffelstarts.find(id, key, row, report)?;
        let place = Place::ROOT.at("staffeln", staffel).at("starts", start);
        let found = self.liste.staffeln.get_mut(staffel)?.starts.get_mut(start)?;
        Some(((staffel, start), place, found))
    }

    fn staffelpersonen(&mut self, rows: Rows<'_, StaffelpersonRow<'_>>, report: &mut Report) {
        let mut seen = BTreeMap::new();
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
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key, source, report);
            let (Some((at, place, start)), Some(position)) = (start, startnummer.value()) else {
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
                &mut seen,
                &schwimmer,
                |schwimmer| (at, schwimmer.position),
                |index| place.at("besetzung", index),
                source,
                report,
            );
        }
    }

    fn stzwischenzeiten(&mut self, rows: Rows<'_, StzwischenzeitRow<'_>>, report: &mut Report) {
        let mut seen = BTreeMap::new();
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
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key, source, report);
            let (Some((at, place, start)), Some(position), Some(meter), Some(zeit)) =
                (start, startnummer.value(), distanz.value(), zwischenzeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.zwischenzeiten,
                &mut seen,
                &Staffelzwischenzeit::new(position, meter, zeit),
                |zeit| (at, zeit.position, zeit.meter),
                |index| place.at("zwischenzeiten", index),
                source,
                report,
            );
        }
    }

    fn stabloesen(&mut self, rows: Rows<'_, StabloeseRow<'_>>, report: &mut Report) {
        let mut seen = BTreeMap::new();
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
            let start = self.staffelstart(veranstaltungs_id_staffel.value(), key, source, report);
            let (Some((at, place, start)), Some(position), Some(vor_signal), Some(zeit)) =
                (start, startnummer.value(), art.value(), reaktionszeit.value())
            else {
                skip(source, report);
                continue;
            };
            add_repeated(
                &mut start.abloesen,
                &mut seen,
                &Abloese::new(position, zeit, vor_signal),
                |abloese| (at, abloese.position),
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
