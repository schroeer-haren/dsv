// Werttypen gegen dieselbe Tabelle wie in Rust (`crates/dsv/src/value/mod.rs`).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import {
  Betrag,
  Datum,
  isDsvError,
  Strecke,
  Technik,
  Uhrzeit,
  umfasst,
  Wertungsklasse,
  Zeit,
} from '@schroeer-haren/dsv';

type Row = [input: never, expected: unknown];
interface Table {
  eingabe: Record<string, Row[]>;
  anzeige: Record<string, Row[]>;
  klassen: [typ: string, von: string, bis: string, klasse: Wertungsklasse, felder: string[]][];
  umfasst: [klasse: Wertungsklasse, jahrgang: number, expected: boolean | null][];
}
const table = JSON.parse(
  readFileSync(new URL('../../crates/dsv/tests/werte.json', import.meta.url), 'utf8'),
) as Table;
const invalid = (error: unknown): boolean => isDsvError(error) && error.code === 'invalid-input';

for (const [name, { parse }] of Object.entries({
  zeit: Zeit,
  betrag: Betrag,
  datum: Datum,
  uhrzeit: Uhrzeit,
})) {
  await test(`${name} lesen`, () => {
    const rows = table.eingabe[name] ?? [];
    assert.ok(rows.length > 0);
    for (const [text, expected] of rows) {
      if (expected === null) assert.throws(() => parse(text), invalid, text);
      else assert.equal(parse(text), expected, text);
    }
  });
}

for (const [name, format] of Object.entries({
  zeit: Zeit.format,
  betrag: Betrag.format,
  strecke: Strecke.format,
  wertungsklasse: Wertungsklasse.format,
}) as [string, (value: never) => string][]) {
  await test(`${name} anzeigen`, () => {
    const rows = table.anzeige[name] ?? [];
    assert.ok(rows.length > 0);
    for (const [value, expected] of rows) assert.equal(format(value), expected);
  });
}

await test('Was kein Wert ist, wird abgelehnt', () => {
  for (const value of [-150, 0.5, Number.NaN, Number.POSITIVE_INFINITY, 2 ** 32]) {
    assert.throws(() => Zeit.fromHundredths(value), invalid);
    assert.throws(() => Zeit.format(value as Zeit), invalid);
    assert.throws(() => Betrag.fromCents(value), invalid);
    assert.throws(() => Betrag.format(value as Betrag), invalid);
  }
  for (const { parse } of [Zeit, Betrag, Datum, Uhrzeit]) {
    for (const value of [undefined, null, 3210, ['09:00']]) {
      assert.throws(() => parse(value as never), invalid);
    }
  }
  assert.throws(() => Technik.code(undefined as never), invalid);
  assert.throws(() => Technik.code('rueken' as Technik), invalid);
  assert.throws(() => Technik.label('rueken' as Technik), invalid);
});

await test('Klassen aus den Feldern der Datei und zurück', () => {
  assert.ok(table.klassen.length > 0);
  for (const [typ, von, bis, klasse, felder] of table.klassen) {
    assert.deepEqual(Wertungsklasse.fromFields(typ, von, bis), klasse);
    assert.deepEqual(Wertungsklasse.toFields(klasse), felder);
  }
});

await test('umfasst', () => {
  for (const [klasse, jahrgang, expected] of table.umfasst) {
    assert.equal(umfasst(klasse, jahrgang) ?? null, expected, JSON.stringify(klasse));
  }
});
