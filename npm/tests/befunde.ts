// Befunde gegen die Fassung 1.2.0 aus npm, über alle echten Dateien.
//
// Die Befunde der Version 2 kommen von `cargo xtask adapter`: Für Listen ohne Modell nennt er
// die der Zeilen. Jede Abweichung, die `NEU` und `WEG` nicht aufzählen, ist ein Fehler.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import * as v1 from 'dsv-1';

const fixtures = new URL('../../test/fixtures/real/', import.meta.url);
const files = readdirSync(fixtures)
  .filter((name) => /\.(dsv\w*|txt)$/i.test(name))
  .map((name) => ({ name, text: readFileSync(new URL(name, fixtures), 'utf8') }));

/** Codes, die in Version 2 anders heißen. */
const CODES: Record<string, string> = {
  'invalid-enum-value': 'unknown-code',
  'unknown-encoding-replacement-character': 'replacement-character',
  'missing-dateiende-element': 'missing-element',
  'format-not-first-element': 'element-order-violation',
};

/** Befunde, die nur Version 2 kennt: Code, Schwere, Element und Feld. */
const NEU: Record<string, string> = {
  // Ein Platz von 0 ohne Grund. 1.2.0 prüfte Ergebnisse nur auf Bezüge.
  'conditional-field-required warning PNERGEBNIS.platz': '9 in 2',
  // Deutsche Vereine mit Landesverband, aber ohne Kennzahl.
  'conditional-field-required warning VEREIN.vereinskennzahl': '4 in 3',
  // Verschiedene Personen einer Meldung mit derselben DSV-ID.
  'duplicate-entry warning PNMELDUNG.dsvId': '5 in 3',
  // Formen, die 1.2.0 nur in Meldelisten prüfte: fünfstellige DSV-ID und Nation „DK“.
  'implausible-value warning PNERGEBNIS.dsvId': '12 in 2',
  // Vereine mit fremder Nation, aber deutscher Kennzahl oder deutschem Landesverband.
  'implausible-value warning VEREIN.landesschwimmverband': '4 in 4',
  'implausible-value warning VEREIN.vereinskennzahl': '13 in 8',
  'implausible-value warning PNERGEBNIS.nationalitaet1': '25 in 1',
  // Eine Datei schreibt die Listenart ganz in Großbuchstaben.
  'unknown-code warning FORMAT.listart': '1 in 1',
  // Wörtlich wiederholte Zeilen, je Datei und Element ein Hinweis.
  'repeated-row info KAMPFGERICHT.': '31 in 31',
  'repeated-row info PNREAKTION.': '5 in 5',
  'repeated-row info PNZWISCHENZEIT.': '20 in 20',
  'repeated-row info STAFFELPERSON.': '7 in 7',
  'repeated-row info STZWISCHENZEIT.': '5 in 5',
  'repeated-row info WERTUNG.': '1 in 1',
  // Die Wertung eines Wettkampfs, den es nicht gibt. Beide melden den Verweis; hier hat sie
  // danach keinen Platz im Modell und steht in `losses`.
  'row-skipped error WERTUNG.': '2 in 2',
  // Jahrgänge in vertauschter Reihenfolge, ein Hinweis je Datei: 5 Ausschreibungen, 15 Protokolle.
  'swapped-bounds info WERTUNG.mindestJgAk': '20 in 20',
  // Finals in Meldelisten. Die Norm nennt die Art dort nicht; 1.2.0 nahm sie ohne Hinweis an.
  'unlisted-code info WETTKAMPF.wettkampfart': '170 in 8',
  'unlisted-code warning WETTKAMPF.wettkampfart': '1 in 1',
};

/** Befunde, die nur 1.2.0 kennt. */
const WEG: Record<string, string> = {
  // Ein Ausschwimmen in einer Meldeliste; hier eine Warnung.
  'unlisted-code info WETTKAMPF.wettkampfart': '1 in 1',
};

const PARSERS = {
  Wettkampfdefinitionsliste: [
    v1.parseWettkampfdefinitionsliste,
    v1.projectWettkampfdefinitionsliste,
  ],
  Vereinsmeldeliste: [v1.parseVereinsmeldeliste, v1.projectVereinsmeldeliste],
  Vereinsergebnisliste: [v1.parseVereinsergebnisliste, v1.projectVereinsergebnisliste],
  Wettkampfergebnisliste: [v1.parseWettkampfergebnisliste, v1.projectWettkampfergebnisliste],
} as const;

interface Found {
  key: string;
  line: number | null;
}

