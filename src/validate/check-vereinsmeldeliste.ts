import { createDiagnostic } from '../diagnostics/create.js';
import type { Diagnostic, DiagnosticCode } from '../diagnostics/types.js';
import type { TypedRecord } from '../parse/parse-typed-list.js';
import { decodeDatum } from '../values/datum.js';

/** Welches Feld ein Element innerhalb der Datei benennt. */
const IDENTIFYING_FIELD = {
  ABSCHNITT: 'abschnittsnr',
  WETTKAMPF: 'wettkampfnr',
  KARIMELDUNG: 'nummerKampfrichter',
  TRAINER: 'nummerTrainer',
  PNMELDUNG: 'veranstaltungsId',
  STMELDUNG: 'veranstaltungsIdStaffel',
} as const;

type Target = keyof typeof IDENTIFYING_FIELD;

interface Reference {
  readonly element: string;
  readonly field: string;
  readonly target: Target;
}

/**
 * Alle Verweise der Vereinsmeldeliste (dsv8.md:2055-2547): „definiert in
 * PNMELDUNG", „definiert in STMELDUNG" und so fort.
 *
 * Der Verweis auf den qualifizierenden Wettkampf fehlt hier, weil er Nummer
 * **und** Art nennt und auch nach hinten zeigen darf: Die Wettkämpfe stehen in
 * der Reihenfolge, in der sie stattfinden (dsv8.md:339 ff.).
 */
const REFERENCES: readonly Reference[] = [
  { element: 'WETTKAMPF', field: 'abschnittsnr', target: 'ABSCHNITT' },
  { element: 'KARIABSCHNITT', field: 'nummerKampfrichter', target: 'KARIMELDUNG' },
  { element: 'KARIABSCHNITT', field: 'abschnittsnummer', target: 'ABSCHNITT' },
  { element: 'PNMELDUNG', field: 'nummerTrainer', target: 'TRAINER' },
  { element: 'HANDICAP', field: 'veranstaltungsId', target: 'PNMELDUNG' },
  { element: 'STARTPN', field: 'veranstaltungsId', target: 'PNMELDUNG' },
  { element: 'STARTPN', field: 'wettkampfnummer', target: 'WETTKAMPF' },
  { element: 'STARTST', field: 'veranstaltungsIdStaffel', target: 'STMELDUNG' },
  { element: 'STARTST', field: 'wettkampfnummer', target: 'WETTKAMPF' },
  { element: 'STAFFELPERSON', field: 'veranstaltungsIdStaffel', target: 'STMELDUNG' },
  { element: 'STAFFELPERSON', field: 'wettkampfnummer', target: 'WETTKAMPF' },
  { element: 'STAFFELPERSON', field: 'veranstaltungsId', target: 'PNMELDUNG' },
];

interface UniqueKey {
  readonly element: string;
  readonly fields: readonly string[];
  /**
   * `ambiguous-reference`, wenn ein Schlüssel doppelt vergeben ist, auf den
   * andere Elemente zeigen; `duplicate-entry`, wenn derselbe Eintrag zweimal
   * dasteht.
   */
  readonly code: 'ambiguous-reference' | 'duplicate-entry';
}

/**
 * Was je Datei nur einmal vorkommen darf.
 *
 * KARIABSCHNITT fehlt bewusst: Mehrere Einsatzwünsche derselben Person für
 * denselben Abschnitt sind sinnvoll und kein doppelter Eintrag.
 */
