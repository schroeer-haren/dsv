import { createDiagnostic } from '../diagnostics/create.js';
import { WETTKAMPFDEFINITIONSLISTE } from '../schema/wettkampfdefinitionsliste.js';
import { createDefaultLookup } from './defaults.js';
import type { Diagnostic } from '../diagnostics/types.js';
import type {
  TypedRecord,
  Wettkampfdefinitionsliste,
} from '../parse/parse-wettkampfdefinitionsliste.js';
import type { Datum } from '../values/datum.js';
import { decodeDatum } from '../values/datum.js';
import { decodeUhrzeit } from '../values/uhrzeit.js';
import { decodeZeit } from '../values/zeit.js';

/**
 * Objektgraph einer Wettkampfdefinitionsliste.
 *
 * Die Projektion setzt auf den flachen Records auf und löst deren Bezüge auf:
 * Wettkämpfe hängen an ihrem Abschnitt, Wertungen und Pflichtzeiten an ihrem
 * Wettkampf. Bewusste Festlegungen:
 *
 * - Nur einfache Objekte, keine Klassen. Beim Dual-Publish für ESM und CJS gibt
 *   es zwei Modulinstanzen; `instanceof` schlüge über diese Grenze fehl, und
 *   Prototyp-Methoden liessen sich nicht wegoptimieren.
 * - Alle Bezüge werden sofort aufgelöst, nicht über Getter. Lazy Auflösung
 *   verschöbe Fehler auf einen unvorhersehbaren Zeitpunkt und zeigte in der
 *   Konsole Getter statt Werte.
 * - Keine Rückverweise. Ein Zeiger vom Wettkampf auf seinen Abschnitt erzeugte
 *   einen Zyklus, an dem `JSON.stringify` wirft. Stattdessen stehen Index-Maps
 *   auf der obersten Ebene.
 * - Werte bleiben Zeichenketten, ausser Datum, Uhrzeit und Zeit. Die Rohwerte
 *   sind für den Round-Trip nötig; die drei Zeittypen sind ohne Dekodierung
 *   aber praktisch unbrauchbar.
 */
export interface DefinitionVeranstaltung {
  readonly bezeichnung: string;
  readonly ort: string;
  readonly bahnlaenge: string;
  readonly zeitmessung: string;
}

/** Die Schwimmhalle, in der die Veranstaltung stattfindet. */
export interface DefinitionVeranstaltungsort {
  readonly nameSchwimmhalle: string;
  readonly strasse: string;
  readonly plz: string;
  readonly ort: string;
  readonly land: string;
  readonly telefon: string;
  readonly fax: string;
  readonly email: string;
  readonly line: number;
}

/** Der durchführende Verein samt Ansprechperson. */
export interface DefinitionAusrichter {
  readonly nameDesAusrichters: string;
  /** Name der Ansprechperson. */
  readonly name: string;
  readonly strasse: string;
  readonly plz: string;
  readonly ort: string;
  readonly land: string;
  readonly telefon: string;
  readonly fax: string;
  readonly email: string;
  readonly line: number;
}

/** Wohin die Meldungen gehen. */
export interface DefinitionMeldeadresse {
  readonly name: string;
  readonly strasse: string;
  readonly plz: string;
  readonly ort: string;
  readonly land: string;
  readonly telefon: string;
  readonly fax: string;
  readonly email: string;
  readonly line: number;
}

/** Das Ende der Meldefrist. */
export interface DefinitionMeldeschluss {
  readonly datum: Datum | null;
  /** Minuten seit Mitternacht, `null` ohne oder bei ungültiger Angabe. */
  readonly uhrzeit: number | null;
  readonly line: number;
}

/** Das Konto für die Meldegelder. */
export interface DefinitionBankverbindung {
  readonly nameDerBank: string;
  readonly iban: string;
  readonly bic: string;
  /** Erst ab DSV8; in einer DSV7-Datei leer. */
  readonly kontoinhaber: string;
  readonly line: number;
}

/** Der Zeitraum, in dem Pflichtzeiten erzielt sein müssen. */
export interface DefinitionNachweis {
  readonly von: Datum | null;
  /** `null` ohne oder bei ungültiger Angabe. */
  readonly bis: Datum | null;
  /** `25`, `50`, `FW` oder `AL` für alle Bahnlängen. */
  readonly bahnlaenge: string;
  readonly line: number;
}

