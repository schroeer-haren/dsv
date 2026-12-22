import type { TypedRecord } from '../parse/parse-typed-list.js';
import { VEREINSMELDELISTE } from '../schema/vereinsmeldeliste.js';
import { checkVereinsmeldeliste } from '../validate/check-vereinsmeldeliste.js';
import type { WriteOptions } from './write-typed-list.js';
import type { WriteResult } from './write-typed-list.js';
import { writeTypedList, writeTypedListPreservingDefects } from './write-typed-list.js';

/**
 * Setzt die Listart in der Schreibweise der Spezifikation.
 *
 * Gelesen wird sie ohne Rücksicht auf Gross- und Kleinschreibung; ein Empfänger
 * mit exaktem Vergleich erkennte die Datei sonst nicht. Eine andere Listart
 * bleibt stehen und wird vom Writer zurückgewiesen.
 */
function withCanonicalListart(records: readonly TypedRecord[]): readonly TypedRecord[] {
  const { listenart } = VEREINSMELDELISTE;
  return records.map((record) => {
    if (record.element.toUpperCase() !== 'FORMAT') return record;
    // Über `unknown`: Ohne TypeScript kann hier alles stehen.
    const listart: unknown = record.values['listart'];
    if (typeof listart !== 'string' || listart.trim().toLowerCase() !== listenart.toLowerCase()) {
      return record;
    }
    return { ...record, values: { ...record.values, listart: listenart } };
  });
}

/**
 * Schreibt typisierte Records als Vereinsmeldeliste.
 *
 * Kanonische Ausgabe und strenge Prüfung besorgt `writeTypedList`; hier steht
 * nur noch, um welche Listenart es geht. Dazu kommt `checkVereinsmeldeliste`:
 * Eine Meldung mit einem Start auf einen unbekannten Wettkampf, einer doppelt
 * vergebenen Kennung oder einem unplausiblen Jahrgang wird nicht geschrieben.
 *
 * @throws {DsvWriteError} wenn Pflichtfelder fehlen, Werte unzulässig sind,
 * Elemente oder Felder unbekannt sind, Kardinalitäten verletzt werden oder
 * `checkVereinsmeldeliste` etwas beanstandet.
 */
export function writeVereinsmeldeliste(
  records: readonly TypedRecord[],
  options: WriteOptions = {},
): string {
  return writeTypedList(
    withCanonicalListart(records),
    VEREINSMELDELISTE,
    options,
    checkVereinsmeldeliste,
  );
}

/**
 * Schreibt eine Vereinsmeldeliste und reicht vorbestehende Mängel durch.
 *
 * Der ausdrückliche Weg für den Fall, dass eine eingelesene echte Datei ein
 * Pflichtfeld leer mitbringt: Sie liesse sich sonst nicht wieder ausschreiben,
 * obwohl der Anwender den Mangel weder verursacht noch berührt hat. Ebenso
 * durchgereicht werden die Befunde von `checkVereinsmeldeliste`. Was
 * durchgereicht wurde, steht in `preservedDefects` — an dieser Angabe kommt
 * kein Aufrufer vorbei. Alles, was die Datei unlesbar machen würde, bleibt
 * auch hier verwehrt.
 *
 * @throws {DsvWriteError} bei jedem Befund, der kein vorbestehender Mangel ist.
 */
export function writeVereinsmeldelistePreservingDefects(
  records: readonly TypedRecord[],
  options: WriteOptions = {},
): WriteResult {
  return writeTypedListPreservingDefects(
    withCanonicalListart(records),
    VEREINSMELDELISTE,
    options,
    checkVereinsmeldeliste,
  );
}