const UNIQUE_KEYS: readonly UniqueKey[] = [
  { element: 'ABSCHNITT', fields: ['abschnittsnr'], code: 'ambiguous-reference' },
  // Dieselbe Nummer mit anderer Art ist üblich, etwa Vorlauf und Finale.
  { element: 'WETTKAMPF', fields: ['wettkampfnr', 'wettkampfart'], code: 'ambiguous-reference' },
  { element: 'KARIMELDUNG', fields: ['nummerKampfrichter'], code: 'ambiguous-reference' },
  { element: 'TRAINER', fields: ['nummerTrainer'], code: 'ambiguous-reference' },
  { element: 'PNMELDUNG', fields: ['veranstaltungsId'], code: 'ambiguous-reference' },
  { element: 'STMELDUNG', fields: ['veranstaltungsIdStaffel'], code: 'ambiguous-reference' },
  { element: 'HANDICAP', fields: ['veranstaltungsId'], code: 'duplicate-entry' },
  { element: 'STARTPN', fields: ['veranstaltungsId', 'wettkampfnummer'], code: 'duplicate-entry' },
  {
    element: 'STARTST',
    fields: ['veranstaltungsIdStaffel', 'wettkampfnummer'],
    code: 'duplicate-entry',
  },
  {
    element: 'STAFFELPERSON',
    fields: ['veranstaltungsIdStaffel', 'wettkampfnummer', 'startnummer'],
    code: 'duplicate-entry',
  },
  {
    element: 'STAFFELPERSON',
    fields: ['veranstaltungsIdStaffel', 'wettkampfnummer', 'veranstaltungsId'],
    code: 'duplicate-entry',
  },
];

const NATION = {
  test: (value: string): boolean => /^[A-Z]{3}$/.test(value),
  expected: 'a three-letter nation code',
};

interface Plausibility {
  readonly element: string;
  readonly field: string;
  readonly test: (value: string) => boolean;
  readonly expected: string;
}

/**
 * Vorgaben, die im Beschreibungstext der Spezifikation stehen und über den
 * Datentyp hinausgehen. Der Jahrgang hängt vom Datum der Veranstaltung ab und
 * steht deshalb nicht in der Tabelle.
 */
const PLAUSIBILITIES: readonly Plausibility[] = [
  {
    element: 'VEREIN',
    field: 'vereinskennzahl',
    test: (value) => /^(?:0+|\d{4})$/.test(value),
    expected: 'four digits, or 0 for clubs outside the DSV',
  },
  {
    element: 'VEREIN',
    field: 'landesschwimmverband',
    test: (value) => Number(value) <= 18 || Number(value) === 99,
    expected: '0 to 18, or 99 for selections',
  },
  { element: 'VEREIN', field: 'nationenkuerzel', ...NATION },
  { element: 'ANSPRECHPARTNER', field: 'land', ...NATION },
  {
    element: 'PNMELDUNG',
    field: 'dsvId',
    test: (value) => /^(?:0+|\d{6})$/.test(value),
    expected: 'six digits, or 0 if unknown',
  },
  {
    element: 'WETTKAMPF',
    field: 'anzahlStarter',
    test: (value) => Number(value) >= 1,
    expected: 'at least 1',
  },
  { element: 'PNMELDUNG', field: 'nationalitaet1', ...NATION },
  { element: 'PNMELDUNG', field: 'nationalitaet2', ...NATION },
  { element: 'PNMELDUNG', field: 'nationalitaet3', ...NATION },
];

/** Ältester Jahrgang, der noch als Angabe und nicht als Tippfehler gilt. */
const EARLIEST_JAHRGANG = 1900;

/** Ein Record mit seiner Stelle in der Liste. */
interface Entry {
  readonly index: number;
  readonly element: string;
  readonly record: TypedRecord;
}

function valueOf(entry: Entry, field: string): string {
  return (entry.record.values[field] ?? '').trim();
}

/** Vergleichsform eines Schlüssels: `04` und `4` meinen dieselbe Nummer. */
function normalize(value: string): string {
  return /^\d+$/.test(value) ? String(Number(value)) : value;
}

function finding(
  code: DiagnosticCode,
  entry: Entry,
  message: string,
  data: Readonly<Record<string, unknown>>,
): Diagnostic {
  return createDiagnostic(code, 'error', message, {
    line: entry.record.line,
    data: { element: entry.element, recordIndex: entry.index, ...data },
  });
}

