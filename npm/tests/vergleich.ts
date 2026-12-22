// Zeilen und Werte gegen die Fassung 1.2.0 aus npm. Jede Abweichung, die hier nicht
// aufgezählt ist, ist ein Fehler. Gewollt sind:
//
// 1. Ein einzelnes CR ist ein Zeilenende, `\r\r\n` ebenso. In 1.2.0 ist das CR Teil der Zeile.
// 2. Leerraum hinter dem letzten Semikolon ergibt kein zusätzliches leeres Feld.
// 3. Ein Element hinter einem Kommentar darf vor dem ersten Semikolon U+2028 oder U+2029
//    enthalten. 1.2.0 übergeht die Zeile mit Hinweis.
// 4. Hinter einem Kommentar zählt die Schreibweise des Elementnamens nicht. 1.2.0 übergeht
//    `(* neu *) startpn:1;` mit Hinweis.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import * as v1 from 'dsv-1';

import { DsvDocument, read } from '@schroeer-haren/dsv';

const fixtures = new URL('../../test/fixtures/', import.meta.url);
const files = ['real/', 'synth/'].flatMap((folder) =>
  readdirSync(new URL(folder, fixtures))
    .filter((name) => /\.(dsv\w*|txt)$/i.test(name))
    .map((name) => ({ name, text: readFileSync(new URL(folder + name, fixtures), 'utf8') })),
);
const table = JSON.parse(
  readFileSync(new URL('../../crates/dsv/tests/werte.json', import.meta.url), 'utf8'),
) as { norm: Record<'zeit' | 'datum' | 'uhrzeit' | 'betrag', [string, unknown][]> };

interface Row {
  kind: string;
  text: string;
  ending: string;
  element?: string;
  fields?: readonly string[];
  comment?: string | undefined;
  leadingComment?: string | undefined;
}
const optional = (comment: string | null | undefined): string | undefined =>
  comment === null || comment === undefined ? undefined : comment.trim();

function rowsOf1(text: string): Row[] {
  const { items, hasBom } = v1.parseDsv(text).document;
  return items.map((item, index) => {
    const row = {
      kind: item.kind,
      text: (index === 0 && hasBom ? '\uFEFF' : '') + item.raw,
      ending: item.eol,
    };
    if (item.kind !== 'element') return row;
    // Abweichung 2.
    const extra = !item.bare && item.comment === null && /;\s+$/.test(item.raw);
    return {
      ...row,
      element: item.element,
      fields: extra ? item.fields.slice(0, -1) : item.fields,
      comment: optional(item.comment),
      leadingComment: optional(item.leadingComment),
    };
  });
}

function rowsOf2(text: string): Row[] {
  const document = DsvDocument.parse(text);
  assert.equal(document.text, text);
  const elements = new Map(document.elements().map((element) => [element.line, element]));
  return document.lines().map(({ number, kind, ...line }) => {
    const element = elements.get(number);
    // 1.2.0 unterscheidet unklare Kommentare nur im Befund, den ein eigener Test vergleicht.
    if (element === undefined) {
      return { kind: kind === 'malformed-comment' ? 'comment' : kind, ...line };
    }
    const { name, fields, comment, leadingComment } = element;
    return { kind, ...line, element: name, fields, comment, leadingComment };
  });
}

/** Deterministischer Zufall, damit ein Fund sich wiederholen lässt. */
function generator(seed: number): (max: number) => number {
  let state = seed;
  return (max) => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return Math.floor((state / 2 ** 32) * max);
  };
}

await test('Echte und synthetische Dateien: dieselben Zeilen und Felder', () => {
  assert.equal(files.length, 142 + 30);
  let lines = 0;
  for (const { name, text } of files) {
    const rows = rowsOf2(text);
    assert.deepEqual(rows, rowsOf1(text), name);
    const alt = v1.parseDsv(text).document;
    const neu = DsvDocument.parse(text);
    assert.equal(neu.listenart ?? null, alt.listenart, name);
    assert.equal(neu.version ?? null, alt.version === null ? null : String(alt.version), name);
    lines += rows.length;
  }
  console.log(`${String(files.length)} Dateien, ${String(lines)} Zeilen gleich`);
});

await test('Zufällige Zeilen aus den Bausteinen, an denen sich Deutungen scheiden', () => {
  const parts = [
    ...['(*', '*)', '(*', '*)', ';', ';', ':', ' ', '\t', '(', ')', '*', '1', 'ü', '\u00a0'],
    ...['STARTPN:', 'STARTPN:1;2;', 'DATEIENDE', 'X:', 'startpn:', '\u0085', '\uFEFF', '\u2028'],
  ];
  const random = generator(1);
  let separators = 0;
  let spellings = 0;
  for (let round = 0; round < 300; round++) {
    const lines = Array.from({ length: 1000 }, () =>
      Array.from({ length: random(12) }, () => parts[random(parts.length)]).join(''),
    );
    const text = lines.join(round % 2 === 0 ? '\n' : '\r\n');
    const alt = rowsOf1(text);
    const neu = rowsOf2(text);
    assert.equal(neu.length, alt.length);
    for (const [index, row] of neu.entries()) {
      // Abweichung 3.
      if (row.kind !== alt[index]?.kind && row.text.includes('\u2028')) {
        assert.notEqual(row.leadingComment, undefined, row.text);
        separators++;
        continue;
      }
      // Abweichung 4.
      if (row.kind !== alt[index]?.kind && row.element === 'startpn') {
        assert.notEqual(row.leadingComment, undefined, row.text);
        spellings++;
        continue;
      }
      assert.deepEqual(row, alt[index], JSON.stringify(row.text));
    }
  }
  console.log(
    `300.000 Zeilen, davon ${String(separators)} mit Abweichung 3 und ${String(spellings)} mit 4`,
  );
});