/**
 * Ein Meldegeldposten.
 *
 * `Meldegeldpauschale` gilt in DSV7 je Meldung, ab DSV8 je Verein — wer Beträge
 * zusammenzählt, braucht die Formatversion der Datei.
 */
export interface DefinitionMeldegeld {
  readonly typ: string;
  /** Der Betrag, wie er in der Datei steht, etwa `10,00`. */
  readonly betrag: string;
  /** Der Betrag in Cent, `null` bei ungültiger Angabe. */
  readonly betragInCent: number | null;
  /** Nur beim Typ `Wkmeldegeld` vorgesehen, sonst `null`. */
  readonly wettkampfnr: number | null;
  readonly line: number;
}

/** Ein Veranstaltungsabschnitt samt der Wettkämpfe, die in ihm stattfinden. */
export interface DefinitionAbschnitt {
  readonly nummer: number;
  readonly datum: Datum | null;
  /** Minuten seit Mitternacht, `null` ohne oder bei ungültiger Angabe. */
  readonly einlass: number | null;
  /** Minuten seit Mitternacht, `null` ohne oder bei ungültiger Angabe. */
  readonly kampfrichtersitzung: number | null;
  /** Minuten seit Mitternacht, `null` ohne oder bei ungültiger Angabe. */
  readonly anfangszeit: number | null;
  /** `J`, wenn die Zeiten relativ zum Ende des Vorabschnitts gelten. */
  readonly relativeAngabe: string;
  readonly wettkaempfe: readonly DefinitionWettkampf[];
  /** Zeilennummer des zugrunde liegenden ABSCHNITT-Records, 1-basiert. */
  readonly line: number;
}

/** Eine Wertungsgruppe innerhalb eines Wettkampfes. */
export interface DefinitionWertung {
  /** Veranstaltungsweit eindeutige Kennung aus `wertungsId`. */
  readonly id: number;
  readonly wertungsklasseTyp: string;
  readonly mindestJgAk: string;
  /** Ohne Angabe in der Datei der Wert von `mindestJgAk`; `0` heisst „und jünger“. */
  readonly maximalJgAk: string;
  readonly geschlecht: string;
  readonly name: string;
  readonly line: number;
}

/** Eine Pflichtzeit eines Wettkampfes. */
export interface DefinitionPflichtzeit {
  readonly wertungsklasseTyp: string;
  readonly mindestJgAk: string;
  /** Ohne Angabe in der Datei der Wert von `mindestJgAk`; `0` heisst „und jünger“. */
  readonly maximalJgAk: string;
  /** Hundertstelsekunden, `null` bei ungültiger Angabe. */
  readonly zeit: number | null;
  readonly geschlecht: string;
  readonly line: number;
}

/**
 * Ein einzelner Wettkampf.
 *
 * Ein Wettkampf ist über das Paar aus `nummer` und `art` identifiziert, nicht
 * über die Nummer allein: Dieselbe Nummer kommt regelmässig als Vorlauf und als
 * Entscheidung vor.
 */
export interface DefinitionWettkampf {
  readonly nummer: number;
  readonly art: string;
  readonly abschnittsnr: number;
  readonly anzahlStarter: string;
  readonly einzelstrecke: number;
  readonly technik: string;
  readonly ausuebung: string;
  readonly geschlecht: string;
  readonly zuordnungBestenliste: string;
  readonly wertungen: readonly DefinitionWertung[];
  readonly pflichtzeiten: readonly DefinitionPflichtzeit[];
  /** Auflösung von qualifikationswettkampfnr/-art, `null` wenn nicht gesetzt. */
  readonly qualifikationAus: { readonly nummer: number; readonly art: string } | null;
  readonly line: number;
}

