import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import type { TypedRecord } from '../../src/parse/parse-typed-list.js';
import { parseVereinsmeldeliste } from '../../src/parse/parse-vereinsmeldeliste.js';
import { checkVereinsmeldeliste } from '../../src/validate/check-vereinsmeldeliste.js';
import { DsvWriteError } from '../../src/write/write-error.js';
import {
  writeVereinsmeldeliste,
  writeVereinsmeldelistePreservingDefects,
} from '../../src/write/write-vereinsmeldeliste.js';

/** Eine kleine, gültige Meldung mit Einzelstart, Staffel, Trainer und Kampfrichter. */
const LINES = [
  'FORMAT:Vereinsmeldeliste;8;',
  'ERZEUGER:Test;1.0;info@example.org;',
  'VERANSTALTUNG:Testwettkampf;Kiel;25;HANDZEIT;',
  'ABSCHNITT:1;10.05.2026;09:00;;',
  'WETTKAMPF:1;V;1;1;50;F;GL;W;;;',
  'WETTKAMPF:1;F;1;1;50;F;GL;W;1;V;',
  'WETTKAMPF:2;E;1;4;50;F;GL;W;;;',
  'WETTKAMPF:3;E;1;;100;B;GL;W;;;',
  'VEREIN:SV Test;1234;10;GER;N;',
  'ANSPRECHPARTNER:Muster, Max;;;;GER;;;info@example.org;',
  'KARIMELDUNG:1;Muster, Rita;WKR;W;',
  'KARIABSCHNITT:1;1;ZN;',
  'TRAINER:1;Muster, Tom;M;',
  'PNMELDUNG:Muster, Mia;100001;1;W;2010;;1;GER;;;',
  'STARTPN:1;1;00:00:31,00;',
  'PNMELDUNG:Muster, Lea;0;2;W;2011;;;GER;;;',
  'STMELDUNG:1;900;JG;2010;2011;;',
  'STARTST:900;2;00:02:10,00;',
  'STAFFELPERSON:900;2;1;1;',
  'STAFFELPERSON:900;2;2;2;',
  'DATEIENDE',
];

const toText = (lines: readonly string[]): string => `${lines.join('\r\n')}\r\n`;

function recordsOf(lines: readonly string[]): readonly TypedRecord[] {
  const result = parseVereinsmeldeliste(toText(lines));
  // Alle Fälle hier sind Zeile für Zeile gültig — genau deshalb gingen sie
  // früher durch.
  expect(result.ok).toBe(true);
  return result.document.records;
}

/** Ersetzt die Zeile mit diesem Wortlaut. */
function replace(line: string, by: string): string[] {
  expect(LINES).toContain(line);
  return LINES.map((l) => (l === line ? by : l));
}

/** Fügt Zeilen vor DATEIENDE ein. */
const append = (...lines: string[]): string[] => [...LINES.slice(0, -1), ...lines, 'DATEIENDE'];

