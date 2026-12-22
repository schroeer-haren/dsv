import { createDiagnostic } from '../diagnostics/create.js';
import type { Diagnostic, DiagnosticCode } from '../diagnostics/types.js';
import type { TypedRecord } from '../parse/parse-typed-list.js';
import type {
  MeldungHandicapV8,
  MeldungKariabschnittV8,
  MeldungKarimeldungV8,
  MeldungPnmeldungV8,
  MeldungStmeldungV8,
  MeldungVeranstaltungV8,
  MeldungWettkampfV8,
} from '../schema/generated.js';
import type { FormatVersion } from '../validate/format-version.js';
import type { Datum } from '../values/datum.js';
import { encodeDatum } from '../values/datum.js';
import { encodeUhrzeit } from '../values/uhrzeit.js';
import { encodeZeit } from '../values/zeit.js';
import { DsvWriteError } from './write-error.js';
import { writeVereinsmeldeliste } from './write-vereinsmeldeliste.js';

type Geschlecht = MeldungPnmeldungV8['geschlecht'];

export interface MeldungAbschnittInput {
  readonly nummer: number;
  readonly datum: Datum;
  /** Minuten seit Mitternacht. */
  readonly anfangszeit: number;
  /** `true`, wenn die Anfangszeit relativ zum Ende des Vorabschnitts gilt. */
  readonly relativeAngabe?: boolean;
}

export interface MeldungWettkampfInput {
  readonly nummer: number;
  /**
   * `V` für Vorlauf oder `E` für Entscheidung. Andere Arten kennt die Meldeliste
   * nicht; ein Finale gehört nicht in die Meldung.
   */
  readonly art: Extract<MeldungWettkampfV8['wettkampfart'], 'V' | 'E'>;
  readonly abschnittsnr: number;
  /**
   * `1` bei Einzelwettkämpfen, bei Staffeln die Zahl der Teilnehmenden. Pflicht,
   * weil ein leeres Feld in der Datei „Einzelwettkampf" bedeutet.
   */
  readonly anzahlStarter: number;
  readonly einzelstrecke: number;
  readonly technik: MeldungWettkampfV8['technik'];
  readonly ausuebung: MeldungWettkampfV8['ausuebung'];
  readonly geschlecht: MeldungWettkampfV8['geschlecht'];
  readonly qualifikationAus?: {
    readonly nummer: number;
    readonly art: NonNullable<MeldungWettkampfV8['qualifikationswettkampfart']>;
  } | null;
}

export interface MeldungVereinInput {
  readonly bezeichnung: string;
  /** Vierstellig, `0` ausserhalb des DSV; mit führender Null als Zeichenkette. */
  readonly kennzahl: number | string;
  /** 1 bis 18, `0` bei ausländischen Vereinen, `99` bei Auswahlmannschaften. */
  readonly landesschwimmverband: number;
  /** Dreistellig, etwa `GER`. */
  readonly nationenkuerzel: string;
  /** Ob eine Lastschrift-Erlaubnis vorliegt; entfällt in DSV7. */
  readonly lastschrift?: boolean;
}

export interface MeldungAnsprechpartnerInput {
  /** Nachname, Vorname. */
  readonly name: string;
  readonly strasse?: string;
  readonly plz?: string;
  readonly ort?: string;
  /** Dreistellig, etwa `GER`. */
  readonly land?: string;
  readonly telefon?: string;
  readonly fax?: string;
  readonly email: string;
}

export interface MeldungKampfrichterInput {
  readonly nummer: number;
  /** Nachname, Vorname. */
  readonly name: string;
  readonly kampfrichtergruppe: MeldungKarimeldungV8['kampfrichtergruppe'];
  /** Entfällt in DSV7. */
  readonly geschlecht?: Geschlecht;
  /** Die Abschnitte, für die die Person zur Verfügung steht. */
  readonly einsaetze?: readonly {
    readonly abschnittsnummer: number;
    readonly einsatzwunsch?: MeldungKariabschnittV8['einsatzwunsch'];
  }[];
}

