import { describe, expect, it } from 'vitest';
import type { DsvFileNameOptions } from '../../src/values/file-name.js';
import { buildDsvFileName } from '../../src/values/file-name.js';
import { DsvWriteError } from '../../src/write/write-error.js';

const MELDUNG: DsvFileNameOptions = {
  listenart: 'Vereinsmeldeliste',
  version: 8,
  letzterAbschnitt: { day: 10, month: 1, year: 2027 },
  ort: 'Haren',
  verein: 'SV Haren',
};

const build = (over: Partial<DsvFileNameOptions> = {}): string =>
  buildDsvFileName({ ...MELDUNG, ...over });

describe('buildDsvFileName', () => {
  it('bildet den Namen je Listenart', () => {
    expect(build()).toBe('2027-01-10-Haren-SVHaren-Me.DSV8');
    expect(build({ listenart: 'Vereinsergebnisliste' })).toBe('2027-01-10-Haren-SVHaren-Pr.DSV8');
    expect(build({ listenart: 'Wettkampfergebnisliste' })).toBe('2027-01-10-Haren-Pr.DSV8');
    expect(build({ listenart: 'Wettkampfdefinitionsliste' })).toBe('2027-01-10-Haren-Wk.DSV8');
  });

  it('trifft die Beispiele der Spezifikation', () => {
    const pr = { listenart: 'Wettkampfergebnisliste', version: 8 } as const;
    const letzterAbschnitt = { day: 16, month: 12, year: 2001 };

    expect(build({ ...pr, letzterAbschnitt, ort: 'Berlin' })).toBe('2001-12-16-Berlin-Pr.DSV8');
    expect(build({ ...pr, letzterAbschnitt, ort: 'Münster' })).toBe('2001-12-16-Muenster-Pr.DSV8');
    expect(build({ ...pr, letzterAbschnitt, ort: 'Frankfurt am Main' })).toBe(
      '2001-12-16-Frankfur-Pr.DSV8',
    );
  });

  it('kürzt den Verein auf 16 Zeichen, wie es der Normtext verlangt', () => {
    expect(build({ verein: 'SV Hansa Adorf' })).toContain('-SVHansaAdorf-');
    expect(build({ verein: 'Schwimmverein Musterstadt 1920' })).toContain('-SchwimmvereinMus-');
  });

  it('ersetzt Umlaute vor dem Kürzen und lässt Bindestriche weg', () => {
    expect(build({ ort: 'Übach-Palenberg' })).toContain('-UebachPa-');
    expect(build({ ort: 'Groß Köris' })).toContain('-GrossKoe-');
  });

  it('behandelt zerlegte Umlaute wie zusammengesetzte', () => {
    expect(build({ ort: 'Mu\u0308nster' })).toContain('-Muenster-');
  });

  it('entfernt Zeichen, die in einem Dateinamen nichts zu suchen haben', () => {
    expect(build({ ort: '../é/Łódź', verein: 'S.V. "A&B" / C:\\' })).toBe(
      '2027-01-10-eLodz-SVABC-Me.DSV8',
    );
  });

  it('nummeriert mehrere Dateien am Ort durch', () => {
    expect(build({ ort: 'Frankfurt', laufendeNummer: 2 })).toContain('-Frankfur2-');
  });

  it('kennt DSV7 und die gepackte Variante', () => {
    expect(build({ version: 7 })).toMatch(/\.DSV7$/);
    expect(build({ gepackt: true })).toMatch(/\.DSV8z$/);
  });

  it.each<[string, Partial<DsvFileNameOptions>]>([
    ['Verein fehlt', { verein: undefined }],
    ['vom Ort bleibt nichts übrig', { ort: ' - ' }],
    ['Datum gibt es nicht', { letzterAbschnitt: { day: 31, month: 2, year: 2027 } }],
    ['Jahr 27', { letzterAbschnitt: { day: 10, month: 1, year: 27 } }],
    ['gepackt als Text', { gepackt: 'N' as unknown as boolean }],
    ['laufende Nummer 0', { laufendeNummer: 0 }],
    ['DSV7 gepackt', { version: 7, gepackt: true }],
  ])('wirft: %s', (_name, over) => {
    expect(() => build(over)).toThrow(DsvWriteError);
  });
});