export interface Wettkampfdefinition {
  readonly veranstaltung: DefinitionVeranstaltung;
  /** `null`, wenn die Datei das Element nicht führt; ebenso bei den folgenden. */
  readonly veranstaltungsort: DefinitionVeranstaltungsort | null;
  /** Internetadresse der Ausschreibung, `''` ohne Angabe. */
  readonly ausschreibungImNetz: string;
  /** Name des Veranstalters, `''` ohne Angabe. */
  readonly veranstalter: string;
  readonly ausrichter: DefinitionAusrichter | null;
  readonly meldeadresse: DefinitionMeldeadresse | null;
  readonly meldeschluss: DefinitionMeldeschluss | null;
  readonly bankverbindung: DefinitionBankverbindung | null;
  /**
   * `J`, wenn die Meldegelder ausschliesslich eingezogen werden, sonst `N`;
   * `''`, wenn die Datei das Element nicht führt.
   */
  readonly lastschrift: string;
  /** Besondere Anmerkungen zur Veranstaltung, `''` ohne Angabe. */
  readonly besonderes: string;
  readonly nachweis: DefinitionNachweis | null;
  readonly meldegelder: readonly DefinitionMeldegeld[];
  readonly abschnitte: readonly DefinitionAbschnitt[];
  /** Wettkämpfe, deren `abschnittsnr` auf keinen Abschnitt zeigt. */
  readonly wettkaempfeOhneAbschnitt: readonly DefinitionWettkampf[];
  /** Schlüssel ist `${nummer}:${art}`. */
  readonly wettkampfByKey: ReadonlyMap<string, DefinitionWettkampf>;
  readonly wertungById: ReadonlyMap<number, DefinitionWertung>;
  readonly abschnittByNummer: ReadonlyMap<number, DefinitionAbschnitt>;
}

export interface DefinitionProjectionResult {
  readonly graph: Wettkampfdefinition;
  readonly diagnostics: readonly Diagnostic[];
}

const EMPTY_VERANSTALTUNG: DefinitionVeranstaltung = {
  bezeichnung: '',
  ort: '',
  bahnlaenge: '',
  zeitmessung: '',
};

/** Feldwert eines Records; fehlende Felder ergeben die leere Zeichenkette. */
const unterlassungswert = createDefaultLookup(WETTKAMPFDEFINITIONSLISTE);

function value(record: TypedRecord, name: string): string {
  // Leer heisst: nicht angegeben. Dann gilt der Unterlassungswert der
  // Spezifikation, sofern das Feld einen führt — siehe `createDefaultLookup`.
  const raw = record.values[name]?.trim() ?? '';
  return raw === '' ? unterlassungswert(record.element, name) : raw;
}

/**
 * Die obere Grenze einer Wertungsklasse. Ihr Unterlassungswert ist der Wert von
 * `mindestJgAk` (dsv8.md:1214) und steht deshalb nicht im Schema. Wer das leere
 * Feld als „offen“ läse, zählte Jahrgänge mit, die nicht gemeint sind.
 */
function maximalJgAk(record: TypedRecord): string {
  return value(record, 'maximalJgAk') || value(record, 'mindestJgAk');
}

/**
 * Liest ein Zahlenfeld. Nicht lesbare Angaben ergeben `NaN` statt eines
 * geratenen Wertes — `Number('')` wäre `0` und damit eine echte Nummer.
 */
function number(record: TypedRecord, name: string): number {
  const raw = value(record, name).trim();
  if (raw === '' || !/^[+-]?\d+$/.test(raw)) return Number.NaN;
  return Number(raw);
}

/** Schlüssel eines Wettkampfes aus Nummer und Art. */
function key(nummer: number, art: string): string {
  return `${nummer}:${art}`;
}

/** Ein Diagnostic auf der Zeile eines Records; Spalten kennt diese Ebene nicht. */
function at(line: number): {
  line: number;
} {
  return { line };
}

/** Zwischenstand eines Wettkampfes, dessen Kinderlisten noch wachsen. */
interface WettkampfBuilder {
  readonly wertungen: DefinitionWertung[];
  readonly pflichtzeiten: DefinitionPflichtzeit[];
  readonly wettkampf: DefinitionWettkampf;
}

/**
 * Baut aus einer gelesenen Wettkampfdefinitionsliste einen Objektgraph mit
 * aufgelösten Bezügen.
 *
 * Die Projektion bricht nie ab: Zeigt ein Bezug ins Leere oder ist ein
 * Schlüssel doppelt vergeben, entsteht eine Warnung, und der Graph wird — bei
 * doppelten Schlüsseln gewinnt der erste — so vollständig wie möglich
 * aufgebaut. Ein Wettkampf ohne auffindbaren Abschnitt geht nicht verloren,
 * sondern landet in `wettkaempfeOhneAbschnitt`.
 */