export interface MeldungTrainerInput {
  readonly nummer: number;
  /** Nachname, Vorname. */
  readonly name: string;
  /** Entfällt in DSV7. */
  readonly geschlecht?: Geschlecht;
}

export interface MeldungStartInput {
  readonly wettkampfnr: number;
  /** Hundertstelsekunden; ohne Angabe wird ohne Zeit gemeldet. */
  readonly meldezeit?: number | null;
}

export interface MeldungPersonInput {
  /** Kennung innerhalb dieser Meldung; Staffeln verweisen darauf. */
  readonly veranstaltungsId: number;
  /** Nachname, Vorname. */
  readonly name: string;
  /** Sechsstellig; ohne Angabe wird die vorgeschriebene `0` geschrieben. */
  readonly dsvId?: number | string | null;
  readonly geschlecht: Geschlecht;
  /** Vierstellig. */
  readonly jahrgang: number;
  readonly altersklasse?: number;
  /** Die `nummer` eines Eintrags aus `trainer`. */
  readonly nummerTrainer?: number | null;
  /** Höchstens drei Nationenkürzel, dreistellig. */
  readonly nationalitaeten?: readonly string[];
  readonly handicap?: Omit<MeldungHandicapV8, 'veranstaltungsId'> | null;
  /** Leer bei reinen Staffelschwimmern; auch sie müssen hier stehen. */
  readonly starts?: readonly MeldungStartInput[];
}

export interface MeldungStaffelStartInput extends MeldungStartInput {
  readonly personen?: readonly {
    /** Die `veranstaltungsId` eines Eintrags aus `personen`. */
    readonly veranstaltungsId: number;
    /** Platz in der Staffel, ab 1. */
    readonly startnummer: number;
  }[];
}

export interface MeldungStaffelInput {
  /** Kennung innerhalb dieser Meldung. */
  readonly veranstaltungsId: number;
  /** `1` für die erste Mannschaft, `2` für die zweite. */
  readonly nummerDerMannschaft: number;
  readonly wertungsklasseTyp: MeldungStmeldungV8['wertungsklasseTyp'];
  readonly mindestJgAk: string;
  /** Ohne Angabe gilt `mindestJgAk`, nicht „offen". */
  readonly maximalJgAk?: string;
  readonly name?: string;
  readonly starts: readonly MeldungStaffelStartInput[];
}

/** Eine Vereinsmeldung als Objekte, Eingabe von `buildVereinsmeldeliste`. */
export interface VereinsmeldungInput {
  readonly erzeuger: {
    readonly software: string;
    readonly version: string;
    /** E-Mail-Adresse des Software-Herstellers. */
    readonly kontakt: string;
  };
  readonly veranstaltung: {
    readonly bezeichnung: string;
    readonly ort: string;
    readonly bahnlaenge: MeldungVeranstaltungV8['bahnlaenge'];
    readonly zeitmessung: MeldungVeranstaltungV8['zeitmessung'];
  };
  readonly abschnitte: readonly MeldungAbschnittInput[];
  /** In der Reihenfolge, in der sie stattfinden. */
  readonly wettkaempfe: readonly MeldungWettkampfInput[];
  readonly verein: MeldungVereinInput;
  readonly ansprechpartner: MeldungAnsprechpartnerInput;
  readonly kampfrichter?: readonly MeldungKampfrichterInput[];
  readonly trainer?: readonly MeldungTrainerInput[];
  readonly personen?: readonly MeldungPersonInput[];
  readonly staffeln?: readonly MeldungStaffelInput[];
}

/**
 * Die Feldnamen eines Eingabetyps. `Record<keyof T, true>` erzwingt, dass ein
 * neues Feld auch hier steht — vergessen führte dazu, dass es abgewiesen wird.
 */
type Keys<T> = Readonly<Record<keyof T, true>>;
type Element<T> = NonNullable<T> extends readonly (infer E)[] ? E : never;