/**
 * Prüft eine Vereinsmeldeliste über die einzelnen Zeilen hinaus: ob jeder
 * Verweis sein Ziel hat und erst danach steht, ob etwas doppelt gemeldet ist,
 * ob Einzel- und Staffelstarts zum Wettkampf passen und ob Kennzahlen,
 * Jahrgänge, Staffelplätze und Wertungsklassen plausibel sind.
 *
 * `writeVereinsmeldeliste` ruft die Prüfung selbst auf und verweigert die
 * Ausgabe bei jedem Befund; `writeVereinsmeldelistePreservingDefects` reicht
 * die Befunde durch und meldet sie. Beim Lesen läuft sie **nicht** mit — wer
 * eine fremde Meldedatei beurteilen will, ruft sie auf deren `records` auf.
 *
 * Pflichtfelder, Datentypen und Wertelisten sind nicht Gegenstand dieser
 * Funktion; darüber geben die Diagnostics von `parseVereinsmeldeliste`
 * Auskunft. Ein leeres Feld ergibt hier deshalb nie einen Befund.
 *
 * Jeder Befund nennt in `data` das Element (`element`) und die Stelle des
 * Records in der übergebenen Liste (`recordIndex`, ab 0).
 */
export function checkVereinsmeldeliste(records: readonly TypedRecord[]): Diagnostic[] {
  const entries = records.map((record, index): Entry => ({
    index,
    element: record.element.toUpperCase(),
    record,
  }));
  const byElement = new Map<string, Entry[]>();
  for (const entry of entries) {
    const bucket = byElement.get(entry.element);
    if (bucket === undefined) byElement.set(entry.element, [entry]);
    else bucket.push(entry);
  }
  const of = (element: string): readonly Entry[] => byElement.get(element) ?? [];

  /** Je Zielelement: Nummer → Stelle der ersten Definition. */
  const targets = new Map<Target, Map<string, number>>();
  for (const [target, field] of Object.entries(IDENTIFYING_FIELD) as [Target, string][]) {
    const positions = new Map<string, number>();
    for (const entry of of(target)) {
      const id = normalize(valueOf(entry, field));
      if (id !== '' && !positions.has(id)) positions.set(id, entry.index);
    }
    targets.set(target, positions);
  }

  const diagnostics = [
    ...checkUniqueKeys(of),
    ...checkReferences(of, targets),
    ...checkQualification(of),
    ...checkRelayMembers(of, targets),
    ...checkStartTypes(of),
    ...checkRelayPositions(of),
    ...checkRelayAgeGroups(of),
    ...checkPlausibility(of),
  ];

  // In der Reihenfolge der Datei, nicht in der der Regeln.
  return diagnostics.sort(
    (a, b) => Number(a.data?.['recordIndex']) - Number(b.data?.['recordIndex']),
  );
}

type Lookup = (element: string) => readonly Entry[];

/** Setzt einen Schlüssel zusammen; `null`, sobald ein Teil fehlt. */
function keyOf(entry: Entry, fields: readonly string[]): string | null {
  const parts = fields.map((field) => normalize(valueOf(entry, field)));
  return parts.includes('') ? null : parts.join(';');
}

function checkUniqueKeys(of: Lookup): Diagnostic[] {
  const diagnostics: Diagnostic[] = [];

  for (const { element, fields, code } of UNIQUE_KEYS) {
    const seen = new Map<string, number>();

    for (const entry of of(element)) {
      const key = keyOf(entry, fields);
      if (key === null) continue;

      const first = seen.get(key);
      if (first === undefined) {
        seen.set(key, entry.index);
        continue;
      }

      const named = fields.map((f) => `${f} ${valueOf(entry, f)}`).join(', ');
      diagnostics.push(
        finding(code, entry, `Duplicate ${element}: ${named}`, {
          fields,
          firstRecordIndex: first,
        }),
      );
    }
  }

  return diagnostics;
}

