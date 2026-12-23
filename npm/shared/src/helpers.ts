import type { Wettkampfart } from '../generated/codes.js';
import type {
  Ergebnisliste,
  Kennzahl,
  Loss,
  Vereinsmeldeliste,
  Wertung,
  Wertungsklasse,
  Wettkampfdefinitionsliste,
  WettkampfKey,
} from '../generated/types.js';
import type { Language } from './api.js';
import { shorten } from './errors.js';
import type { Diagnostic } from './errors.js';
import type { Input } from './input.js';
import type { Zeit } from './values.js';

/** Die Endzeit eines Starts, sofern das Ergebnis zählt. */
export function gueltigeZeit(
  start: Ergebnisliste.Start | Ergebnisliste.Staffelstart,
): Zeit | undefined {
  return start.nichtwertung === undefined ? start.endzeit : undefined;
}

/**
 * Ob der Jahrgang in die Klasse fällt. Die offene Klasse nimmt alle.
 *
 * `undefined`, wenn sich das nicht entscheiden lässt: Welche Jahrgänge eine Altersklasse
 * umfasst, sagt die Datei nicht. Vertauschte Grenzen zählen wie richtig geordnete.
 */
export function umfasst(klasse: Wertungsklasse, jahrgang: number): boolean | undefined {
  if (klasse.typ === 'offen') return true;
  if (klasse.typ !== 'jahrgang') return undefined;
  const { von, bis } = klasse;
  if (von !== undefined && bis !== undefined) {
    return jahrgang >= Math.min(von, bis) && jahrgang <= Math.max(von, bis);
  }
  return jahrgang >= (von ?? -Infinity) && jahrgang <= (bis ?? Infinity);
}

/** Nachschlagen in einer Ergebnisliste. */
export interface ErgebnisIndex {
  /** Der Wettkampf zu Nummer und Art. */
  wettkampf(key: WettkampfKey): Ergebnisliste.Wettkampf | undefined;
  /** Die Wertung zu ihrer Kennung. */
  wertung(id: number): Wertung | undefined;
  /** Die Person zu ihrer Kennung. */
  person(id: number): Ergebnisliste.Person | undefined;
  /** Alle Einzelstarts eines Wettkampfs. */
  starts(
    key: WettkampfKey,
  ): readonly { person: Ergebnisliste.Person; start: Ergebnisliste.Start }[];
  /** Alle Staffelstarts eines Wettkampfs. */
  staffeln(
    key: WettkampfKey,
  ): readonly { staffel: Ergebnisliste.Staffel; start: Ergebnisliste.Staffelstart }[];
}

/** Nachschlagen in einer Ausschreibung. */
export interface DefinitionsIndex {
  /** Der Wettkampf zu Nummer und Art. */
  wettkampf(key: WettkampfKey): Wettkampfdefinitionsliste.Wettkampf | undefined;
  /** Die Wertung zu ihrer Kennung, mit ihrem Wettkampf. */
  wertung(
    id: number,
  ): { wettkampf: Wettkampfdefinitionsliste.Wettkampf; wertung: Wertung } | undefined;
  /** Der Abschnitt zu seiner Nummer. */
  abschnitt(nummer: number): Wettkampfdefinitionsliste.Abschnitt | undefined;
  /** Alle Wettkämpfe eines Abschnitts in ihrer Reihenfolge. */
  wettkaempfe(abschnitt: number): readonly Wettkampfdefinitionsliste.Wettkampf[];
}

/** Nachschlagen in einer Vereinsmeldeliste. */
export interface MeldungIndex {
  /**
   * Der Wettkampf, den ein Start mit dieser Nummer meint: Tragen ein Vorlauf und sein Finale
   * dieselbe Nummer, ist es der Vorlauf.
   */
  wettkampf(nummer: number): Vereinsmeldeliste.Wettkampf | undefined;
  /** Die Person zu ihrer Kennung. */
  person(id: number): Vereinsmeldeliste.Person | undefined;
  /** Die Trainerin oder der Trainer zur Nummer. */
  trainer(nummer: number): Vereinsmeldeliste.Trainer | undefined;
  /** Alle Einzelstarts eines Wettkampfs. */
  starts(
    wettkampf: number,
  ): readonly { person: Vereinsmeldeliste.Person; start: Vereinsmeldeliste.Start }[];
  /** Alle Staffelstarts eines Wettkampfs. */
  staffeln(
    wettkampf: number,
  ): readonly { staffel: Vereinsmeldeliste.Staffel; start: Vereinsmeldeliste.Staffelstart }[];
}