const MELDUNG_KEYS: Keys<VereinsmeldungInput> = {
  erzeuger: true,
  veranstaltung: true,
  abschnitte: true,
  wettkaempfe: true,
  verein: true,
  ansprechpartner: true,
  kampfrichter: true,
  trainer: true,
  personen: true,
  staffeln: true,
};
const ERZEUGER_KEYS: Keys<VereinsmeldungInput['erzeuger']> = {
  software: true,
  version: true,
  kontakt: true,
};
const VERANSTALTUNG_KEYS: Keys<VereinsmeldungInput['veranstaltung']> = {
  bezeichnung: true,
  ort: true,
  bahnlaenge: true,
  zeitmessung: true,
};
const ABSCHNITT_KEYS: Keys<MeldungAbschnittInput> = {
  nummer: true,
  datum: true,
  anfangszeit: true,
  relativeAngabe: true,
};
const DATUM_KEYS: Keys<Datum> = { day: true, month: true, year: true };
const WETTKAMPF_KEYS: Keys<MeldungWettkampfInput> = {
  nummer: true,
  art: true,
  abschnittsnr: true,
  anzahlStarter: true,
  einzelstrecke: true,
  technik: true,
  ausuebung: true,
  geschlecht: true,
  qualifikationAus: true,
};
const QUALIFIKATION_KEYS: Keys<NonNullable<MeldungWettkampfInput['qualifikationAus']>> = {
  nummer: true,
  art: true,
};
const VEREIN_KEYS: Keys<MeldungVereinInput> = {
  bezeichnung: true,
  kennzahl: true,
  landesschwimmverband: true,
  nationenkuerzel: true,
  lastschrift: true,
};
const ANSPRECHPARTNER_KEYS: Keys<MeldungAnsprechpartnerInput> = {
  name: true,
  strasse: true,
  plz: true,
  ort: true,
  land: true,
  telefon: true,
  fax: true,
  email: true,
};
const KAMPFRICHTER_KEYS: Keys<MeldungKampfrichterInput> = {
  nummer: true,
  name: true,
  kampfrichtergruppe: true,
  geschlecht: true,
  einsaetze: true,
};
const EINSATZ_KEYS: Keys<Element<MeldungKampfrichterInput['einsaetze']>> = {
  abschnittsnummer: true,
  einsatzwunsch: true,
};
const TRAINER_KEYS: Keys<MeldungTrainerInput> = { nummer: true, name: true, geschlecht: true };
const PERSON_KEYS: Keys<MeldungPersonInput> = {
  veranstaltungsId: true,
  name: true,
  dsvId: true,
  geschlecht: true,
  jahrgang: true,
  altersklasse: true,
  nummerTrainer: true,
  nationalitaeten: true,
  handicap: true,
  starts: true,
};
const HANDICAP_KEYS: Keys<NonNullable<MeldungPersonInput['handicap']>> = {
  dbsId: true,
  ipcId: true,
  startklasse: true,
  startklasseBrust: true,
  startklasseLagen: true,
  exceptions: true,
};
const START_KEYS: Keys<MeldungStartInput> = { wettkampfnr: true, meldezeit: true };
const STAFFEL_KEYS: Keys<MeldungStaffelInput> = {
  veranstaltungsId: true,
  nummerDerMannschaft: true,
  wertungsklasseTyp: true,
  mindestJgAk: true,
  maximalJgAk: true,
  name: true,
  starts: true,
};
const STAFFELSTART_KEYS: Keys<MeldungStaffelStartInput> = { ...START_KEYS, personen: true };
const STAFFELPERSON_KEYS: Keys<Element<MeldungStaffelStartInput['personen']>> = {
  veranstaltungsId: true,
  startnummer: true,
};

/**
 * Sucht Felder, die es in der Eingabe nicht gibt.
 *
 * TypeScript meldet ein überzähliges Feld nur im Objektliteral, nicht in einem
 * Objekt aus `map` oder einer Variablen. Ein optionales Feld fällt dabei
 * unbemerkt aus: `meldzeit` ergäbe eine Meldung ohne Zeit, `start` statt
 * `starts` gar keine. Ein nicht gesetztes Feld (`undefined`) gilt als fehlend.
 *
 * Läuft vor allem anderen und verträgt deshalb auch eine Eingabe, der Listen
 * oder Objekte fehlen.
 */
