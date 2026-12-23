import { DsvError, shorten } from './errors.js';

/** Was es zu jedem Code-Typ gibt. */
export interface CodeTable<T extends string> {
  /** Der Code, wie er in der Datei steht. Wirft einen `DsvError`, wenn es den Wert nicht gibt. */
  code(value: T): string;
  /** Der deutsche Klartext; bei einem unbekannten Code der Code selbst. */
  label(value: T): string;
  /** Deutet einen Code aus einer Datei dieser Version. */
  fromCode(code: string, version: 7 | 8): T;
}

const UNKNOWN = 'unbekannt:';

type Row = readonly [code: string, value: string, label: string, since?: 7 | 8];

/**
 * Baut die Tabelle eines Code-Typs.
 *
 * @param rows Code, Wert im Modell, Klartext und die Version, ab der das gilt. Derselbe Code
 *   steht zweimal da, wenn er ab einer Version etwas anderes heißt.
 * @param aliases Abweichende Schreibweisen aus echten Dateien und ihr üblicher Code.
 */
export function codeTable<T extends string>(
  rows: readonly Row[],
  aliases: Readonly<Record<string, string>> = {},
): CodeTable<T> {
  const byValue = new Map(rows.map((row) => [row[1], row]));
  const unknown = (value: string): string => {
    if (typeof value === 'string' && value.startsWith(UNKNOWN)) return value.slice(UNKNOWN.length);
    throw new DsvError('invalid-input', `"${shorten(String(value))}" is not a known value`);
  };

  return {
    code: (value) => byValue.get(value)?.[0] ?? unknown(value),
    label: (value) => byValue.get(value)?.[2] ?? unknown(value),
    fromCode: (code, version) => {
      const usual = (Object.hasOwn(aliases, code) ? aliases[code] : undefined) ?? code;
      const same = rows.filter((row) => row[0] === usual);
      // Ein Code aus einer späteren Version behält seinen Namen.
      const row = same.find(([, , , since = 7]) => since <= version) ?? same[0];
      return (row?.[1] ?? `${UNKNOWN}${code}`) as T;
    },
  };
}