const elementAt = (lines: readonly string[], line: number | null): string =>
  /[A-Z]+(?=\s*(:|$))/.exec(lines[(line ?? 0) - 1] ?? '')?.[0] ?? '';

/** Das Feld, um das es bei einem Verweis geht; 1.2.0 nennt es nicht immer. */
function fieldOf(code: string, element: string, data: Record<string, unknown>): string {
  if (typeof data['field'] === 'string') return data['field'];
  if (code === 'dangling-reference') {
    return element === 'WETTKAMPF' ? 'qualifikationswettkampfnr' : 'wettkampfnr';
  }
  if (code === 'ambiguous-reference') {
    return element === 'VEREIN' ? 'vereinskennzahl' : 'wertungsId';
  }
  return '';
}

function findings1(text: string): Found[] | undefined {
  const { version, listenart } = v1.parseDsv(text).document;
  if (version === 6 || listenart === null) return undefined;
  const name = Object.keys(PARSERS).find((key) => key.toLowerCase() === listenart.toLowerCase());
  if (name === undefined) return undefined;
  const [parse, project] = PARSERS[name as keyof typeof PARSERS];
  const parsed = parse(text);
  const lines = text.split(/\r?\n/);
  const all = [
    ...parsed.diagnostics,
    ...(project as (document: unknown) => { diagnostics: typeof parsed.diagnostics })(
      parsed.document,
    ).diagnostics,
  ];
  return all.map(({ code, severity, line = null, data = {} }) => {
    const element = elementAt(lines, line);
    const field = fieldOf(code, element, data);
    // Ein Code, den die Norm nur an dieser Stelle nicht nennt, hat hier eine eigene Kennung.
    const name = data['specGap'] === true ? 'unlisted-code' : (CODES[code] ?? code);
    return { key: `${name} ${severity} ${element}.${field}`, line };
  });
}

interface Befund {
  stufe: string;
  code: string;
  zeile: number | null;
  element: string | null;
  feld: string | null;
}
const STUFEN: Record<string, string> = { fehler: 'error', warnung: 'warning', hinweis: 'info' };

function findings2(texts: readonly string[]): Found[][] {
  const input = texts
    .map((text, id) => JSON.stringify({ id, methode: 'lesen', daten: { text } }) + '\n')
    .join('');
  const { status, stdout, stderr } = spawnSync('cargo', ['xtask', 'adapter'], {
    input,
    encoding: 'utf8',
    maxBuffer: 2 ** 30,
  });
  assert.equal(status, 0, stderr);
  return stdout
    .trimEnd()
    .split('\n')
    .map((line) => {
      const { ergebnis } = JSON.parse(line) as { ergebnis: { befunde: Befund[] } };
      return ergebnis.befunde.map(({ stufe, code, zeile, element, feld }) => ({
        key: `${code} ${STUFEN[stufe] ?? stufe} ${element ?? ''}.${feld ?? ''}`,
        line: zeile,
      }));
    });
}

await test('Befunde über alle echten Dateien gleichen 1.2.0', () => {
  const compared = files.flatMap(({ name, text }) => {
    const old = findings1(text);
    return old === undefined ? [] : [{ name, text, old }];
  });
  assert.equal(files.length, 142);
  const now = findings2(compared.map(({ text }) => text));
  const added = new Map<string, { count: number; files: Set<string> }>();
  const gone: typeof added = new Map();
  let same = 0;
  const count = (map: typeof added, key: string, name: string): void => {
    const entry = map.get(key) ?? { count: 0, files: new Set() };
    entry.count++;
    entry.files.add(name);
    map.set(key, entry);
  };
  for (const [index, { name, old }] of compared.entries()) {
    const rest = old.map(({ key, line }) => `${String(line)} ${key}`);
    for (const { key, line } of now[index] ?? []) {
      const at = rest.indexOf(`${String(line)} ${key}`);
      if (at === -1) {
        count(added, key, name);
      } else {
        rest.splice(at, 1);
        same++;
      }
    }
    for (const entry of rest) count(gone, entry.slice(entry.indexOf(' ') + 1), name);
  }
  const show = (map: typeof added): Record<string, string> =>
    Object.fromEntries(
      [...map]
        .toSorted(([a], [b]) => (a < b ? -1 : 1))
        .map(([key, { count: n, files: f }]) => [key, `${String(n)} in ${String(f.size)}`]),
    );
  console.log(`${String(compared.length)} Dateien, ${String(same)} Befunde gleich`);
  console.log('neu', show(added), 'weg', show(gone));
  assert.deepEqual(show(gone), WEG);
  assert.deepEqual(show(added), NEU);
});