describe('checkVereinsmeldeliste', () => {
  it('beanstandet eine richtige Meldung nicht', () => {
    expect(checkVereinsmeldeliste(recordsOf(LINES))).toEqual([]);
    expect(writeVereinsmeldeliste(recordsOf(LINES))).toBe(toText(LINES));
  });

  it.each([
    ['Start auf unbekannten Wettkampf', append('STARTPN:1;77;;'), 'dangling-reference', 'STARTPN'],
    ['Start einer unbekannten Person', append('STARTPN:9;1;;'), 'dangling-reference', 'STARTPN'],
    [
      'Staffelstart auf unbekannten Wettkampf',
      append('STARTST:900;77;;'),
      'dangling-reference',
      'STARTST',
    ],
    ['Start einer unbekannten Staffel', append('STARTST:901;2;;'), 'dangling-reference', 'STARTST'],
    [
      'unbekannte Person in der Staffel',
      append('STAFFELPERSON:900;2;9;3;'),
      'dangling-reference',
      'STAFFELPERSON',
    ],
    [
      'Aufstellung ohne Staffelstart',
      append('STAFFELPERSON:900;3;1;1;'),
      'dangling-reference',
      'STAFFELPERSON',
    ],
    [
      'unbekannter Trainer',
      replace(
        'PNMELDUNG:Muster, Mia;100001;1;W;2010;;1;GER;;;',
        'PNMELDUNG:Muster, Mia;100001;1;W;2010;;8;GER;;;',
      ),
      'dangling-reference',
      'PNMELDUNG',
    ],
    [
      'unbekannter Kampfrichter',
      append('KARIABSCHNITT:7;1;;'),
      'dangling-reference',
      'KARIABSCHNITT',
    ],
    [
      'unbekannter Abschnitt des Kampfrichters',
      append('KARIABSCHNITT:1;7;;'),
      'dangling-reference',
      'KARIABSCHNITT',
    ],
    [
      'unbekannter Abschnitt des Wettkampfes',
      append('WETTKAMPF:4;E;7;1;50;F;GL;W;;;'),
      'dangling-reference',
      'WETTKAMPF',
    ],
    [
      'unbekannter qualifizierender Wettkampf',
      append('WETTKAMPF:4;F;1;1;50;F;GL;W;8;V;'),
      'dangling-reference',
      'WETTKAMPF',
    ],
    ['Handicap ohne Person', append('HANDICAP:9;;;S1;SB1;SM1;;'), 'dangling-reference', 'HANDICAP'],
    [
      'doppelte Kennung zweier Personen',
      append('PNMELDUNG:Muster, Ida;0;2;W;2012;;;GER;;;'),
      'ambiguous-reference',
      'PNMELDUNG',
    ],
    [
      'doppelte Kennung zweier Staffeln',
      append('STMELDUNG:2;900;JG;2010;;;'),
      'ambiguous-reference',
      'STMELDUNG',
    ],
    [
      'doppelter Abschnitt',
      append('ABSCHNITT:01;11.05.2026;09:00;;'),
      'ambiguous-reference',
      'ABSCHNITT',
    ],
    [
      'doppelter Wettkampf',
      append('WETTKAMPF:2;E;1;4;50;F;GL;X;;;'),
      'ambiguous-reference',
      'WETTKAMPF',
    ],
    [
      'doppelte Nummer zweier Kampfrichter',
      append('KARIMELDUNG:1;Muster, Rolf;WKR;M;'),
      'ambiguous-reference',
      'KARIMELDUNG',
    ],
    [
      'doppelte Nummer zweier Trainer',
      append('TRAINER:1;Muster, Tina;W;'),
      'ambiguous-reference',
      'TRAINER',
    ],
    [
      'doppeltes Handicap',
      append('HANDICAP:1;;;S9;SB9;SM9;;', 'HANDICAP:1;;;S8;SB8;SM8;;'),
      'duplicate-entry',
      'HANDICAP',
    ],
    [
      'Aufstellung einer unbekannten Staffel',
      append('STAFFELPERSON:901;2;1;1;'),
      'dangling-reference',
      'STAFFELPERSON',
    ],
    [
      'Aufstellung für einen unbekannten Wettkampf',
      append('STAFFELPERSON:900;77;1;1;'),
      'dangling-reference',
      'STAFFELPERSON',
    ],
    [
      'Einzel- und Staffelstart auf denselben Wettkampf ohne anzahlStarter',
      append('STARTPN:2;3;;', 'STARTST:900;3;;'),
      'start-type-mismatch',
      'STARTST',
    ],
    ['doppelter Einzelstart', append('STARTPN:1;1;00:00:32,00;'), 'duplicate-entry', 'STARTPN'],
    ['doppelter Einzelstart mit 01', append('STARTPN:01;001;;'), 'duplicate-entry', 'STARTPN'],
    ['doppelter Staffelstart', append('STARTST:900;2;;'), 'duplicate-entry', 'STARTST'],
    ['Einzelstart auf einer Staffel', append('STARTPN:1;2;;'), 'start-type-mismatch', 'STARTPN'],
    [
      'Staffelstart auf einem Einzelwettkampf',
      append('STARTST:900;1;;'),
      'start-type-mismatch',
      'STARTST',
    ],
    [
      'Start vor der Personenmeldung',
      append('STARTPN:3;1;;', 'PNMELDUNG:Muster, Ida;0;3;W;2012;;;GER;;;'),
      'element-order-violation',
      'STARTPN',
    ],
  ])('meldet: %s', (_name, lines, code, element) => {
    const records = recordsOf(lines);

    const found = checkVereinsmeldeliste(records);
    expect(found.map((d) => [d.code, d.severity, d.data?.['element']])).toEqual([
      [code, 'error', element],
    ]);
    const index = found[0]?.data?.['recordIndex'] as number;
    expect(records[index]?.element).toBe(element);
    expect(records[index]?.line).toBe(found[0]?.line);

    // Der Vorgabeweg verweigert, der ausdrückliche reicht durch und berichtet.
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
    const result = writeVereinsmeldelistePreservingDefects(records);
    expect(result.text).toBe(toText(lines));
    expect(result.preservedDefects.map((d) => d.code)).toEqual([code]);
  });

  it('meldet eine doppelte Startnummer in der Staffel', () => {
    const records = recordsOf(replace('STAFFELPERSON:900;2;2;2;', 'STAFFELPERSON:900;2;2;1;'));
    const found = checkVereinsmeldeliste(records);

    expect(found.map((d) => d.code)).toEqual(['duplicate-entry']);
    expect(found[0]?.data?.['fields']).toContain('startnummer');
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
  });

  it('meldet dieselbe Person auf zwei Plätzen einer Staffel', () => {
    const records = recordsOf(replace('STAFFELPERSON:900;2;2;2;', 'STAFFELPERSON:900;2;1;2;'));
    expect(checkVereinsmeldeliste(records).map((d) => d.code)).toEqual(['duplicate-entry']);
  });

  it('urteilt nicht über die Startart, wenn die Zahl der Starter fehlt', () => {
    // Leer heisst laut Spezifikation „1 oder die Zahl der Staffelteilnehmer".
    expect(checkVereinsmeldeliste(recordsOf(append('STARTPN:2;3;;')))).toEqual([]);
    expect(checkVereinsmeldeliste(recordsOf(append('STARTST:900;3;;')))).toEqual([]);
  });

  it('lässt mehrere Einsatzwünsche für denselben Abschnitt zu', () => {
    expect(checkVereinsmeldeliste(recordsOf(append('KARIABSCHNITT:1;1;SR;')))).toEqual([]);
  });
});