export function projectWettkampfdefinitionsliste(
  liste: Wettkampfdefinitionsliste,
): DefinitionProjectionResult {
  const diagnostics: Diagnostic[] = [];

  const veranstaltung = projectVeranstaltung(liste.records);

  const abschnitte: DefinitionAbschnitt[] = [];
  const abschnittWettkaempfe = new Map<DefinitionAbschnitt, DefinitionWettkampf[]>();
  const abschnittByNummer = new Map<number, DefinitionAbschnitt>();

  for (const record of liste.records) {
    if (record.element !== 'ABSCHNITT') continue;

    const wettkaempfe: DefinitionWettkampf[] = [];
    const nummer = number(record, 'abschnittsnr');
    const abschnitt: DefinitionAbschnitt = {
      nummer,
      datum: decodeDatum(value(record, 'abschnittsdatum')),
      einlass: decodeUhrzeit(value(record, 'einlass')),
      kampfrichtersitzung: decodeUhrzeit(value(record, 'kampfrichtersitzung')),
      anfangszeit: decodeUhrzeit(value(record, 'anfangszeit')),
      relativeAngabe: value(record, 'relativeAngabe'),
      wettkaempfe,
      line: record.line,
    };

    abschnitte.push(abschnitt);
    abschnittWettkaempfe.set(abschnitt, wettkaempfe);

    if (abschnittByNummer.has(nummer)) {
      diagnostics.push(
        createDiagnostic(
          'ambiguous-reference',
          'warning',
          `Duplicate ABSCHNITT number ${nummer}; the first one wins`,
          { ...at(record.line), data: { element: 'ABSCHNITT', abschnittsnr: nummer } },
        ),
      );
    } else if (Number.isFinite(nummer)) {
      abschnittByNummer.set(nummer, abschnitt);
    }
  }

  const builders = new Map<string, WettkampfBuilder>();
  const wettkaempfeOhneAbschnitt: DefinitionWettkampf[] = [];

  for (const record of liste.records) {
    if (record.element !== 'WETTKAMPF') continue;

    const nummer = number(record, 'wettkampfnr');
    const art = value(record, 'wettkampfart');
    const abschnittsnr = number(record, 'abschnittsnr');

    const qualNummer = number(record, 'qualifikationswettkampfnr');
    const qualArt = value(record, 'qualifikationswettkampfart');
    const qualifikationAus =
      Number.isFinite(qualNummer) || qualArt !== '' ? { nummer: qualNummer, art: qualArt } : null;

    const wertungen: DefinitionWertung[] = [];
    const pflichtzeiten: DefinitionPflichtzeit[] = [];
    const wettkampf: DefinitionWettkampf = {
      nummer,
      art,
      abschnittsnr,
      anzahlStarter: value(record, 'anzahlStarter'),
      einzelstrecke: number(record, 'einzelstrecke'),
      technik: value(record, 'technik'),
      ausuebung: value(record, 'ausuebung'),
      geschlecht: value(record, 'geschlecht'),
      zuordnungBestenliste: value(record, 'zuordnungBestenliste'),
      wertungen,
      pflichtzeiten,
      qualifikationAus,
      line: record.line,
    };

    const wettkampfKey = key(nummer, art);
    if (builders.has(wettkampfKey)) {
      diagnostics.push(
        createDiagnostic(
          'ambiguous-reference',
          'warning',
          `Duplicate WETTKAMPF ${wettkampfKey}; the first one wins`,
          { ...at(record.line), data: { element: 'WETTKAMPF', key: wettkampfKey } },
        ),
      );
    } else {
      builders.set(wettkampfKey, { wertungen, pflichtzeiten, wettkampf });
    }

    const abschnitt = abschnittByNummer.get(abschnittsnr);
    if (abschnitt === undefined) {
      diagnostics.push(
        createDiagnostic(
          'dangling-reference',
          'warning',
          `WETTKAMPF ${wettkampfKey} refers to unknown ABSCHNITT ${value(record, 'abschnittsnr')}`,
          {
            ...at(record.line),
            data: { element: 'WETTKAMPF', key: wettkampfKey, abschnittsnr },
          },
        ),
      );
      wettkaempfeOhneAbschnitt.push(wettkampf);
    } else {
      abschnittWettkaempfe.get(abschnitt)?.push(wettkampf);
    }
  }

  // Qualifikationsbezüge erst prüfen, wenn alle Wettkämpfe bekannt sind — ein
  // Vorlauf darf in der Datei hinter seiner Entscheidung stehen.
  for (const record of liste.records) {
    if (record.element !== 'WETTKAMPF') continue;

    const qualNummer = number(record, 'qualifikationswettkampfnr');
    const qualArt = value(record, 'qualifikationswettkampfart');
    if (!Number.isFinite(qualNummer) && qualArt === '') continue;

    const qualKey = key(qualNummer, qualArt);
    if (builders.has(qualKey)) continue;

    diagnostics.push(
      createDiagnostic(
        'dangling-reference',
        'warning',
        `WETTKAMPF ${key(number(record, 'wettkampfnr'), value(record, 'wettkampfart'))} refers to unknown qualifying WETTKAMPF ${qualKey}`,
        {
          ...at(record.line),
          data: { element: 'WETTKAMPF', reference: 'qualifikation', wettkampf: qualKey },
        },
      ),
    );
  }

  const wertungById = new Map<number, DefinitionWertung>();

  for (const record of liste.records) {
    if (record.element !== 'WERTUNG') continue;

    const id = number(record, 'wertungsId');
    const wertung: DefinitionWertung = {
      id,
      wertungsklasseTyp: value(record, 'wertungsklasseTyp'),
      mindestJgAk: value(record, 'mindestJgAk'),
      maximalJgAk: maximalJgAk(record),
      geschlecht: value(record, 'geschlecht'),
      name: value(record, 'wertungsname'),
      line: record.line,
    };

    if (wertungById.has(id)) {
      diagnostics.push(
        createDiagnostic(
          'ambiguous-reference',
          'warning',
          `Duplicate WERTUNG id ${id}; the first one wins`,
          { ...at(record.line), data: { element: 'WERTUNG', wertungsId: id } },
        ),
      );
    } else if (Number.isFinite(id)) {
      wertungById.set(id, wertung);
    }

    const wettkampfKey = key(number(record, 'wettkampfnr'), value(record, 'wettkampfart'));
    const builder = builders.get(wettkampfKey);
    if (builder === undefined) {
      diagnostics.push(
        createDiagnostic(
          'dangling-reference',
          'warning',
          `WERTUNG ${id} refers to unknown WETTKAMPF ${wettkampfKey}`,
          {
            ...at(record.line),
            data: { element: 'WERTUNG', wertungsId: id, wettkampf: wettkampfKey },
          },
        ),
      );
      continue;
    }

    builder.wertungen.push(wertung);
  }

  for (const record of liste.records) {
    if (record.element !== 'PFLICHTZEIT') continue;

    const pflichtzeit: DefinitionPflichtzeit = {
      wertungsklasseTyp: value(record, 'wertungsklasseTyp'),
      mindestJgAk: value(record, 'mindestJgAk'),
      maximalJgAk: maximalJgAk(record),
      zeit: decodeZeit(value(record, 'pflichtzeit')),
      geschlecht: value(record, 'geschlecht'),
      line: record.line,
    };

    const wettkampfKey = key(number(record, 'wettkampfnr'), value(record, 'wettkampfart'));
    const builder = builders.get(wettkampfKey);
    if (builder === undefined) {
      diagnostics.push(
        createDiagnostic(
          'dangling-reference',
          'warning',
          `PFLICHTZEIT refers to unknown WETTKAMPF ${wettkampfKey}`,
          { ...at(record.line), data: { element: 'PFLICHTZEIT', wettkampf: wettkampfKey } },
        ),
      );
      continue;
    }

    builder.pflichtzeiten.push(pflichtzeit);
  }

  const wettkampfByKey = new Map<string, DefinitionWettkampf>();
  for (const [wettkampfKey, builder] of builders) {
    wettkampfByKey.set(wettkampfKey, builder.wettkampf);
  }

  return {
    graph: {
      veranstaltung,
      ...projectAngaben(liste.records),
      abschnitte,
      wettkaempfeOhneAbschnitt,
      wettkampfByKey,
      wertungById,
      abschnittByNummer,
    },
    diagnostics,
  };
}