function findUnknownFields(meldung: VereinsmeldungInput): Diagnostic[] {
  const found: Diagnostic[] = [];

  function check(value: object | null | undefined, path: string, keys: object): void {
    for (const [field, content] of Object.entries(value ?? {})) {
      if (content === undefined || Object.hasOwn(keys, field)) continue;
      found.push(
        createDiagnostic(
          'unknown-field',
          'error',
          `Unknown field ${field} in ${path === '' ? 'the input' : path}`,
          { line: 1, data: { field, path: path === '' ? field : `${path}.${field}` } },
        ),
      );
    }
  }

  /** Prüft jeden Eintrag einer Liste und steigt mit `visit` zu seinen Teilen ab. */
  function each<T extends object>(
    list: readonly T[] | undefined,
    path: string,
    keys: Keys<T>,
    visit: (entry: T, path: string) => void = () => {},
  ): void {
    for (const [i, entry] of (list ?? []).entries()) {
      const entryPath = `${path}[${String(i)}]`;
      check(entry, entryPath, keys);
      visit(entry, entryPath);
    }
  }

  check(meldung, '', MELDUNG_KEYS);
  check(meldung.erzeuger, 'erzeuger', ERZEUGER_KEYS);
  check(meldung.veranstaltung, 'veranstaltung', VERANSTALTUNG_KEYS);
  each(meldung.abschnitte, 'abschnitte', ABSCHNITT_KEYS, (abschnitt, path) => {
    check(abschnitt.datum, `${path}.datum`, DATUM_KEYS);
  });
  each(meldung.wettkaempfe, 'wettkaempfe', WETTKAMPF_KEYS, (wettkampf, path) => {
    check(wettkampf.qualifikationAus, `${path}.qualifikationAus`, QUALIFIKATION_KEYS);
  });
  check(meldung.verein, 'verein', VEREIN_KEYS);
  check(meldung.ansprechpartner, 'ansprechpartner', ANSPRECHPARTNER_KEYS);
  each(meldung.kampfrichter, 'kampfrichter', KAMPFRICHTER_KEYS, (kampfrichter, path) => {
    each(kampfrichter.einsaetze, `${path}.einsaetze`, EINSATZ_KEYS);
  });
  each(meldung.trainer, 'trainer', TRAINER_KEYS);
  each(meldung.personen, 'personen', PERSON_KEYS, (person, path) => {
    check(person.handicap, `${path}.handicap`, HANDICAP_KEYS);
    each(person.starts, `${path}.starts`, START_KEYS);
  });
  each(meldung.staffeln, 'staffeln', STAFFEL_KEYS, (staffel, path) => {
    each(staffel.starts, `${path}.starts`, STAFFELSTART_KEYS, (start, startPath) => {
      each(start.personen, `${startPath}.personen`, STAFFELPERSON_KEYS);
    });
  });

  return found;
}

export interface BuildOptions {
  /** Pflicht: Die Übergangsfrist für DSV7 endet, still vorgeben hiesse raten. */
  readonly version: FormatVersion;
  readonly eol?: '\r\n' | '\n';
}

/** Eine Zahl als Feldwert; Fehlendes ergibt ein leeres Feld. */
const zahl = (value: number | string | null | undefined): string => String(value ?? '');

/**
 * Schreibt eine Vereinsmeldeliste aus Objekten statt aus Records.
 *
 * Starts stehen bei ihrer Person, die Aufstellung bei ihrem Staffelstart; Datum,
 * Uhrzeit und Zeit haben dieselbe Form wie im Objektgraphen von
 * `projectVereinsmeldeliste`. Feldnamen, Reihenfolge der Elemente, die
 * vorgeschriebene DSV-ID `0` und die Schreibweise der Werte sind Sache dieser
 * Funktion. Die Reihenfolge ist die des Beispiels der Spezifikation: Auf jede
 * Person folgen ihre Starts, auf jede Staffel ihr Start und ihre Aufstellung.
 *
 * Ein Feld, das die Eingabe nicht kennt, ergibt `unknown-field` — auch dort, wo
 * TypeScript es nicht bemerkt.
 *
 * Geprüft wird im Übrigen wie bei `writeVereinsmeldeliste`, einschliesslich
 * `checkVereinsmeldeliste`. Zusätzlich nennt jeder Befund, der zu einem Objekt
 * der Eingabe gehört, dessen Stelle in `data.path`, etwa
 * `personen[3].starts[0]`.
 *
 * @throws {DsvWriteError} wenn die Meldung nicht der Spezifikation entspricht.
 */