function checkReferences(
  of: Lookup,
  targets: ReadonlyMap<Target, ReadonlyMap<string, number>>,
): Diagnostic[] {
  const diagnostics: Diagnostic[] = [];

  for (const { element, field, target } of REFERENCES) {
    for (const entry of of(element)) {
      const value = valueOf(entry, field);
      if (value === '') continue;

      const position = targets.get(target)?.get(normalize(value));
      const data = { field, value, target };

      if (position === undefined) {
        diagnostics.push(
          finding(
            'dangling-reference',
            entry,
            `${element} refers to unknown ${target} ${value}`,
            data,
          ),
        );
      } else if (position > entry.index) {
        // dsv8.md:331 ff. — Elemente, die sich auf andere beziehen, stehen nach
        // dem Element, auf das sie sich beziehen.
        diagnostics.push(
          finding(
            'element-order-violation',
            entry,
            `${element} must follow the ${target} ${value} it refers to`,
            data,
          ),
        );
      }
    }
  }

  return diagnostics;
}

function checkQualification(of: Lookup): Diagnostic[] {
  const diagnostics: Diagnostic[] = [];
  const wettkaempfe = of('WETTKAMPF');

  for (const entry of wettkaempfe) {
    const nummer = valueOf(entry, 'qualifikationswettkampfnr');
    const art = valueOf(entry, 'qualifikationswettkampfart');
    if (nummer === '') continue;

    const found = wettkaempfe.some(
      (w) =>
        normalize(valueOf(w, 'wettkampfnr')) === normalize(nummer) &&
        (art === '' || valueOf(w, 'wettkampfart') === art),
    );
    if (found) continue;

    diagnostics.push(
      finding(
        'dangling-reference',
        entry,
        `WETTKAMPF refers to unknown qualifying WETTKAMPF ${nummer} ${art}`.trimEnd(),
        { field: 'qualifikationswettkampfnr', value: nummer, target: 'WETTKAMPF' },
      ),
    );
  }

  return diagnostics;
}

/** Eine Aufstellung ohne den Start ihrer Staffel meldet niemanden. */
function checkRelayMembers(
  of: Lookup,
  targets: ReadonlyMap<Target, ReadonlyMap<string, number>>,
): Diagnostic[] {
  const fields = ['veranstaltungsIdStaffel', 'wettkampfnummer'];
  const starts = new Set(of('STARTST').map((entry) => keyOf(entry, fields)));
  const diagnostics: Diagnostic[] = [];

  for (const entry of of('STAFFELPERSON')) {
    const key = keyOf(entry, fields);
    if (key === null || starts.has(key)) continue;

    const staffel = valueOf(entry, 'veranstaltungsIdStaffel');
    const nummer = valueOf(entry, 'wettkampfnummer');
    // Fehlt schon die Staffel oder der Wettkampf, ist das bereits gemeldet.
    if (targets.get('STMELDUNG')?.has(normalize(staffel)) !== true) continue;
    if (targets.get('WETTKAMPF')?.has(normalize(nummer)) !== true) continue;

    diagnostics.push(
      finding(
        'dangling-reference',
        entry,
        `STAFFELPERSON names relay ${staffel} in WETTKAMPF ${nummer}, but there is no such STARTST`,
        { field: 'wettkampfnummer', value: nummer, target: 'STARTST' },
      ),
    );
  }

  return diagnostics;
}

/** Je Wettkampfnummer die Angaben zu `anzahlStarter`; ohne Angabe `NaN`. */
function startersByNumber(of: Lookup): Map<string, number[]> {
  const starters = new Map<string, number[]>();
  for (const entry of of('WETTKAMPF')) {
    const nummer = normalize(valueOf(entry, 'wettkampfnr'));
    const raw = valueOf(entry, 'anzahlStarter');
    const anzahl = /^\d+$/.test(raw) ? Number(raw) : Number.NaN;
    starters.set(nummer, [...(starters.get(nummer) ?? []), anzahl]);
  }
  return starters;
}