/** Die Eckdaten der Veranstaltung; ohne VERANSTALTUNG-Record leere Werte. */
function projectVeranstaltung(records: readonly TypedRecord[]): DefinitionVeranstaltung {
  const record = records.find((r) => r.element === 'VERANSTALTUNG');
  if (record === undefined) return EMPTY_VERANSTALTUNG;

  return {
    bezeichnung: value(record, 'veranstaltungsbezeichnung'),
    ort: value(record, 'veranstaltungsort'),
    bahnlaenge: value(record, 'bahnlaenge'),
    zeitmessung: value(record, 'zeitmessung'),
  };
}

/** Ein Geldbetrag wie `10,00` in Cent; `null`, wenn er so nicht geschrieben ist. */
function decodeBetrag(raw: string): number | null {
  return /^\d+,\d{2}$/.test(raw) ? Number(raw.replace(',', '')) : null;
}

/** Die Angaben rund um Meldung und Bezahlung, an denen keine Bezüge hängen. */
function projectAngaben(
  records: readonly TypedRecord[],
): Pick<
  Wettkampfdefinition,
  | 'veranstaltungsort'
  | 'ausschreibungImNetz'
  | 'veranstalter'
  | 'ausrichter'
  | 'meldeadresse'
  | 'meldeschluss'
  | 'bankverbindung'
  | 'lastschrift'
  | 'besonderes'
  | 'nachweis'
  | 'meldegelder'
