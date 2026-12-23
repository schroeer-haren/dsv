import type {
  Betrag as BetragWert,
  Datum as DatumWert,
  Strecke as StreckeWert,
  Uhrzeit as UhrzeitWert,
  Wertungsklasse as WertungsklasseWert,
  Zeit as ZeitWert,
} from '../generated/types.js';
import { DsvError, shorten } from './errors.js';

// Dieselben Regeln wie in `crates/dsv/src/value`. Beide Seiten prüft dieselbe Tabelle,
// `crates/dsv/tests/werte.json`.

const pad = (value: number): string => String(value).padStart(2, '0');

/** Wie `pattern.exec`, aber ohne aus `undefined` oder einer Liste erst einen Text zu machen. */
function match(text: string, pattern: RegExp, expected: string): RegExpExecArray {
  const found = typeof text === 'string' ? pattern.exec(text) : null;
  if (found === null) {
    throw new DsvError('invalid-input', `"${shorten(String(text))}" is not ${expected}`);
  }
  return found;
}

function wholeNumber(value: number, max: number): number {
  if (!Number.isInteger(value) || value < 0 || value > max) {
    const expected = `a whole number from 0 to ${String(max)}`;
    throw new DsvError('invalid-input', `${String(value)} is not ${expected}`);
  }
  return value;
}

/** Schwimmzeit in Hundertstelsekunden. Vergleichen und Abziehen gehen direkt. */
export type Zeit = ZeitWert;

/** `99:59:59,99`: Das Format hat zwei Stellen für die Stunden. */
const MAX_ZEIT = 35_999_999;
const ZEIT = /^\s*(?:(?:(\d{1,2}):)?([0-5]?\d):)?([0-5]?\d)[,.](\d{2})\s*$/;

/** Schwimmzeiten lesen und anzeigen. Ungültiges ergibt einen `DsvError`. */
export const Zeit = {
  /** Liest `1:02,45`, `32,10` oder `00:01:02,45`. */
  parse(text: string): Zeit {
    const found = match(text, ZEIT, 'a time such as 1:02,45');
    const [, hours = '0', minutes = '0', seconds = '0', hundredths = '0'] = found;
    const total = (Number(hours) * 60 + Number(minutes)) * 60 + Number(seconds);
    return Zeit.fromHundredths(total * 100 + Number(hundredths));
  },
  /** Macht aus einer Zahl eine Zeit. */
  fromHundredths(value: number): Zeit {
    return wholeNumber(value, MAX_ZEIT) as Zeit;
  },
  /**
   * Kurz, wie auf einer Ergebnisliste: `32,10`, `1:02,45` oder `1:02:03,45`. Der Abstand
   * zweier Zeiten ist nur dann selbst eine Zeit, wenn er nicht negativ ist.
   */
  format(zeit: Zeit): string {
    wholeNumber(zeit, MAX_ZEIT);
    const hundredths = zeit % 100;
    const total = (zeit - hundredths) / 100;
    const seconds = total % 60;
    const minutes = Math.floor(total / 60) % 60;
    const hours = Math.floor(total / 3600);
    const end = `${pad(seconds)},${pad(hundredths)}`;
    if (hours > 0) return `${String(hours)}:${pad(minutes)}:${end}`;
    if (minutes > 0) return `${String(minutes)}:${end}`;
    return `${String(seconds)},${pad(hundredths)}`;
  },
};

/** Geldbetrag in Cent. */
export type Betrag = BetragWert;

/** So viel fasst die Bibliothek: `42949672,95`. */
const MAX_BETRAG = 4_294_967_295;

/** Geldbeträge lesen und anzeigen. Ungültiges ergibt einen `DsvError`. */
export const Betrag = {
  /** Liest die Schreibweise der Norm: `7,50`. */
  parse(text: string): Betrag {
    const [, euros, cents] = match(text, /^(\d+),(\d{2})$/, 'an amount such as 7,50');
    return Betrag.fromCents(Number(euros) * 100 + Number(cents));
  },
  /** Macht aus einer Zahl einen Betrag. */
  fromCents(value: number): Betrag {
    return wholeNumber(value, MAX_BETRAG) as Betrag;
  },
  /** Euro und Cent mit Komma, ohne Tausenderpunkt: `7,50`. */
  format(betrag: Betrag): string {
    wholeNumber(betrag, MAX_BETRAG);
    const cents = betrag % 100;
    return `${String((betrag - cents) / 100)},${pad(cents)}`;
  },
};

/** Kalendertag ohne Zeitzone, `2027-01-10`. Sortiert als Text richtig. */
export type Datum = DatumWert;

/** Kalendertage prüfen. */
export const Datum = {
  /** Nimmt einen Tag der Form `2027-01-10` an. Gibt es ihn nicht, folgt ein `DsvError`. */
  parse(text: string): Datum {
    const expected = 'a date such as 2027-01-10';
    const found = match(text, /^(\d{4})-(\d{2})-(\d{2})$/, expected);
    const [year = 0, month = 0, day = 0] = found.slice(1).map(Number);
    if (day < 1 || day > daysIn(month, year)) {
      throw new DsvError('invalid-input', `"${text}" is not ${expected}`);
    }
    return text as Datum;
  },
};

function daysIn(month: number, year: number): number {
  const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  return [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1] ?? 0;
}