await test('Befunde zu Kommentaren', () => {
  const codes = ['element-after-comment', 'malformed-comment'];
  const parts = ['(* a *)', '(*', '*)', ' ', 'WERTUNG:1;', 'DATEIENDE', 'x', 'STARTPN:1;1;;'];
  const random = generator(2);
  for (let round = 0; round < 200; round++) {
    const lines = Array.from(
      { length: 100 },
      () => `(*${Array.from({ length: random(8) }, () => parts[random(parts.length)]).join('')}`,
    );
    const text = `FORMAT:Vereinsergebnisliste;8;\n${lines.join('\n')}`;
    const pick = (found: readonly { code: string; line?: number }[]): string[] =>
      found
        .filter(({ code }) => codes.includes(code))
        .map(({ code, line }) => `${String(line)} ${code}`);
    assert.deepEqual(pick(read(text).diagnostics), pick(v1.parseDsv(text).diagnostics), text);
  }
});

/** Liest Werte über eine Vereinsergebnisliste, je einen Wert je Person. */
function readZeiten(texts: readonly string[]): (number | undefined)[] {
  const rows = texts.flatMap((text, i) => [
    `PERSON:P;0;${String(i + 1)};W;2010;;;;;`,
    `PERSONENERGEBNIS:${String(i + 1)};1;E;1;1;${text};;;;`,
  ]);
  const { liste } = read(
    ['FORMAT:Vereinsergebnisliste;8;', 'WERTUNG:1;E;1;JG;0;9999;;Offen;', ...rows].join('\n'),
    { expect: 'Ergebnisliste' },
  );
  assert.equal(liste.personen.length, texts.length);
  return liste.personen.map((person) => person.starts[0]?.endzeit);
}

await test('Zeiten, Tage, Uhrzeiten und Beträge', () => {
  const { norm } = table;
  for (const [text, expected] of norm.zeit) assert.equal(v1.decodeZeit(text), expected, text);
  for (const [text, expected] of norm.uhrzeit) {
    const minutes = v1.decodeUhrzeit(text);
    assert.equal(minutes === null ? null : v1.encodeUhrzeit(minutes), expected, text);
  }
  for (const [text, expected] of norm.datum) assert.equal(iso(text), expected, text);

  const random = generator(3);
  const digits = '0123456789:,. +-٣x';
  const mutate = (text: string): string => {
    const at = random(text.length + 1);
    const insert = digits[random(digits.length)] ?? '';
    return text.slice(0, at) + (random(4) === 0 ? '' : insert) + text.slice(at + random(2));
  };

  // Jede Zeit, die in einer echten Datei steht, und ebenso viele verfälschte.
  const found = new Set(
    files.flatMap(({ text }) => text.match(/(?<=;)\d\d:\d\d:\d\d,\d\d(?=;)/g) ?? []),
  );
  const zeiten = [...found, ...[...found].map(mutate)].map((text) => text.trim());
  assert.deepEqual(
    readZeiten(zeiten),
    // Null heißt in beiden Fassungen „keine Zeit“; hier fehlt sie dann.
    zeiten.map((text) => v1.decodeZeit(text) || undefined),
  );

  const tage = new Set(files.flatMap(({ text }) => text.match(/\d\d\.\d\d\.\d{4}(?=;)/g) ?? []));
  const uhren = new Set(files.flatMap(({ text }) => text.match(/(?<=;)\d\d:\d\d(?=;)/g) ?? []));
  const mutated = (values: Set<string>): string[] =>
    [...values].flatMap((text) => [text, mutate(text), mutate(text)]).map((text) => text.trim());
  let count = zeiten.length;
  for (const [index, tag] of mutated(tage).entries()) {
    const uhr = mutated(uhren)[index % (uhren.size * 3)] ?? '';
    const { liste } = read(`FORMAT:Vereinsergebnisliste;8;\nABSCHNITT:1;${tag};${uhr};;`);
    const [abschnitt] = liste.abschnitte;
    const minutes = v1.decodeUhrzeit(uhr);
    assert.equal(abschnitt?.datum ?? null, iso(tag), tag);
    assert.equal(
      abschnitt?.anfangszeit ?? null,
      minutes === null ? null : v1.encodeUhrzeit(minutes),
      uhr,
    );
    count += 2;
  }
  console.log(`${String(count)} Werte gleich`);
});

function iso(text: string): string | null {
  const datum = v1.decodeDatum(text);
  return datum === null ? null : v1.encodeDatum(datum).split('.').reverse().join('-');
}