/**
 * Einzelstarts gehören auf Einzelwettkämpfe, Staffelstarts auf Staffeln.
 *
 * Ist `anzahlStarter` leer, hängt der Unterlassungswert davon ab, ob der
 * Wettkampf eine Staffel ist — und genau das steht dann nirgends. Ein einzelner
 * Start gibt dann keinen Anlass zu einem Befund. Beides zugleich ist aber immer
 * falsch: Die Starts nennen nur die Nummer, und unter einer Nummer wird entweder
 * einzeln oder in Staffeln geschwommen. Führen mehrere Wettkämpfe dieselbe
 * Nummer, genügt für sich genommen einer, der passt.
 */
function checkStartTypes(of: Lookup): Diagnostic[] {
  const starters = startersByNumber(of);
  /** Nummern, zu denen schon ein Befund vorliegt. */
  const reported = new Set<string>();
  const diagnostics: Diagnostic[] = [];
  const check = (
    element: string,
    contradicts: (anzahl: number) => boolean,
    description: string,
  ): void => {
    for (const entry of of(element)) {
      const nummer = valueOf(entry, 'wettkampfnummer');
      const anzahlen = starters.get(normalize(nummer));
      if (anzahlen === undefined || !anzahlen.every(contradicts)) continue;

      reported.add(normalize(nummer));
      diagnostics.push(
        finding(
          'start-type-mismatch',
          entry,
          `${element} enters WETTKAMPF ${nummer}, which is ${description}`,
          { field: 'wettkampfnummer', value: nummer, anzahlStarter: anzahlen[0] },
        ),
      );
    }
  };

  check('STARTPN', (anzahl) => anzahl > 1, 'a relay event');
  check('STARTST', (anzahl) => anzahl === 1, 'an individual event');

  const individual = new Set(of('STARTPN').map((s) => normalize(valueOf(s, 'wettkampfnummer'))));
  for (const entry of of('STARTST')) {
    const value = valueOf(entry, 'wettkampfnummer');
    const nummer = normalize(value);
    if (!starters.has(nummer) || !individual.has(nummer) || reported.has(nummer)) continue;

    diagnostics.push(
      finding(
        'start-type-mismatch',
        entry,
        `WETTKAMPF ${value} is entered both individually and as a relay`,
        { field: 'wettkampfnummer', value },
      ),
    );
  }

  return diagnostics;
}

/**
 * Plätze in einer Staffel beginnen bei 1 und enden bei der Zahl der Starter,
 * soweit sie angegeben ist.
 */
function checkRelayPositions(of: Lookup): Diagnostic[] {
  const starters = startersByNumber(of);
  const diagnostics: Diagnostic[] = [];

  for (const entry of of('STAFFELPERSON')) {
    const value = valueOf(entry, 'startnummer');
    if (!/^\d+$/.test(value)) continue;

    // Bei mehreren Wettkämpfen gleicher Nummer zählt der grösste Wert; fehlt er
    // bei einem, ist die Obergrenze offen. Eine 1 heisst Einzelwettkampf — dort
    // ist schon der Staffelstart beanstandet.
    const max = Math.max(...(starters.get(normalize(valueOf(entry, 'wettkampfnummer'))) ?? []));
    const position = Number(value);
    if (position >= 1 && !(max > 1 && position > max)) continue;

    diagnostics.push(
      finding(
        'invalid-value',
        entry,
        `STAFFELPERSON.startnummer: ${value} is not a position of a relay${max > 1 ? ` of ${String(max)}` : ''}`,
        { field: 'startnummer', value },
      ),
    );
  }

  return diagnostics;
}

const isJahrgang = (value: string): boolean => /^\d{4}$/.test(value);
/** Mindestgesamtalter einer Masters-Staffel, etwa `100+`. */
const isMasters = (value: string): boolean => /^\d{2,3}\+$/.test(value);
const isBuchstabe = (value: string): boolean => /^[ABCDEJ]$/.test(value);