> {
  /** Projiziert das erste Element dieses Namens; ohne eines `null`. */
  function first<T>(element: string, project: (record: TypedRecord) => T): T | null {
    const record = records.find((r) => r.element === element);
    return record === undefined ? null : project(record);
  }

  const anschrift = (record: TypedRecord) => ({
    strasse: value(record, 'strasse'),
    plz: value(record, 'plz'),
    ort: value(record, 'ort'),
    land: value(record, 'land'),
    telefon: value(record, 'telefon'),
    fax: value(record, 'fax'),
    email: value(record, 'email'),
    line: record.line,
  });

  return {
    veranstaltungsort: first('VERANSTALTUNGSORT', (r) => ({
      nameSchwimmhalle: value(r, 'nameSchwimmhalle'),
      ...anschrift(r),
    })),
    ausschreibungImNetz: first('AUSSCHREIBUNGIMNETZ', (r) => value(r, 'internetadresse')) ?? '',
    veranstalter: first('VERANSTALTER', (r) => value(r, 'nameDesVeranstalters')) ?? '',
    ausrichter: first('AUSRICHTER', (r) => ({
      nameDesAusrichters: value(r, 'nameDesAusrichters'),
      name: value(r, 'name'),
      ...anschrift(r),
    })),
    meldeadresse: first('MELDEADRESSE', (r) => ({ name: value(r, 'name'), ...anschrift(r) })),
    meldeschluss: first('MELDESCHLUSS', (r) => ({
      datum: decodeDatum(value(r, 'datum')),
      uhrzeit: decodeUhrzeit(value(r, 'uhrzeit')),
      line: r.line,
    })),
    bankverbindung: first('BANKVERBINDUNG', (r) => ({
      nameDerBank: value(r, 'nameDerBank'),
      iban: value(r, 'iban'),
      bic: value(r, 'bic'),
      kontoinhaber: value(r, 'kontoinhaber'),
      line: r.line,
    })),
    lastschrift: first('LASTSCHRIFT', (r) => value(r, 'hinweis')) ?? '',
    besonderes: first('BESONDERES', (r) => value(r, 'anmerkungen')) ?? '',
    nachweis: first('NACHWEIS', (r) => ({
      von: decodeDatum(value(r, 'nachweisVon')),
      bis: decodeDatum(value(r, 'nachweisBis')),
      bahnlaenge: value(r, 'bahnlaenge'),
      line: r.line,
    })),
    meldegelder: records
      .filter((r) => r.element === 'MELDEGELD')
      .map((r) => {
        const nummer = number(r, 'wettkampfnr');
        const betrag = value(r, 'betrag');
        return {
          typ: value(r, 'meldegeldTyp'),
          betrag,
          betragInCent: decodeBetrag(betrag),
          wettkampfnr: Number.isFinite(nummer) ? nummer : null,
          line: r.line,
        };
      }),
  };
}