const id = ({ nummer, art }: WettkampfKey): string => `${String(nummer)}/${art}`;

function first<K, V>(map: Map<K, V>, key: K, value: V): void {
  if (!map.has(key)) map.set(key, value);
}

function append<K, V>(map: Map<K, V[]>, key: K, value: V): void {
  const list = map.get(key);
  if (list === undefined) map.set(key, [value]);
  else list.push(value);
}

/** Baut ein Verzeichnis zum Nachschlagen. Bei doppelter Kennung gilt der erste Eintrag. */
export function index(liste: Ergebnisliste): ErgebnisIndex;
export function index(liste: Vereinsmeldeliste): MeldungIndex;
export function index(liste: Wettkampfdefinitionsliste): DefinitionsIndex;
export function index(
  liste: Ergebnisliste | Vereinsmeldeliste | Wettkampfdefinitionsliste,
): ErgebnisIndex | MeldungIndex | DefinitionsIndex {
  switch (liste.listenart) {
    case 'Wettkampfdefinitionsliste':
      return definitionsIndex(liste);
    case 'Vereinsmeldeliste':
      return meldungIndex(liste);
    default:
      return ergebnisIndex(liste);
  }
}

function definitionsIndex(liste: Wettkampfdefinitionsliste): DefinitionsIndex {
  const wettkaempfe = new Map<string, Wettkampfdefinitionsliste.Wettkampf>();
  const jeAbschnitt = new Map<number, Wettkampfdefinitionsliste.Wettkampf[]>();
  const abschnitte = new Map<number, Wettkampfdefinitionsliste.Abschnitt>();
  const wertungen = new Map<
    number,
    { wettkampf: Wettkampfdefinitionsliste.Wettkampf; wertung: Wertung }
  >();
  for (const abschnitt of liste.abschnitte) first(abschnitte, abschnitt.nummer, abschnitt);
  for (const wettkampf of liste.wettkaempfe) {
    first(wettkaempfe, id(wettkampf), wettkampf);
    append(jeAbschnitt, wettkampf.abschnitt, wettkampf);
    for (const wertung of wettkampf.wertungen) first(wertungen, wertung.id, { wettkampf, wertung });
  }
  return {
    wettkampf: (key) => wettkaempfe.get(id(key)),
    wertung: (key) => wertungen.get(key),
    abschnitt: (nummer) => abschnitte.get(nummer),
    wettkaempfe: (abschnitt) => jeAbschnitt.get(abschnitt) ?? [],
  };
}

function meldungIndex(liste: Vereinsmeldeliste): MeldungIndex {
  const wettkaempfe = new Map<number, Vereinsmeldeliste.Wettkampf>();
  const personen = new Map<number, Vereinsmeldeliste.Person>();
  const trainer = new Map<number, Vereinsmeldeliste.Trainer>();
  const starts = new Map<
    number,
    { person: Vereinsmeldeliste.Person; start: Vereinsmeldeliste.Start }[]
  >();
  const staffeln = new Map<
    number,
    { staffel: Vereinsmeldeliste.Staffel; start: Vereinsmeldeliste.Staffelstart }[]
  >();

  const accepts = ({ art }: Vereinsmeldeliste.Wettkampf): boolean =>
    art === 'vorlauf' || art === 'entscheidung';
  // Zuerst die Wettkämpfe, die eine Meldung meinen kann.
  for (const wettkampf of [
    ...liste.wettkaempfe.filter(accepts),
    ...liste.wettkaempfe.filter((wettkampf) => !accepts(wettkampf)),
  ]) {
    first(wettkaempfe, wettkampf.nummer, wettkampf);
  }
  for (const person of liste.trainer) first(trainer, person.nummer, person);
  for (const person of liste.personen) {
    first(personen, person.id, person);
    for (const start of person.starts) append(starts, start.wettkampf, { person, start });
  }
  for (const staffel of liste.staffeln) {
    for (const start of staffel.starts) append(staffeln, start.wettkampf, { staffel, start });
  }

  return {
    wettkampf: (nummer) => wettkaempfe.get(nummer),
    person: (id) => personen.get(id),
    trainer: (nummer) => trainer.get(nummer),
    starts: (nummer) => starts.get(nummer) ?? [],
    staffeln: (nummer) => staffeln.get(nummer) ?? [],
  };
}

