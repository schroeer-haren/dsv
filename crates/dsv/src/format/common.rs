//! Übersetzung der Elemente, die in mehreren Listen vorkommen, in beide Richtungen.
//!
//! Wettkämpfe und Anschriften stehen in verschiedenen Elementen mit denselben Feldern. Für sie
//! gibt es je einen Satz Zellen ([`WettkampfCells`], [`KontaktCells`]): Die Liste zerlegt ihre
//! Zeile vollständig und reicht die Zellen hierher.

use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};

use crate::diagnostic::{DiagnosticCode, Finding, Place, Report};
use crate::format::RowWriter;
use crate::format::reader::SourceRow;
use crate::model::{
    Ausrichter, Erzeuger, Kontakt, Qualifikation, Veranstaltung, Wertung, WettkampfKey,
};
use crate::schema::codes::{
    Ausuebung, Bahnlaenge, Bestenliste, Geschlecht, Technik, Wettkampfart, Zeitmessung,
};
use crate::schema::common::{
    AusrichterRow, ErzeugerRow, VeranstalterRow, VeranstaltungRow, WertungRow, WettkampfRow,
};
use crate::schema::{Cell, Listenart, Version};
use crate::value::{Strecke, Wertungsklasse};

/// Feldname im Modell zu einem Feld der Norm, für die Elemente mit gleicher Bedeutung in jeder
/// Liste. `None` heißt: ein Verweis auf den Eintrag, zu dem die Zeile gehört, oder unbekannt.
pub(crate) fn model_field(element: &str, field: &str) -> Option<&'static str> {
    Some(match (element, field) {
        ("ERZEUGER", "software") => "software",
        ("ERZEUGER", "version") => "version",
        ("ERZEUGER", "kontakt") => "kontakt",
        ("VERANSTALTUNG", "veranstaltungsbezeichnung") => "bezeichnung",
        ("VERANSTALTUNG", "veranstaltungsort") => "ort",
        ("VERANSTALTUNG", "bahnlaenge") => "bahnlaenge",
        ("VERANSTALTUNG", "zeitmessung") => "zeitmessung",
        ("VERANSTALTER", _) => "veranstalter",
        ("AUSRICHTER", "nameDesAusrichters") => "name",
        ("AUSRICHTER", "name") => "kontakt.name",
        ("AUSRICHTER", "strasse") => "kontakt.strasse",
        ("AUSRICHTER", "plz") => "kontakt.plz",
        ("AUSRICHTER", "ort") => "kontakt.ort",
        ("AUSRICHTER", "land") => "kontakt.land",
        ("AUSRICHTER", "telefon") => "kontakt.telefon",
        ("AUSRICHTER", "fax") => "kontakt.fax",
        ("AUSRICHTER", "email") => "kontakt.email",
        ("ABSCHNITT", "abschnittsnr") | ("WETTKAMPF", "wettkampfnr") => "nummer",
        ("ABSCHNITT", "abschnittsdatum") => "datum",
        ("ABSCHNITT", "anfangszeit") => "anfangszeit",
        ("ABSCHNITT", "relativeAngabe") => "relativ",
        ("WETTKAMPF", "wettkampfart") => "art",
        ("WETTKAMPF", "abschnittsnr") => "abschnitt",
        ("WETTKAMPF", "anzahlStarter") => "strecke.starter",
        ("WETTKAMPF", "einzelstrecke") => "strecke.meter",
        ("WETTKAMPF", "technik") => "technik",
        ("WETTKAMPF", "ausuebung") => "ausuebung",
        ("WETTKAMPF", "zuordnungBestenliste") => "bestenliste",
        ("WETTKAMPF", "qualifikationswettkampfnr") => "qualifikation.nummer",
        ("WETTKAMPF", "qualifikationswettkampfart") => "qualifikation.art",
        ("WERTUNG", "wertungsId") => "id",
        ("WERTUNG", "wertungsname") => "name",
        ("WERTUNG" | "PFLICHTZEIT", "wertungsklasseTyp") => "klasse.typ",
        ("WERTUNG" | "PFLICHTZEIT", "mindestJgAk") => "klasse.von",
        ("WERTUNG" | "PFLICHTZEIT", "maximalJgAk") => "klasse.bis",
        ("WETTKAMPF" | "WERTUNG" | "PFLICHTZEIT", "geschlecht") => "geschlecht",
        _ => return None,
    })
}