export function buildVereinsmeldeliste(
  meldung: VereinsmeldungInput,
  options: BuildOptions,
): string {
  // Zuerst und für sich: Fehlt durch einen Tippfehler eine ganze Liste, käme der
  // Aufbau darunter gar nicht so weit, die Ursache zu nennen.
  const unknown = findUnknownFields(meldung);
  if (unknown.length > 0) throw new DsvWriteError(unknown);

  const records: TypedRecord[] = [];
  /** Je Record das Objekt der Eingabe, aus dem er entstanden ist. */
  const paths: string[] = [];
  const failures: Diagnostic[] = [];

  function add(element: string, path: string, values: Record<string, string>): void {
    records.push({ element, line: records.length + 1, values });
    paths.push(path);
  }

  /** Kodiert einen Wert und merkt sich einen Fehler, statt sofort abzubrechen. */
  function encode<T>(path: string, value: T, encoder: (value: T) => string): string {
    try {
      return encoder(value);
    } catch (error) {
      if (!(error instanceof DsvWriteError)) throw error;
      failures.push(...error.diagnostics.map((d) => withPath(d, path)));
      return '';
    }
  }

  const meldezeit = (path: string, start: MeldungStartInput): string =>
    start.meldezeit === undefined || start.meldezeit === null
      ? ''
      : encode(`${path}.meldezeit`, start.meldezeit, encodeZeit);

  /** Merkt sich einen Wert, der gar nicht erst in die Datei gelangen soll. */
  function reject(
    code: DiagnosticCode,
    message: string,
    data: Readonly<Record<string, unknown>> & { readonly path: string },
  ): void {
    failures.push(createDiagnostic(code, 'error', message, { line: records.length + 1, data }));
  }

  /**
   * Nur `true` und `false`, nicht was JavaScript für wahr hält: Der Objektgraph
   * liefert `'N'`, und als Text wäre das ein Ja.
   */
  function jaNein(path: string, element: string, field: string, value: unknown): string {
    if (value === undefined) return '';
    if (typeof value === 'boolean') return value ? 'J' : 'N';
    reject('invalid-value', `${element}.${field} must be true or false`, {
      element,
      field,
      value,
      path: `${path}.${field}`,
    });
    return '';
  }

  add('FORMAT', '', { listart: 'Vereinsmeldeliste', version: String(options.version) });

  const { erzeuger, veranstaltung, verein, ansprechpartner } = meldung;
  add('ERZEUGER', 'erzeuger', {
    software: erzeuger.software,
    version: erzeuger.version,
    kontakt: erzeuger.kontakt,
  });
  add('VERANSTALTUNG', 'veranstaltung', {
    veranstaltungsbezeichnung: veranstaltung.bezeichnung,
    veranstaltungsort: veranstaltung.ort,
    bahnlaenge: veranstaltung.bahnlaenge,
    zeitmessung: veranstaltung.zeitmessung,
  });

  for (const [i, abschnitt] of meldung.abschnitte.entries()) {
    const path = `abschnitte[${String(i)}]`;
    add('ABSCHNITT', path, {
      abschnittsnr: zahl(abschnitt.nummer),
      abschnittsdatum: encode(`${path}.datum`, abschnitt.datum, encodeDatum),
      anfangszeit: encode(`${path}.anfangszeit`, abschnitt.anfangszeit, encodeUhrzeit),
      relativeAngabe: jaNein(path, 'ABSCHNITT', 'relativeAngabe', abschnitt.relativeAngabe),
    });
  }

  for (const [i, wettkampf] of meldung.wettkaempfe.entries()) {
    const path = `wettkaempfe[${String(i)}]`;
    // Über `unknown`: Wer die Wettkämpfe aus einer Ausschreibung übernimmt, hat
    // dort Zeichenketten und Finals.
    const art: unknown = wettkampf.art;
    if (typeof art === 'string' && art.trim() !== '' && art !== 'V' && art !== 'E') {
      reject(
        'invalid-enum-value',
        `WETTKAMPF ${zahl(wettkampf.nummer)} has type ${art}; an entry list holds only V and E`,
        { element: 'WETTKAMPF', field: 'wettkampfart', value: art, path: `${path}.art` },
      );
    }
    const anzahlStarter: unknown = wettkampf.anzahlStarter;
    if (anzahlStarter === undefined || anzahlStarter === null) {
      reject(
        'missing-required-field',
        `WETTKAMPF ${zahl(wettkampf.nummer)} needs anzahlStarter: 1, or the size of the relay`,
        { element: 'WETTKAMPF', field: 'anzahlStarter', path: `${path}.anzahlStarter` },
      );
    } else if (!Number.isInteger(anzahlStarter) || Number(anzahlStarter) < 1) {
      reject(
        'invalid-value',
        `WETTKAMPF ${zahl(wettkampf.nummer)}: anzahlStarter must be an integer of at least 1`,
        {
          element: 'WETTKAMPF',
          field: 'anzahlStarter',
          value: anzahlStarter,
          path: `${path}.anzahlStarter`,
        },
      );
    }

    add('WETTKAMPF', path, {
      wettkampfnr: zahl(wettkampf.nummer),
      wettkampfart: wettkampf.art,
      abschnittsnr: zahl(wettkampf.abschnittsnr),
      anzahlStarter: zahl(wettkampf.anzahlStarter),
      einzelstrecke: zahl(wettkampf.einzelstrecke),
      technik: wettkampf.technik,
      ausuebung: wettkampf.ausuebung,
      geschlecht: wettkampf.geschlecht,
      qualifikationswettkampfnr: zahl(wettkampf.qualifikationAus?.nummer),
      qualifikationswettkampfart: wettkampf.qualifikationAus?.art ?? '',
    });
  }

  add('VEREIN', 'verein', {
    vereinsbezeichnung: verein.bezeichnung,
    vereinskennzahl: zahl(verein.kennzahl),
    landesschwimmverband: zahl(verein.landesschwimmverband),
    nationenkuerzel: verein.nationenkuerzel,
    lastschrift: jaNein('verein', 'VEREIN', 'lastschrift', verein.lastschrift),
  });
  add('ANSPRECHPARTNER', 'ansprechpartner', {
    name: ansprechpartner.name,
    strasse: ansprechpartner.strasse ?? '',
    plz: ansprechpartner.plz ?? '',
    ort: ansprechpartner.ort ?? '',
    land: ansprechpartner.land ?? '',
    telefon: ansprechpartner.telefon ?? '',
    fax: ansprechpartner.fax ?? '',
    email: ansprechpartner.email,
  });

  for (const [i, kampfrichter] of (meldung.kampfrichter ?? []).entries()) {
    const path = `kampfrichter[${String(i)}]`;
    const nummerKampfrichter = zahl(kampfrichter.nummer);
    add('KARIMELDUNG', path, {
      nummerKampfrichter,
      name: kampfrichter.name,
      kampfrichtergruppe: kampfrichter.kampfrichtergruppe,
      geschlecht: kampfrichter.geschlecht ?? '',
    });
    for (const [j, einsatz] of (kampfrichter.einsaetze ?? []).entries()) {
      add('KARIABSCHNITT', `${path}.einsaetze[${String(j)}]`, {
        nummerKampfrichter,
        abschnittsnummer: zahl(einsatz.abschnittsnummer),
        einsatzwunsch: einsatz.einsatzwunsch ?? '',
      });
    }
  }

  for (const [i, trainer] of (meldung.trainer ?? []).entries()) {
    add('TRAINER', `trainer[${String(i)}]`, {
      nummerTrainer: zahl(trainer.nummer),
      name: trainer.name,
      geschlecht: trainer.geschlecht ?? '',
    });
  }

  for (const [i, person] of (meldung.personen ?? []).entries()) {
    const path = `personen[${String(i)}]`;
    const veranstaltungsId = zahl(person.veranstaltungsId);
    const nationalitaeten = person.nationalitaeten ?? [];
    if (nationalitaeten.length > 3) {
      reject(
        'invalid-value',
        `A person has at most three nationalities, found ${String(nationalitaeten.length)}`,
        { element: 'PNMELDUNG', value: nationalitaeten, path: `${path}.nationalitaeten` },
      );
    }

    add('PNMELDUNG', path, {
      name: person.name,
      dsvId: zahl(person.dsvId ?? 0),
      veranstaltungsId,
      geschlecht: person.geschlecht,
      jahrgang: zahl(person.jahrgang),
      altersklasse: zahl(person.altersklasse),
      nummerTrainer: zahl(person.nummerTrainer),
      nationalitaet1: nationalitaeten[0] ?? '',
      nationalitaet2: nationalitaeten[1] ?? '',
      nationalitaet3: nationalitaeten[2] ?? '',
    });

    const { handicap } = person;
    if (handicap !== undefined && handicap !== null) {
      add('HANDICAP', `${path}.handicap`, {
        veranstaltungsId,
        dbsId: handicap.dbsId ?? '',
        ipcId: handicap.ipcId ?? '',
        startklasse: handicap.startklasse,
        startklasseBrust: handicap.startklasseBrust,
        startklasseLagen: handicap.startklasseLagen,
        exceptions: handicap.exceptions ?? '',
      });
    }

    for (const [j, start] of (person.starts ?? []).entries()) {
      const startPath = `${path}.starts[${String(j)}]`;
      add('STARTPN', startPath, {
        veranstaltungsId,
        wettkampfnummer: zahl(start.wettkampfnr),
        meldezeit: meldezeit(startPath, start),
      });
    }
  }

  for (const [i, staffel] of (meldung.staffeln ?? []).entries()) {
    const path = `staffeln[${String(i)}]`;
    const veranstaltungsIdStaffel = zahl(staffel.veranstaltungsId);
    add('STMELDUNG', path, {
      nummerDerMannschaft: zahl(staffel.nummerDerMannschaft),
      veranstaltungsIdStaffel,
      wertungsklasseTyp: staffel.wertungsklasseTyp,
      mindestJgAk: staffel.mindestJgAk,
      maximalJgAk: staffel.maximalJgAk ?? '',
      nameDerStaffel: staffel.name ?? '',
    });

    for (const [j, start] of staffel.starts.entries()) {
      const startPath = `${path}.starts[${String(j)}]`;
      const wettkampfnummer = zahl(start.wettkampfnr);
      add('STARTST', startPath, {
        veranstaltungsIdStaffel,
        wettkampfnummer,
        meldezeit: meldezeit(startPath, start),
      });
      for (const [k, person] of (start.personen ?? []).entries()) {
        add('STAFFELPERSON', `${startPath}.personen[${String(k)}]`, {
          veranstaltungsIdStaffel,
          wettkampfnummer,
          veranstaltungsId: zahl(person.veranstaltungsId),
          startnummer: zahl(person.startnummer),
        });
      }
    }
  }

  add('DATEIENDE', '', {});

  // Erst hier werfen: So stehen alle nicht darstellbaren Werte auf einmal da.
  if (failures.length > 0) throw new DsvWriteError(failures);

  try {
    return writeVereinsmeldeliste(records, options);
  } catch (error) {
    if (!(error instanceof DsvWriteError)) throw error;
    // Die Ausgabe führt je Record genau eine Zeile.
    throw new DsvWriteError(error.diagnostics.map((d) => withPath(d, paths[d.line - 1] ?? '')));
  }
}

function withPath(diagnostic: Diagnostic, path: string): Diagnostic {
  return path === '' ? diagnostic : { ...diagnostic, data: { ...diagnostic.data, path } };
}