function ergebnisIndex(liste: Ergebnisliste): ErgebnisIndex {
  const wettkaempfe = new Map<string, Ergebnisliste.Wettkampf>();
  const wertungen = new Map<number, Wertung>();
  const personen = new Map<number, Ergebnisliste.Person>();
  const starts = new Map<string, { person: Ergebnisliste.Person; start: Ergebnisliste.Start }[]>();
  const staffeln = new Map<
    string,
    { staffel: Ergebnisliste.Staffel; start: Ergebnisliste.Staffelstart }[]
  >();

  for (const wettkampf of liste.wettkaempfe) {
    first(wettkaempfe, id(wettkampf), wettkampf);
    for (const wertung of wettkampf.wertungen) first(wertungen, wertung.id, wertung);
  }
  for (const person of liste.personen) {
    first(personen, person.id, person);
    for (const start of person.starts) append(starts, id(start.wettkampf), { person, start });
  }
  for (const staffel of liste.staffeln) {
    for (const start of staffel.starts) append(staffeln, id(start.wettkampf), { staffel, start });
  }

  return {
    wettkampf: (key) => wettkaempfe.get(id(key)),
    wertung: (key) => wertungen.get(key),
    person: (key) => personen.get(key),
    starts: (key) => starts.get(id(key)) ?? [],
    staffeln: (key) => staffeln.get(id(key)) ?? [],
  };
}

/**
 * Eine leere Meldung zu dieser Ausschreibung, mit Veranstaltung, Abschnitten und allen
 * Wettkämpfen, zu denen man meldet: Vorläufen und Entscheidungen.
 *
 * Ein Wettkampf mit unbekannter Art kommt mit, und `write` nennt ihn, bis die Art feststeht.
 *
 * War beim Lesen der Ausschreibung davon etwas verloren gegangen, steht es auch in den `losses`
 * der Meldung, und `write` lehnt sie ab. Was nur ein Finale oder einen anderen Lauf betrifft, zu
 * dem niemand meldet, zählt nicht dazu.
 */
export function neueMeldung(
  ausschreibung: Wettkampfdefinitionsliste,
  angaben: Input<Pick<Vereinsmeldeliste, 'erzeuger' | 'verein' | 'ansprechpartner'>>,
): Vereinsmeldeliste {
  const { erzeuger, verein, ansprechpartner } = angaben;
  const meldung: Input<Vereinsmeldeliste> = {
    listenart: 'Vereinsmeldeliste',
    erzeuger,
    veranstaltung: { ...ausschreibung.veranstaltung },
    abschnitte: ausschreibung.abschnitte.map(
      ({ einlass: _einlass, kampfrichtersitzung: _sitzung, ...abschnitt }) => abschnitt,
    ),
    wettkaempfe: ausschreibung.wettkaempfe
      .filter(({ art }) => nimmtMeldungen(art))
      .map(
        ({
          bestenliste: _bestenliste,
          wertungen: _wertungen,
          pflichtzeiten: _pflichtzeiten,
          // Der Veranstalter hat ihn selbst geschrieben.
          kommentar: _kommentar,
          qualifikation,
          ...wettkampf
        }) => ({
          ...wettkampf,
          strecke: { ...wettkampf.strecke },
          // Auf einen Zwischenlauf ließe sich hier nicht verweisen.
          ...(qualifikation !== undefined && nimmtMeldungen(qualifikation.art)
            ? { qualifikation: { ...qualifikation } }
            : {}),
        }),
      ),
    verein,
    ansprechpartner,
    kampfrichter: [],
    trainer: [],
    personen: [],
    staffeln: [],
    losses: moved(ausschreibung.losses.filter(betrifftMeldung), {
      wettkaempfe: ausschreibung.wettkaempfe.map(({ art }) => nimmtMeldungen(art)),
    }),
  };
  return meldung as Vereinsmeldeliste;
}

/** Läufe, zu denen niemand meldet. Eine unbekannte Art gehört nicht dazu: Das ist offen. */
const OHNE_MELDUNG: readonly (string | undefined)[] = [
  'zwischenlauf',
  'finale',
  'ausschwimmen',
  'nachschwimmen',
] satisfies Wettkampfart[];

const nimmtMeldungen = (art: Wettkampfart | undefined): boolean => !OHNE_MELDUNG.includes(art);

/**
 * Rechnet die Pfade der Verluste auf ein Modell um, das nur einen Teil der Einträge übernimmt.
 * `kept` sagt je Liste, welche. Was nur einen fehlenden Eintrag betrifft, entfällt.
 */