/// Feldnamen einer Anschrift.
pub(crate) fn kontakt_field(field: &str) -> Option<&'static str> {
    Some(match field {
        "name" => "name",
        "strasse" => "strasse",
        "plz" => "plz",
        "ort" => "ort",
        "land" => "land",
        "telefon" => "telefon",
        "fax" => "fax",
        "email" => "email",
        _ => return None,
    })
}

/// Zeilen eines Elements in der Reihenfolge der Datei.
pub(crate) type Rows<'a, T> = Vec<(SourceRow<'a>, T)>;

/// Verwirft eine Zeile, die sich nicht zuordnen lässt.
pub(crate) fn skip(row: SourceRow<'_>, report: &mut Report) {
    report.skip(row.line, row.def.name, row.text, DiagnosticCode::RowSkipped);
}

/// Die erste Zeile eines Elements, das nur einmal vorkommen darf. Weitere passen nicht ins
/// Modell; dass sie da sind, hat der Leser schon gemeldet.
pub(crate) fn only<'a, T>(rows: Rows<'a, T>, report: &mut Report) -> Option<(SourceRow<'a>, T)> {
    let mut rows = rows.into_iter();
    let first = rows.next();
    for (source, _) in rows {
        skip(source, report);
    }
    first
}

pub(crate) fn text(cell: Cell<'_, &str>) -> String {
    cell.value().unwrap_or_default().to_owned()
}

pub(crate) fn optional_text(cell: Cell<'_, &str>) -> Option<String> {
    cell.value().map(ToOwned::to_owned)
}

pub(crate) fn text_cell(value: &str) -> Cell<'_, &str> {
    Cell::Value(value)
}

pub(crate) fn optional_text_cell(value: Option<&String>) -> Cell<'_, &str> {
    value.map(String::as_str).into()
}