/** Uhrzeit auf die Minute genau, `09:00`. Sortiert als Text richtig. */
export type Uhrzeit = UhrzeitWert;

/** Uhrzeiten prüfen. */
export const Uhrzeit = {
  /** Nimmt eine Uhrzeit von `00:00` bis `23:59` an. Sonst folgt ein `DsvError`. */
  parse(text: string): Uhrzeit {
    match(text, /^(?:[01]\d|2[0-3]):[0-5]\d$/, 'a time of day such as 09:00');
    return text as Uhrzeit;
  },
};

/** Länge eines Wettkampfs, bei Staffeln mit der Zahl der Teilnehmenden. */
export type Strecke = StreckeWert;

/** Strecken anzeigen. */
export const Strecke = {
  /** `100 m` oder `4×50 m`. */
  format({ starter = 1, meter }: Strecke): string {
    return starter > 1 ? `${String(starter)}×${String(meter)} m` : `${String(meter)} m`;
  },
};

const NULL = /^0+$/;
const UNLIMITED = /^(?:0+|9999)$/;

/** Eine Zahl, wie Rust sie fasst; dort sind es 16 Bit. */
function small(text: string): number | undefined {
  const value = /^\d+$/.test(text) ? Number(text) : Number.NaN;
  return value <= 65_535 ? value : undefined;
}
const year = small;
function ageClass(text: string): string | undefined {
  if (/^[A-EJ]$/.test(text)) return text;
  const plus = text.endsWith('+') ? '+' : '';
  const age = small(plus === '' ? text : text.slice(0, -1));
  return age === undefined || age === 0 || age === 9999 ? undefined : `${String(age)}${plus}`;
}
function bound<K extends string, V>(key: K, value: V | undefined): Record<K, V> | undefined {
  return value === undefined ? undefined : ({ [key]: value } as Record<K, V>);
}

/** Wer in einer Wertung gewertet wird. */
export type Wertungsklasse = WertungsklasseWert;

/** Wertungsklassen deuten und anzeigen. Ob ein Jahrgang hineinfällt, sagt `umfasst`. */
export const Wertungsklasse = {
  /**
   * Deutet eine Klasse, wie sie in der Datei steht: Art `JG` oder `AK`, `mindestJgAk` und
   * `maximalJgAk`. Eine leere Obergrenze heißt „wie die untere“, `0` und oben `9999` heißen „ohne
   * Grenze“. Was sich nicht deuten lässt, wird `unbekannt`.
   */
  fromFields(typ: string, von: string, bis: string): Wertungsklasse {
    const upper = bis === '' ? von : bis;
    const isOpen = NULL.test(von) && UNLIMITED.test(upper);
    if (typ === 'JG' || typ === 'AK') {
      if (isOpen) return { typ: 'offen' };
      const read = typ === 'JG' ? year : ageClass;
      const lower = NULL.test(von) ? {} : bound('von', read(von));
      const limit = UNLIMITED.test(upper) ? {} : bound('bis', read(upper));
      if (lower !== undefined && limit !== undefined) {
        const name = typ === 'JG' ? 'jahrgang' : 'altersklasse';
        return { typ: name, ...lower, ...limit } as Wertungsklasse;
      }
    }
    return { typ: 'unbekannt', code: typ, von, bis };
  },
  /**
   * Die Klasse, wie sie in der Datei steht: Art, `mindestJgAk` und `maximalJgAk`. „Ohne Grenze“
   * heißt dort `0`, bei der offenen Klasse oben `9999`. Vertauschte Jahrgänge kommen geordnet
   * heraus.
   */
  toFields(klasse: Wertungsklasse): [typ: string, von: string, bis: string] {
    if (klasse.typ === 'unbekannt') return [klasse.code, klasse.von, klasse.bis];
    const code = klasse.typ === 'altersklasse' ? 'AK' : 'JG';
    if (klasse.typ === 'offen' || (klasse.von === undefined && klasse.bis === undefined)) {
      return [code, '0', '9999'];
    }
    let { von, bis } = klasse;
    // Wie beim Schreiben. Eine 9999 bleibt stehen, denn als Obergrenze hieße sie „und jünger“.
    if (typeof von === 'number' && typeof bis === 'number' && bis !== 0 && von !== 9999) {
      [von, bis] = [Math.min(von, bis), Math.max(von, bis)];
    }
    return [code, String(von ?? 0), String(bis ?? 0)];
  },
  /** Der Wortlaut darf sich jederzeit ändern: `offen`, `Jahrgang 2012–2013`, `Jahrgang 2012 und jünger` oder `AK 25`. */
  format(klasse: Wertungsklasse): string {
    if (klasse.typ === 'offen') return 'offen';
    if (klasse.typ === 'unbekannt') return `${klasse.code};${klasse.von};${klasse.bis}`;
    const kind = klasse.typ === 'jahrgang' ? 'Jahrgang' : 'AK';
    let { von, bis } = klasse;
    // Echte Dateien nennen Jahrgänge auch vertauscht.
    if (typeof von === 'number' && typeof bis === 'number' && von > bis) [von, bis] = [bis, von];
    if (von === undefined) return bis === undefined ? 'offen' : `${kind} ${String(bis)} und älter`;
    if (bis === undefined) return `${kind} ${String(von)} und jünger`;
    return von === bis ? `${kind} ${String(von)}` : `${kind} ${String(von)}–${String(bis)}`;
  },
};