describe('Einzel und Staffel unter derselben Nummer', () => {
  it('wird auch abgewiesen, wenn je ein Wettkampf passt', () => {
    // Die Starts nennen nur die Nummer; 3;E ist hier Einzel, 3;F Staffel.
    const lines = replace('WETTKAMPF:3;E;1;;100;B;GL;W;;;', 'WETTKAMPF:3;E;1;1;100;B;GL;W;;;');
    lines.splice(8, 0, 'WETTKAMPF:3;F;1;4;100;B;GL;W;;;');
    lines.splice(-1, 0, 'STARTPN:2;3;;', 'STARTST:900;3;;');

    expect(checkVereinsmeldeliste(recordsOf(lines)).map((d) => d.code)).toEqual([
      'start-type-mismatch',
    ]);
  });
});

describe('Staffelplätze', () => {
  const LAST = 'STAFFELPERSON:900;2;2;2;';

  it.each([
    ['0', false],
    ['1000', false],
    ['5', false],
    ['4', true],
  ])('Platz %s in einer Viererstaffel: zulässig %s', (platz, ok) => {
    const records = recordsOf(replace(LAST, `STAFFELPERSON:900;2;2;${platz};`));
    const found = checkVereinsmeldeliste(records);

    expect(found.map((d) => [d.code, d.data?.['field']])).toEqual(
      ok ? [] : [['invalid-value', 'startnummer']],
    );
  });

  it('kennen ohne anzahlStarter keine Obergrenze, aber die 1 als Anfang', () => {
    const lines = append('STARTST:900;3;;', 'STAFFELPERSON:900;3;1;9;', 'STAFFELPERSON:900;3;2;0;');
    expect(checkVereinsmeldeliste(recordsOf(lines)).map((d) => d.data?.['value'])).toEqual(['0']);
  });
});

describe('Wertungsklasse der Staffel', () => {
  const check = (typ: string, minimum: string, maximum: string) =>
    checkVereinsmeldeliste(
      recordsOf(
        replace('STMELDUNG:1;900;JG;2010;2011;;', `STMELDUNG:1;900;${typ};${minimum};${maximum};;`),
      ),
    ).map((d) => [d.code, d.data?.['field']]);

  it.each([
    ['JG', '2010', '2010'],
    ['JG', '2010', ''],
    // „und jünger" — die Form aller 28 echten Staffelmeldungen.
    ['JG', '2010', '0'],
    // Offene Klasse.
    ['JG', '0', '0'],
    ['JG', '0', '2010'],
    ['JG', '0', ''],
    ['AK', '0', ''],
    ['AK', 'A', 'C'],
    ['AK', 'C', '0'],
    ['AK', 'J', 'A'],
    ['AK', 'A', 'J'],
    ['AK', '100+', '100+'],
    ['AK', '100+', ''],
  ])('nimmt an: %s %s bis „%s"', (typ, minimum, maximum) => {
    expect(check(typ, minimum, maximum)).toEqual([]);
  });

  it.each([
    ['vertauschte Jahrgänge', 'JG', '2012', '2009', 'maximalJgAk'],
    ['vertauschte Altersklassen', 'AK', 'C', 'A', 'maximalJgAk'],
    ['Buchstabe als Jahrgang', 'JG', 'A', '', 'mindestJgAk'],
    ['Gesamtalter als Jahrgang', 'JG', '2010', '80+', 'maximalJgAk'],
    ['zweistelliger Jahrgang', 'JG', '10', '', 'mindestJgAk'],
    ['Jahrgang als Altersklasse', 'AK', '2010', '', 'mindestJgAk'],
    ['Einzelklasse der Masters', 'AK', '25', '', 'mindestJgAk'],
    ['Masters mit zwei Grenzen', 'AK', '100+', '120+', 'maximalJgAk'],
    ['Masters und jünger', 'AK', '100+', '0', 'maximalJgAk'],
    ['Masters bis Altersklasse', 'AK', '100+', 'A', 'maximalJgAk'],
  ])('weist ab: %s', (_name, typ, minimum, maximum, field) => {
    expect(check(typ, minimum, maximum)).toEqual([['invalid-value', field]]);
  });
});