/// Eine Pflichtzahl, deren Ersatzwert `0` eine gültige Aussage wäre: Fehlt sie, ist das ein
/// Verlust. Einen unlesbaren Wert hat der Leser schon verzeichnet.
pub(crate) fn number<T: Default>(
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

pub(crate) fn wettkampf_key(
    nummer: Cell<'_, u16>,
    art: Cell<'_, Wettkampfart>,
) -> Option<WettkampfKey> {
    Some(WettkampfKey::new(nummer.value()?, art.value()?))
}

pub(crate) fn read_erzeuger(rows: Rows<'_, ErzeugerRow<'_>>, report: &mut Report) -> Erzeuger {
    let Some((source, row)) = only(rows, report) else {
        return Erzeuger::new("", "", "");
    };
    let ErzeugerRow { software, version, kontakt } = row;
    report.locate(source.line, Place::ROOT.field("erzeuger"));
    Erzeuger::new(text(software), text(version), text(kontakt))
}

pub(crate) fn write_erzeuger(erzeuger: &Erzeuger, w: &mut RowWriter<'_>) {
    let Erzeuger { software, version, kontakt } = erzeuger;
    w.row(
        Place::ROOT.field("erzeuger"),
        &ErzeugerRow {
            software: text_cell(software),
            version: text_cell(version),
            kontakt: text_cell(kontakt),
        },
    );
}

pub(crate) fn read_veranstaltung(
    rows: Rows<'_, VeranstaltungRow<'_>>,
    report: &mut Report,
) -> Veranstaltung {
    let Some((source, row)) = only(rows, report) else {
        return Veranstaltung::new("", "", Bahnlaenge::missing(), Zeitmessung::missing());
    };
    let VeranstaltungRow { veranstaltungsbezeichnung, veranstaltungsort, bahnlaenge, zeitmessung } =
        row;
    report.locate(source.line, Place::ROOT.field("veranstaltung"));
    Veranstaltung::new(
        text(veranstaltungsbezeichnung),
        text(veranstaltungsort),
        bahnlaenge.value().unwrap_or_else(Bahnlaenge::missing),
        zeitmessung.value().unwrap_or_else(Zeitmessung::missing),
    )
}

pub(crate) fn write_veranstaltung(veranstaltung: &Veranstaltung, w: &mut RowWriter<'_>) {
    let Veranstaltung { bezeichnung, ort, bahnlaenge, zeitmessung } = veranstaltung;
    w.row(
        Place::ROOT.field("veranstaltung"),
        &VeranstaltungRow {
            veranstaltungsbezeichnung: text_cell(bezeichnung),
            veranstaltungsort: text_cell(ort),
            bahnlaenge: Cell::Value(bahnlaenge.clone()),
            zeitmessung: Cell::Value(zeitmessung.clone()),
        },
    );
}

pub(crate) fn read_veranstalter(
    rows: Rows<'_, VeranstalterRow<'_>>,
    report: &mut Report,
) -> String {
    let Some((source, row)) = only(rows, report) else {
        return String::new();
    };
    let VeranstalterRow { name_des_veranstalters } = row;
    report.locate(source.line, Place::ROOT);
    text(name_des_veranstalters)
}

pub(crate) fn write_veranstalter(name: &str, w: &mut RowWriter<'_>) {
    w.row(Place::ROOT, &VeranstalterRow { name_des_veranstalters: text_cell(name) });
}

pub(crate) fn read_ausrichter(
    rows: Rows<'_, AusrichterRow<'_>>,
    report: &mut Report,
) -> Option<Ausrichter> {
    let (source, row) = only(rows, report)?;
    let AusrichterRow { name_des_ausrichters, name, strasse, plz, ort, land, telefon, fax, email } =
        row;
    report.locate(source.line, Place::ROOT.field("ausrichter"));
    let kontakt = KontaktCells { name, strasse, plz, ort, land, telefon, fax, email };
    Some(Ausrichter::new(text(name_des_ausrichters), kontakt.read()))
}

pub(crate) fn write_ausrichter(ausrichter: &Ausrichter, w: &mut RowWriter<'_>) {
    let KontaktCells { name, strasse, plz, ort, land, telefon, fax, email } =
        KontaktCells::new(&ausrichter.kontakt);
    let name_des_ausrichters = text_cell(&ausrichter.name);
    w.row(
        Place::ROOT.field("ausrichter"),
        &AusrichterRow { name_des_ausrichters, name, strasse, plz, ort, land, telefon, fax, email },
    );
}

/// Eine Person mit Anschrift: in `AUSRICHTER`, `MELDEADRESSE` und `ANSPRECHPARTNER`.
pub(crate) struct KontaktCells<'a> {
    pub(crate) name: Cell<'a, &'a str>,
    pub(crate) strasse: Cell<'a, &'a str>,
    pub(crate) plz: Cell<'a, &'a str>,
    pub(crate) ort: Cell<'a, &'a str>,
    pub(crate) land: Cell<'a, &'a str>,
    pub(crate) telefon: Cell<'a, &'a str>,
    pub(crate) fax: Cell<'a, &'a str>,
    pub(crate) email: Cell<'a, &'a str>,
}

impl<'a> KontaktCells<'a> {
    pub(crate) fn new(kontakt: &'a Kontakt) -> Self {
        let Kontakt { name, email, strasse, plz, ort, land, telefon, fax } = kontakt;
        Self {
            name: text_cell(name),
            strasse: optional_text_cell(strasse.as_ref()),
            plz: optional_text_cell(plz.as_ref()),
            ort: optional_text_cell(ort.as_ref()),
            land: optional_text_cell(land.as_ref()),
            telefon: optional_text_cell(telefon.as_ref()),
            fax: optional_text_cell(fax.as_ref()),
            email: text_cell(email),
        }
    }

    pub(crate) fn read(self) -> Kontakt {
        Kontakt {
            name: text(self.name),
            email: text(self.email),
            strasse: optional_text(self.strasse),
            plz: optional_text(self.plz),
            ort: optional_text(self.ort),
            land: optional_text(self.land),
            telefon: optional_text(self.telefon),
            fax: optional_text(self.fax),
        }
    }
}