/**
 * Die Wertungsklasse einer Staffel (dsv8.md:287-296, 2426-2470).
 *
 * `0` passt zu beiden Typen: unten „offene Klasse", oben „und jünger". Alle 28
 * echten Staffelmeldungen haben die Form `JG;2010;0`. Ein leeres Maximum
 * bedeutet „wie das Minimum" und ist nie falsch.
 *
 * Dass Masters-Staffeln ein Pluszeichen tragen, sagt die Spezifikation, und so
 * halten es alle Ausschreibungen echter Masters-Staffeln.
 */
function checkRelayAgeGroups(of: Lookup): Diagnostic[] {
  const diagnostics: Diagnostic[] = [];

  for (const entry of of('STMELDUNG')) {
    const typ = valueOf(entry, 'wertungsklasseTyp');
    if (typ !== 'JG' && typ !== 'AK') continue;

    const minimum = valueOf(entry, 'mindestJgAk');
    const maximum = valueOf(entry, 'maximalJgAk');
    const report = (field: string, value: string, expected: string): void => {
      diagnostics.push(
        finding(
          'invalid-value',
          entry,
          `STMELDUNG.${field}: "${value}" does not fit, expected ${expected}`,
          { field, value, wertungsklasseTyp: typ },
        ),
      );
    };

    const fits = (value: string): boolean =>
      value === '' ||
      value === '0' ||
      (typ === 'JG' ? isJahrgang(value) : isMasters(value) || isBuchstabe(value));
    const expected =
      typ === 'JG' ? 'a four-digit year or 0' : 'A to E, J, a total age like 100+, or 0';

    const wrong = (
      [
        ['mindestJgAk', minimum],
        ['maximalJgAk', maximum],
      ] as const
    ).filter(([, value]) => !fits(value));
    for (const [field, value] of wrong) report(field, value, expected);
    if (wrong.length > 0 || minimum === '' || maximum === '') continue;

    if (isMasters(minimum) || isMasters(maximum)) {
      if (minimum !== maximum) {
        report('maximalJgAk', maximum, `the same value as mindestJgAk (${minimum}) for masters`);
      }
      continue;
    }

    // Das Minimum ist der kleinste Jahrgang oder die grösste, also älteste
    // Altersklasse; A ist älter als E. Wo J einzuordnen ist, sagt die
    // Spezifikation nicht. Eine 0 hat keine Rangfolge.
    const comparable = minimum !== '0' && maximum !== '0' && minimum !== 'J' && maximum !== 'J';
    if (comparable && minimum > maximum) {
      report('maximalJgAk', maximum, `not to come before mindestJgAk (${minimum})`);
    }
  }

  return diagnostics;
}

function checkPlausibility(of: Lookup): Diagnostic[] {
  const diagnostics: Diagnostic[] = [];

  const check = ({ element, field, test, expected }: Plausibility): void => {
    for (const entry of of(element)) {
      const value = valueOf(entry, field);
      if (value === '' || test(value)) continue;

      diagnostics.push(
        finding(
          'invalid-value',
          entry,
          `${element}.${field}: "${value}" is implausible, expected ${expected}`,
          { field, value },
        ),
      );
    }
  };

  for (const plausibility of PLAUSIBILITIES) check(plausibility);

  // Niemand startet vor seiner Geburt. Ohne lesbares Datum bleibt die
  // Obergrenze offen; das fehlende Datum meldet bereits das Schema.
  const years = of('ABSCHNITT').map((a) => decodeDatum(valueOf(a, 'abschnittsdatum'))?.year ?? 0);
  const eventYear = Math.max(0, ...years);
  const latest = eventYear === 0 ? 9999 : eventYear;

  check({
    element: 'PNMELDUNG',
    field: 'jahrgang',
    test: (value) =>
      /^\d{4}$/.test(value) && Number(value) >= EARLIEST_JAHRGANG && Number(value) <= latest,
    expected: `a four-digit year between ${String(EARLIEST_JAHRGANG)} and ${String(latest)}`,
  });

  return diagnostics;
}