describe('Plausibilität', () => {
  it('weist 0 Starter ab', () => {
    const records = recordsOf(
      replace('WETTKAMPF:3;E;1;;100;B;GL;W;;;', 'WETTKAMPF:3;E;1;0;100;B;GL;W;;;'),
    );
    expect(checkVereinsmeldeliste(records)).toMatchObject([
      { code: 'invalid-value', data: { element: 'WETTKAMPF', field: 'anzahlStarter' } },
    ]);
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
  });

  const PARTNER = 'ANSPRECHPARTNER:Muster, Max;;;;GER;;;info@example.org;';

  const PERSON = 'PNMELDUNG:Muster, Lea;0;2;W;2011;;;GER;;;';
  const VEREIN = 'VEREIN:SV Test;1234;10;GER;N;';

  it.each([
    ['zweistelliger Jahrgang', PERSON, PERSON.replace('2011', '12'), 'jahrgang'],
    ['Jahrgang nach der Veranstaltung', PERSON, PERSON.replace('2011', '2027'), 'jahrgang'],
    ['Jahrgang vor 1900', PERSON, PERSON.replace('2011', '1010'), 'jahrgang'],
    ['zweistellige DSV-ID', PERSON, PERSON.replace(';0;', ';12;'), 'dsvId'],
    ['siebenstellige DSV-ID', PERSON, PERSON.replace(';0;', ';1234567;'), 'dsvId'],
    ['Nationalität als Wort', PERSON, PERSON.replace('GER', 'Deutschland'), 'nationalitaet1'],
    ['Landesverband 55', VEREIN, VEREIN.replace(';10;', ';55;'), 'landesschwimmverband'],
    ['achtstellige Kennzahl', VEREIN, VEREIN.replace('1234', '99999999'), 'vereinskennzahl'],
    ['Land als Wort', PARTNER, PARTNER.replace('GER', 'Deutschland'), 'land'],
    ['Nation als Wort', VEREIN, VEREIN.replace('GER', 'Deutschland'), 'nationenkuerzel'],
  ])('weist zurück: %s', (_name, line, by, field) => {
    const records = recordsOf(replace(line, by));

    expect(checkVereinsmeldeliste(records)).toMatchObject([
      { code: 'invalid-value', data: { field } },
    ]);
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
    expect(writeVereinsmeldelistePreservingDefects(records).preservedDefects).toHaveLength(1);
  });

  it.each([
    ['Kennzahl 0, Verband 0', VEREIN.replace('1234;10', '0;0')],
    ['Auswahlmannschaft', VEREIN.replace(';10;', ';99;')],
    ['Kennzahl mit führender Null', VEREIN.replace('1234', '0123')],
  ])('nimmt an: %s', (_name, by) => {
    expect(checkVereinsmeldeliste(recordsOf(replace(VEREIN, by)))).toEqual([]);
  });

  it('nimmt den Jahrgang der Veranstaltung selbst an', () => {
    const records = recordsOf(replace(PERSON, PERSON.replace('2011', '2026')));
    expect(checkVereinsmeldeliste(records)).toEqual([]);
  });
});

const REAL = 'test/fixtures/real';
const realFiles = readdirSync(REAL).filter((f) => f.endsWith('-Me.dsv7'));

describe('Echte Vereinsmeldelisten', () => {
  it('umfassen 34 Dateien', () => {
    expect(realFiles).toHaveLength(34);
  });

  it.each(realFiles)('%s wird ohne Beanstandung geschrieben, als DSV7 und DSV8', (name) => {
    const { records } = parseVereinsmeldeliste(readFileSync(join(REAL, name), 'utf8')).document;

    expect(checkVereinsmeldeliste(records)).toEqual([]);
    for (const version of [7, 8] as const) {
      const written = parseVereinsmeldeliste(writeVereinsmeldeliste(records, { version }));
      expect(written.ok).toBe(true);
      expect(written.document.records).toHaveLength(records.length);
    }
  });
});