/// Ein Wettkampf ohne die Zuordnung zur Bestenliste, die der Meldeliste fehlt.
pub(crate) struct WettkampfCells<'a> {
    pub(crate) wettkampfnr: Cell<'a, u16>,
    pub(crate) wettkampfart: Cell<'a, Wettkampfart>,
    pub(crate) abschnittsnr: Cell<'a, u8>,
    pub(crate) anzahl_starter: Cell<'a, u16>,
    pub(crate) einzelstrecke: Cell<'a, u16>,
    pub(crate) technik: Cell<'a, Technik>,
    pub(crate) ausuebung: Cell<'a, Ausuebung>,
    pub(crate) geschlecht: Cell<'a, Geschlecht>,
    pub(crate) qualifikationswettkampfnr: Cell<'a, u16>,
    pub(crate) qualifikationswettkampfart: Cell<'a, Wettkampfart>,
}

/// Was in jeder Liste einen Wettkampf ausmacht.
pub(crate) struct WettkampfKern {
    pub(crate) key: WettkampfKey,
    pub(crate) abschnitt: u8,
    pub(crate) strecke: Strecke,
    pub(crate) technik: Technik,
    pub(crate) ausuebung: Ausuebung,
    pub(crate) geschlecht: Geschlecht,
    pub(crate) qualifikation: Option<Qualifikation>,
}

impl WettkampfKern {
    pub(crate) fn cells(self) -> WettkampfCells<'static> {
        let Self { key, abschnitt, strecke, technik, ausuebung, geschlecht, qualifikation } = self;
        let (nummer, art) = qualifikation.map_or((None, None), |q| (Some(q.nummer), q.art));
        WettkampfCells {
            wettkampfnr: Cell::Value(key.nummer),
            wettkampfart: Cell::Value(key.art),
            abschnittsnr: Cell::Value(abschnitt),
            anzahl_starter: strecke.starter.into(),
            einzelstrecke: Cell::Value(strecke.meter),
            technik: Cell::Value(technik),
            ausuebung: Cell::Value(ausuebung),
            geschlecht: Cell::Value(geschlecht),
            qualifikationswettkampfnr: nummer.into(),
            qualifikationswettkampfart: art.into(),
        }
    }
}

impl<'a> WettkampfCells<'a> {
    /// Trennt die Zuordnung zur Bestenliste ab.
    pub(crate) fn split(row: WettkampfRow<'a>) -> (Self, Cell<'a, Bestenliste>) {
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
        let cells = Self {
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
        (cells, zuordnung_bestenliste)
    }

    pub(crate) fn join(self, bestenliste: Bestenliste) -> WettkampfRow<'a> {
        WettkampfRow {
            wettkampfnr: self.wettkampfnr,
            wettkampfart: self.wettkampfart,
            abschnittsnr: self.abschnittsnr,
            anzahl_starter: self.anzahl_starter,
            einzelstrecke: self.einzelstrecke,
            technik: self.technik,
            ausuebung: self.ausuebung,
            geschlecht: self.geschlecht,
            zuordnung_bestenliste: Cell::Value(bestenliste),
            qualifikationswettkampfnr: self.qualifikationswettkampfnr,
            qualifikationswettkampfart: self.qualifikationswettkampfart,
        }
    }

    /// Liest den Wettkampf. Ohne Nummer oder Art lässt sich nichts zuordnen; die Zeile steht
    /// dann in `losses`.
    pub(crate) fn read(self, source: SourceRow<'_>, report: &mut Report) -> Option<WettkampfKern> {
        let Some(key) = wettkampf_key(self.wettkampfnr, self.wettkampfart) else {
            skip(source, report);
            return None;
        };
        let art = self.qualifikationswettkampfart.value();
        let qualifikation = match self.qualifikationswettkampfnr.value() {
            Some(nummer) => Some(Qualifikation { nummer, art }),
            None => {
                // Eine Art ohne Nummer verweist auf nichts.
                if let Some(art) = art {
                    let field = "qualifikationswettkampfart";
                    report.lose(source.line, source.def.name, Some(field), art.code());
                    // Bei Zwischenlauf und Finale meldet das schon `check::rows`.
                    let reported =
                        matches!(key.art, Wettkampfart::Zwischenlauf | Wettkampfart::Finale)
                            && report.listenart != Listenart::Vereinsmeldeliste;
                    if !reported {
                        report.push(
                            Finding::new(DiagnosticCode::ConditionalFieldRequired)
                                .line(source.line)
                                .element(source.def.name)
                                .field("qualifikationswettkampfnr"),
                        );
                    }
                }
                None
            }
        };
        Some(WettkampfKern {
            key,
            abschnitt: number(self.abschnittsnr, source, "abschnittsnr", report),
            strecke: Strecke {
                starter: self.anzahl_starter.value(),
                meter: number(self.einzelstrecke, source, "einzelstrecke", report),
            },
            technik: self.technik.value().unwrap_or_else(Technik::missing),
            ausuebung: self.ausuebung.value().unwrap_or_else(Ausuebung::missing),
            geschlecht: self.geschlecht.value().unwrap_or_else(Geschlecht::missing),
            qualifikation,
        })
    }
}

