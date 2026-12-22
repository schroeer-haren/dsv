import type {
  Ergebnisliste,
  Vereinsmeldeliste,
  Wertung,
  Wertungsklasse,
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

function first<K, V>(map: Map<K, V>, key: K, value: V): void {
  if (!map.has(key)) map.set(key, value);
}

function append<K, V>(map: Map<K, V[]>, key: K, value: V): void {
  const list = map.get(key);
  if (list === undefined) map.set(key, [value]);
  else list.push(value);
}

/** Baut ein Verzeichnis zum Nachschlagen. Bei doppelter Kennung gilt der erste Eintrag. */
export function index(liste: Vereinsmeldeliste): MeldungIndex;
export function index(liste: Ergebnisliste): ErgebnisIndex;
export function index(liste: Vereinsmeldeliste | Ergebnisliste): MeldungIndex | ErgebnisIndex {
  return liste.listenart === 'Vereinsmeldeliste' ? meldungIndex(liste) : ergebnisIndex(liste);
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
  const id = ({ nummer, art }: WettkampfKey): string => `${String(nummer)}/${art}`;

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