function moved(
  losses: readonly Loss[],
  kept: Readonly<Record<string, readonly boolean[]>>,
): Loss[] {
  return losses.flatMap(({ path, ...loss }) => {
    const [, list = '', index = '', rest = ''] = /^(\w+)\[(\d+)\](.*)$/s.exec(path ?? '') ?? [];
    const entries = kept[list];
    if (path === undefined || entries === undefined) return [{ ...loss, ...(path && { path }) }];
    const position = Number(index);
    if (entries[position] === true) {
      const before = entries.slice(0, position).filter(Boolean).length;
      return [{ ...loss, path: `${list}[${String(before)}]${rest}` }];
    }
    // Zu welchem Verein der Eintrag gehört, ist gerade die verlorene Angabe.
    const unclear = entries[position] === undefined || /\.(verein|kennzahl)/.test(rest);
    return unclear ? [loss] : [];
  });
}

/** Ob ein Verlust in einem Teil liegt, den eine Meldung übernimmt. */
function betrifftMeldung({ element, field, further, path, value }: Loss): boolean {
  if (element === 'WETTKAMPF' && field === undefined && path === undefined) {
    // Eine ganze Zeile hat keinen Platz im Modell; ihre Art steht im Rohtext.
    const code = value.slice(value.indexOf(':') + 1).split(';')[1];
    return !['Z', 'F', 'A', 'N'].includes(code?.trim().toUpperCase() ?? '');
  }
  if (['VERANSTALTUNG', 'ABSCHNITT', 'WETTKAMPF'].includes(element)) {
    return !['einlass', 'kampfrichtersitzung', 'zuordnungBestenliste'].includes(field ?? '');
  }
  // Der Sammeleintrag sagt nicht, was alles fehlt.
  return further !== undefined;
}

/**
 * Die Vereinsergebnisliste eines Vereins: seine Personen und Staffeln mit allen Starts, dazu
 * Abschnitte, Kampfgericht, Wettkämpfe und Wertungen vollständig. `undefined`, wenn kein Verein
 * der Liste diese Kennzahl hat.
 *
 * - Es zählt der Verein, den die Datei beim Ergebnis nennt, nach seiner Kennzahl. Fehlt sie dort,
 *   zählt der Name.
 * - Eine Startgemeinschaft ist ein eigener Verein mit eigener Kennzahl. Ihre Starts gehören nur
 *   ihr, nicht den Vereinen dahinter: Welche das sind, steht nicht in der Datei.
 * - Eine Staffel bekommt die Klasse ihrer Wertungen, wenn alle dieselbe haben. Sonst fehlt
 *   `klasse`, und `write` verlangt sie.
 * - Tragen mehrere Staffeln dieselbe Kennung, was nur im Protokoll geht, bekommen die späteren
 *   eine freie.
 *
 * `losses` kommen mit, außer sie betreffen erkennbar nur einen anderen Verein.
 *
 * **Teilen sich mehrere Vereine eine Kennzahl**, was in echten Protokollen vorkommt, wählt `name`
 * einen davon, so geschrieben wie unter `vereine`. Ohne `name` kommen alle zusammen, mit der
 * Warnung `ambiguous-reference`. Ein Ergebnis, dessen Vereinsname zu keinem von ihnen passt, fehlt
 * in der Auswahl nach Namen, mit der Warnung `unknown-verein`.
 */
export function fuerVerein(
  liste: Ergebnisliste,
  kennzahl: Kennzahl,
  options: { name?: string; language?: Language } = {},
): Vereinsauszug | undefined {
  const { name, language = 'en' } = options;
  // „0“ heißt „keine Kennzahl“ und bezeichnet niemanden.
  if (/^0+$/.test(kennzahl)) return undefined;
  const gleiche = liste.vereine.filter((eintrag) => eintrag.kennzahl === kennzahl);
  const verein = gleiche.find((eintrag) => name === undefined || eintrag.name === name);
  if (verein === undefined) return undefined;
  // Die Vereinsliste nennt den Verein nur einmal; eine abweichende Schreibweise am Ergebnis hat
  // dort keinen Platz.
  const bezug = { name: verein.name, kennzahl };
  const geteilt = gleiche.some((eintrag) => eintrag.name !== verein.name);
  const gehoertDazu = (eintrag: { verein: Ergebnisliste.Vereinsbezug }): boolean => {
    const ohneNummer = (eintrag.verein.kennzahl ?? '0') === '0';
    const nachNamen = ohneNummer || (geteilt && name !== undefined);
    return (
      (ohneNummer || eintrag.verein.kennzahl === kennzahl) &&
      (!nachNamen || eintrag.verein.name === verein.name)
    );
  };

  const klassen = new Map<number, Wertungsklasse>();
  for (const { wertungen } of liste.wettkaempfe) {
    for (const wertung of wertungen) first(klassen, wertung.id, wertung.klasse);
  }
  const staffeln = liste.staffeln.filter(gehoertDazu);
  const used = new Set(staffeln.map(({ id }) => id));
  const seen = new Set<number>();
  let free = 1;
  const eigeneKennung = (id: number): number => {
    if (!seen.has(id)) {
      seen.add(id);
      return id;
    }
    while (used.has(free)) free++;
    used.add(free);
    return free;
  };

  const auszug: Ergebnisliste = {
    ...liste,
    listenart: 'Vereinsergebnisliste',
    vereine: [verein],
    personen: liste.personen
      .filter(gehoertDazu)
      .map((person) => ({ ...person, verein: { ...bezug } })),
    staffeln: staffeln.map((staffel) => {
      const klasse = staffel.klasse ?? klasseDerStarts(staffel, klassen);
      return {
        ...staffel,
        id: eigeneKennung(staffel.id),
        verein: { ...bezug },
        ...(klasse === undefined ? {} : { klasse }),
      };
    }),
    losses: moved(liste.losses, {
      vereine: liste.vereine.map((eintrag) => eintrag === verein),
      personen: liste.personen.map(gehoertDazu),
      staffeln: liste.staffeln.map(gehoertDazu),
    }),
  };
  const diagnostics = geteilt
    ? geteilteKennzahl(liste, kennzahl, name !== undefined, language)
    : [];
  return { liste: auszug, diagnostics };
}