/// Ein Wettkampf, an dem Wertungen hängen.
pub(crate) trait MitWertungen {
    fn key(&self) -> WettkampfKey;
    fn geschlecht(&self) -> &Geschlecht;
    fn wertungen(&self) -> &[Wertung];
    fn wertungen_mut(&mut self) -> &mut Vec<Wertung>;
}

/// Hängt eine Wertung an ihren Wettkampf und liefert ihre Kennung. `index` nennt den ersten
/// Wettkampf zu Nummer und Art.
pub(crate) fn read_wertung<W: MitWertungen>(
    row: WertungRow<'_>,
    source: SourceRow<'_>,
    wettkaempfe: &mut [W],
    index: &BTreeMap<WettkampfKey, usize>,
    report: &mut Report,
) -> Option<u32> {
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
    let index = wettkampf_key(wettkampfnr, wettkampfart).and_then(|key| index.get(&key).copied());
    let wettkampf = index.and_then(|i| Some((i, wettkaempfe.get_mut(i)?)));
    let (Some(id), Some((index, wettkampf))) = (wertungs_id.value(), wettkampf) else {
        skip(source, report);
        return None;
    };
    let wertung = Wertung {
        id,
        klasse: Wertungsklasse::from_fields(
            wertungsklasse_typ.value(),
            mindest_jg_ak.raw(),
            maximal_jg_ak.raw(),
        ),
        // Ohne Angabe gilt das Geschlecht des Wettkampfs.
        geschlecht: geschlecht.value().unwrap_or_else(|| wettkampf.geschlecht().clone()),
        name: text(wertungsname),
    };
    let wertungen = wettkampf.wertungen_mut();
    let place = Place::ROOT.at("wettkaempfe", index).at("wertungen", wertungen.len());
    report.locate(source.line, place);
    wertungen.push(wertung);
    Some(id)
}

/// Schreibt die Wertungen aller Wettkämpfe.
pub(crate) fn write_wertungen<W: MitWertungen>(wettkaempfe: &[W], w: &mut RowWriter<'_>) {
    for (index, wettkampf) in wettkaempfe.iter().enumerate() {
        for (position, wertung) in wettkampf.wertungen().iter().enumerate() {
            let Wertung { id, klasse, geschlecht, name } = wertung;
            let key = wettkampf.key();
            let (typ, von, bis) = klasse.to_fields();
            // Im Protokoll kennt ein Wettkampf `divers` schon in DSV7, eine Wertung erst ab
            // DSV8. Das leere Feld sagt dasselbe: Es gilt das Geschlecht des Wettkampfs.
            let inherited = *geschlecht == Geschlecht::Divers
                && geschlecht == wettkampf.geschlecht()
                && w.report.version == Version::Dsv7;
            w.row(
                Place::ROOT.at("wettkaempfe", index).at("wertungen", position),
                &WertungRow {
                    wettkampfnr: Cell::Value(key.nummer),
                    wettkampfart: Cell::Value(key.art),
                    wertungs_id: Cell::Value(*id),
                    wertungsklasse_typ: Cell::Value(typ),
                    mindest_jg_ak: text_cell(&von),
                    maximal_jg_ak: text_cell(&bis),
                    geschlecht: if inherited {
                        Cell::Empty
                    } else {
                        Cell::Value(geschlecht.clone())
                    },
                    wertungsname: text_cell(name),
                },
            );
        }
    }
}
