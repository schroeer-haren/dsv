import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Diagnostic } from '../../src/diagnostics/types.js';
import type { TypedRecord } from '../../src/parse/parse-typed-list.js';
import { parseVereinsmeldeliste } from '../../src/parse/parse-vereinsmeldeliste.js';
import { DsvWriteError } from '../../src/write/write-error.js';
import {
  writeVereinsmeldeliste,
  writeVereinsmeldelistePreservingDefects,
} from '../../src/write/write-vereinsmeldeliste.js';

const text = readFileSync('test/fixtures/synth/vereinsmeldung.dsv8', 'utf8');
const records = parseVereinsmeldeliste(text).document.records;

/** Setzt am ersten Record des Elements ein Feld; der Wert darf auch keiner sein. */
function withField(element: string, field: string, value: unknown): TypedRecord[] {
  const index = records.findIndex((r) => r.element === element);
  return records.map((r, i) =>
    i === index ? { ...r, values: { ...r.values, [field]: value as string } } : r,
  );
}

/** Die Befunde, mit denen das Schreiben scheitert. */
function errorsOf(write: () => unknown): readonly Diagnostic[] {
  try {
    write();
  } catch (error) {
    expect(error).toBeInstanceOf(DsvWriteError);
    return (error as DsvWriteError).diagnostics;
  }
  return expect.unreachable('das Schreiben hätte scheitern müssen');
}

const indexOf = (element: string): number => records.findIndex((r) => r.element === element);

describe('Zeichen in Feldwerten', () => {
  it('lässt keine zusätzliche Zeile in die Datei einschleusen', () => {
    const injected = withField('STMELDUNG', 'nameDerStaffel', 'Team;\r\nSTARTPN:1;5;00:00:20,00');

    for (const write of [writeVereinsmeldeliste, writeVereinsmeldelistePreservingDefects]) {
      const errors = errorsOf(() => write(injected));
      expect(errors).toHaveLength(1);
      expect(errors[0]?.code).toBe('invalid-value');
      expect(errors[0]?.data).toMatchObject({
        element: 'STMELDUNG',
        field: 'nameDerStaffel',
        recordIndex: indexOf('STMELDUNG'),
        character: 'U+003B',
      });
    }
  });

  it.each([
    ['Semikolon', ';', 'U+003B'],
    ['LF', '\n', 'U+000A'],
    ['einzelnes CR', '\r', 'U+000D'],
    ['NUL', '\u0000', 'U+0000'],
    ['vertikaler Tabulator', '\u000B', 'U+000B'],
    ['Seitenvorschub', '\u000C', 'U+000C'],
    ['NEL', '\u0085', 'U+0085'],
    ['Zeilentrenner', '\u2028', 'U+2028'],
    ['Absatztrenner', '\u2029', 'U+2029'],
    ['einzelne Surrogathälfte', '\uD800', 'U+D800'],
  ])('verweigert %s auf beiden Wegen und nennt nur die Ursache', (_name, character, code) => {
    const broken = withField('PNMELDUNG', 'name', `Muster,${character}Mia`);

    for (const write of [writeVereinsmeldeliste, writeVereinsmeldelistePreservingDefects]) {
      const errors = errorsOf(() => write(broken));
      expect(errors.map((d) => d.data?.['character'])).toEqual([code]);
      expect(errors[0]?.data).toMatchObject({ element: 'PNMELDUNG', field: 'name' });
      expect(errors[0]?.line).toBe(indexOf('PNMELDUNG') + 1);
    }
  });

  it('reicht ein Steuerzeichen ohne Einfluss auf den Aufbau nur ausdrücklich durch', () => {
    const tab = withField('PNMELDUNG', 'name', 'Muster,\tMia');

    expect(errorsOf(() => writeVereinsmeldeliste(tab))[0]?.data?.['character']).toBe('U+0009');

    const result = writeVereinsmeldelistePreservingDefects(tab);
    expect(result.text).toContain('PNMELDUNG:Muster,\tMia;');
    expect(result.preservedDefects.map((d) => d.data?.['character'])).toEqual(['U+0009']);
  });

  it('stört sich nicht an Leerraum, der beim Schreiben ohnehin entfällt', () => {
    const padded = withField('PNMELDUNG', 'name', '  Muster, Mia\r\n');
    expect(writeVereinsmeldeliste(padded)).toBe(text);
  });
});

describe('Feldnamen und Werttypen', () => {
  it('meldet einen vertippten Feldnamen, statt die Zeit zu verlieren', () => {
    const typo = withField('STARTPN', 'meldzeit', '00:01:00,00');

    for (const write of [writeVereinsmeldeliste, writeVereinsmeldelistePreservingDefects]) {
      const errors = errorsOf(() => write(typo));
      expect(errors.map((d) => d.code)).toEqual(['unknown-field']);
      expect(errors[0]?.data).toMatchObject({
        element: 'STARTPN',
        field: 'meldzeit',
        recordIndex: indexOf('STARTPN'),
      });
    }
  });

  it('meldet eine Zahl als DsvWriteError statt als TypeError', () => {
    const errors = errorsOf(() => writeVereinsmeldeliste(withField('PNMELDUNG', 'jahrgang', 2010)));
    expect(errors[0]).toMatchObject({ code: 'invalid-value', data: { field: 'jahrgang' } });
  });

  it('behandelt ein ausdrücklich nicht gesetztes Feld wie ein fehlendes', () => {
    const unset = withField('STARTPN', 'meldzeit', undefined);
    expect(writeVereinsmeldeliste(unset)).toBe(text);
  });

  it('lässt die Felder, die es erst ab DSV8 gibt, beim Schreiben als DSV7 weiter weg', () => {
    // Ohne die Wettkämpfe mit Kicks, die DSV7 nicht kennt, und ohne alles, was
    // auf sie verweist.
    const dsv7 = records.filter(
      (r) =>
        r.values['ausuebung']?.startsWith('K') !== true &&
        !/^(START|STAFFELPERSON|STMELDUNG)/.test(r.element),
    );
    const text7 = writeVereinsmeldeliste(dsv7, { version: 7 });
    expect(text7).toContain('VEREIN:SV Musterstadt;1234;10;GER;\r\n');
  });
});