/** Was `fuerVerein` liefert. */
export interface Vereinsauszug {
  /** Die Vereinsergebnisliste. */
  liste: Ergebnisliste;
  /** Warnungen, wenn sich mehrere Vereine die Kennzahl teilen. */
  diagnostics: Diagnostic[];
}

/** Was bei einer Kennzahl unklar bleibt, die mehrere Vereine tragen. */
function geteilteKennzahl(
  liste: Ergebnisliste,
  kennzahl: Kennzahl,
  nachNamen: boolean,
  language: Language,
): Diagnostic[] {
  const namen = new Set<string>();
  let zweiter = 0;
  for (const [i, verein] of liste.vereine.entries()) {
    if (verein.kennzahl !== kennzahl || namen.has(verein.name)) continue;
    namen.add(verein.name);
    if (namen.size === 2) zweiter = i;
  }
  const german = language === 'de';
  const warning = { severity: 'warning', dataLost: false } as const;
  if (!nachNamen) {
    const path = `vereine[${String(zweiter)}].kennzahl`;
    const expected = [...namen].join(' | ');
    const message = german
      ? `${path}: VEREIN, Vereinskennzahl: „${kennzahl}“ ist mehrfach vergeben, erwartet: ${expected}.`
      : `${path}: VEREIN.vereinskennzahl: "${kennzahl}" is used more than once, expected ${expected}.`;
    const place = { path, element: 'VEREIN', field: 'vereinskennzahl' };
    return [
      { ...warning, code: 'ambiguous-reference', message, ...place, value: kennzahl, expected },
    ];
  }
  const found: Diagnostic[] = [];
  const check = (list: string, element: string, eintraege: readonly MitVerein[]): void => {
    for (const [i, { verein }] of eintraege.entries()) {
      // Jede Schreibweise einmal.
      if (verein.kennzahl !== kennzahl || namen.has(verein.name)) continue;
      namen.add(verein.name);
      const path = `${list}[${String(i)}].verein.name`;
      const value = verein.name.length > 200 ? `${verein.name.slice(0, 199)}…` : verein.name;
      const message = german
        ? `${path}: ${element}, Verein: Der Verein „${shorten(value)}“ steht nicht in der Liste der Vereine.`
        : `${path}: ${element}.verein: club "${shorten(value)}" is not in the list of clubs.`;
      const place = { path, element, field: 'verein' };
      found.push({ ...warning, code: 'unknown-verein', message, ...place, value });
    }
  };
  check('personen', 'PNERGEBNIS', liste.personen);
  check('staffeln', 'STERGEBNIS', liste.staffeln);
  return found;
}

interface MitVerein {
  verein: Ergebnisliste.Vereinsbezug;
}

/** Die Klasse, in der eine Staffel überall gewertet wurde. */
function klasseDerStarts(
  { starts }: Ergebnisliste.Staffel,
  klassen: ReadonlyMap<number, Wertungsklasse>,
): Wertungsklasse | undefined {
  const found = starts.flatMap(({ platzierungen }) =>
    platzierungen.map(({ wertung }) => klassen.get(wertung)),
  );
  // Dieselbe Klasse hat dieselben Felder in derselben Reihenfolge.
  const texts = new Set(found.map((klasse) => JSON.stringify(klasse)));
  return texts.size === 1 ? found[0] : undefined;
}
