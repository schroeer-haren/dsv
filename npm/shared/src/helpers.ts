import type {
  Ergebnisliste,
  Wertung,
  Wertungsklasse,
  Wettkampfdefinitionsliste,
  WettkampfKey,
} from '../generated/types.js';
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
export function index(liste: Wettkampfdefinitionsliste): DefinitionsIndex;
export function index(
  liste: Ergebnisliste | Wettkampfdefinitionsliste,
): ErgebnisIndex | DefinitionsIndex {
  return liste.listenart === 'Wettkampfdefinitionsliste'
    ? definitionsIndex(liste)
    : ergebnisIndex(liste);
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
