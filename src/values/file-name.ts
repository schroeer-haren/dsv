import type { FormatVersion } from '../validate/format-version.js';
import type { Datum } from './datum.js';
import { encodeDatum } from './datum.js';
import { requireEncodable } from './require-encodable.js';

/** Angaben, aus denen sich der Dateiname einer Liste ergibt. */
export interface DsvFileNameOptions {
  readonly listenart:
    | 'Wettkampfdefinitionsliste'
    | 'Vereinsmeldeliste'
    | 'Wettkampfergebnisliste'
    | 'Vereinsergebnisliste';
  readonly version: FormatVersion;
  /** Datum des **letzten** Abschnitts der Veranstaltung, nicht des ersten. */
  readonly letzterAbschnitt: Datum;
  /** Veranstaltungsort, nicht der Name des Schwimmbads. */
  readonly ort: string;
  /** Vereinsbezeichnung; Pflicht bei den beiden Vereinslisten, sonst ohne Wirkung. */
  readonly verein?: string;
  /** Unterscheidet mehrere Dateien vom selben Tag und Ort: `Haren1`, `Haren2`, … */
  readonly laufendeNummer?: number;
  /** `true` für die mit ZIP gepackte Variante `.DSV8z`; es gibt sie erst ab DSV8. */
  readonly gepackt?: boolean;
}

const MAX_ORT = 8;
const MAX_VEREIN = 16;

const ZUSATZ = {
  Wettkampfdefinitionsliste: 'Wk',
  Vereinsmeldeliste: 'Me',
  Wettkampfergebnisliste: 'Pr',
  Vereinsergebnisliste: 'Pr',
} as const;

/**
 * Ersetzungen vor dem Kürzen. Die Umlaute und das ß gibt die Spezifikation vor;
 * die übrigen Buchstaben lassen sich nicht in Grundbuchstabe und Akzent
 * zerlegen und fielen sonst ganz weg.
 */
const ERSETZUNGEN: Readonly<Record<string, string>> = {
  ä: 'ae',
  ö: 'oe',
  ü: 'ue',
  Ä: 'Ae',
  Ö: 'Oe',
  Ü: 'Ue',
  ß: 'ss',
  ẞ: 'SS',
  æ: 'ae',
  Æ: 'Ae',
  œ: 'oe',
  Œ: 'Oe',
  ø: 'o',
  Ø: 'O',
  ł: 'l',
  Ł: 'L',
  đ: 'd',
  Đ: 'D',
};

/** Bringt einen Namen auf Buchstaben und Ziffern und kürzt ihn dann. */
function shorten(name: string, max: number): string {
  return (
    name
      // Erst zusammensetzen: Ein zerlegtes „ü" ist sonst ein u mit Zeichen.
      .normalize('NFC')
      .replace(/[^\0-\x7F]/gu, (character) => ERSETZUNGEN[character] ?? character)
      .normalize('NFD')
      .replace(/[^A-Za-z0-9]/g, '')
      .slice(0, max)
  );
}

/**
 * Bildet den Dateinamen nach der Vorgabe der Spezifikation (dsv8.md:140-189),
 * etwa `2027-01-10-Haren-SVHaren-Me.DSV8`.
 *
 * Umlaute werden ersetzt, Leerstellen und Bindestriche entfallen, erst danach
 * wird gekürzt: der Ort auf 8, der Verein auf 16 Zeichen. Das Beispiel der
 * Spezifikation kürzt „SV Hansa Adorf" auf `SVHansaA`, also auf 8; ihr Text
 * verlangt ausdrücklich 16, und ihm folgt die Funktion.
 *
 * Über andere Zeichen sagt die Spezifikation nichts. Akzente entfallen, der
 * Buchstabe bleibt (`é` → `e`); alles Übrige, etwa `/`, `.` oder `&`, entfällt.
 * Der Name ist damit auf jedem Dateisystem zulässig.
 *
 * @throws {DsvWriteError} wenn das Datum nicht existiert oder vor 1900 liegt, vom Ort oder Verein
 * kein Zeichen übrig bleibt, der Verein bei einer Vereinsliste fehlt, die
 * laufende Nummer keine positive ganze Zahl ist oder DSV7 gepackt werden soll.
 */
export function buildDsvFileName(options: DsvFileNameOptions): string {
  const { listenart, version, letzterAbschnitt, laufendeNummer } = options;

  requireEncodable(
    letzterAbschnitt.year >= 1900,
    'file name',
    letzterAbschnitt,
    'a year from 1900 on',
  );
  const [day, month, year] = encodeDatum(letzterAbschnitt).split('.');

  const ort = shorten(options.ort, MAX_ORT);
  requireEncodable(ort !== '', 'file name', options.ort, 'an ort with at least one letter');

  requireEncodable(
    laufendeNummer === undefined || (Number.isInteger(laufendeNummer) && laufendeNummer > 0),
    'file name',
    laufendeNummer,
    'a positive integer as laufendeNummer',
  );

  const parts = [year, month, day, `${ort}${laufendeNummer ?? ''}`];

  if (listenart === 'Vereinsmeldeliste' || listenart === 'Vereinsergebnisliste') {
    const verein = shorten(options.verein ?? '', MAX_VEREIN);
    requireEncodable(
      verein !== '',
      'file name',
      options.verein,
      `a verein with at least one letter for a ${listenart}`,
    );
    parts.push(verein);
  }

  parts.push(ZUSATZ[listenart]);

  const { gepackt = false } = options;
  requireEncodable(typeof gepackt === 'boolean', 'file name', gepackt, 'true or false as gepackt');
  requireEncodable(!gepackt || version === 8, 'file name', version, 'version 8 for a packed file');

  return `${parts.join('-')}.DSV${String(version)}${gepackt ? 'z' : ''}`;
}
