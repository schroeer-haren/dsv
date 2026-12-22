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
    [
      'zweimal derselbe Einsatzwunsch',
      append('KARIABSCHNITT:1;1;ZN;'),
      'duplicate-entry',
      'KARIABSCHNITT',
    ],
    [
      'Aufstellung vor dem Staffelstart',
      append('STMELDUNG:2;901;JG;2010;;;', 'STAFFELPERSON:901;2;1;1;', 'STARTST:901;2;;'),
      'element-order-violation',
      'STAFFELPERSON',
    ],
    [
      'Staffelstart ohne anzahlStarter',
      append('STARTST:900;3;;'),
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

  it('hält einen Wettkampf ohne Zahl der Starter für einen Einzelwettkampf', () => {
    expect(checkVereinsmeldeliste(recordsOf(append('STARTPN:2;3;;')))).toEqual([]);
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

describe('Wettkampfart', () => {
  const wettkampf = (nummer: number, art: string): string =>
    `WETTKAMPF:${String(nummer)};${art};1;1;50;F;GL;W;;;`;
  /** Fügt Wettkämpfe hinter den vorhandenen ein. */
  const withEvents = (lines: readonly string[], ...events: string[]): string[] => {
    const at = lines.findIndex((l) => l.startsWith('VEREIN:'));
    return [...lines.slice(0, at), ...events, ...lines.slice(at)];
  };

  it.each(['Z', 'F', 'A', 'N'])(
    '%s darf in der Datei stehen, aber nicht gemeldet werden',
    (art) => {
      const ohne = recordsOf(withEvents(LINES, wettkampf(101, art)));
      expect(checkVereinsmeldeliste(ohne)).toEqual([]);
      expect(writeVereinsmeldeliste(ohne)).toContain(wettkampf(101, art));

      for (const start of ['STARTPN:1;101;;', 'STARTST:900;101;;']) {
        const mit = recordsOf(withEvents(append(start), wettkampf(101, art)));
        expect(checkVereinsmeldeliste(mit)).toMatchObject([
          {
            code: 'start-type-mismatch',
            data: { element: start.split(':')[0], wettkampfart: art },
          },
        ]);
        expect(() => writeVereinsmeldeliste(mit)).toThrow(DsvWriteError);
      }
    },
  );

  it('meint bei gleicher Nummer den Vorlauf, auch hinter dem Finale', () => {
    const lines = withEvents(append('STARTPN:1;7;;'), wettkampf(7, 'F'), wettkampf(7, 'V'));
    const records = recordsOf(lines);
    expect(checkVereinsmeldeliste(records)).toEqual([]);
    expect(writeVereinsmeldeliste(records)).toBe(toText(lines));
  });

  it('verlangt den Vorlauf vor der Meldung, nicht irgendeinen Wettkampf der Nummer', () => {
    const lines = withEvents(append('STARTPN:1;7;;', wettkampf(7, 'V')), wettkampf(7, 'F'));
    const records = recordsOf(lines);

    expect(checkVereinsmeldeliste(records)).toMatchObject([
      { code: 'element-order-violation', data: { element: 'STARTPN', target: 'WETTKAMPF' } },
    ]);
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
  });

  it('beurteilt die Startart am Vorlauf und nicht am Finale', () => {
    // Das Finale ist hier eine Staffel, der Vorlauf nicht.
    const staffel = 'WETTKAMPF:7;F;1;4;50;F;GL;W;;;';
    const lines = withEvents(append('STARTST:900;7;;'), wettkampf(7, 'V'), staffel);
    expect(checkVereinsmeldeliste(recordsOf(lines)).map((d) => d.code)).toEqual([
      'start-type-mismatch',
    ]);
  });
});

describe('Handicap und Nationalitäten', () => {
  const codes = (lines: readonly string[]) =>
    checkVereinsmeldeliste(recordsOf(lines)).map((d) => [d.code, d.data?.['field']]);

  it.each([
    ['T A 3 12+', true],
    ['H', true],
    ['', true],
    ['T,A,3,12+', false],
    ['T, A', false],
    ['T/A', false],
    ['T  A', false],
  ])('Exceptions „%s": zulässig %s', (exceptions, ok) => {
    expect(codes(append(`HANDICAP:1;;;S9;SB8;SM9;${exceptions};`))).toEqual(
      ok ? [] : [['invalid-value', 'exceptions']],
    );
  });

  it.each([
    ['GER;AUT;SUI', null],
    ['GER;;', null],
    [';AUT;', 'nationalitaet1'],
    ['GER;;SUI', 'nationalitaet2'],
    [';;SUI', 'nationalitaet1'],
  ])('Nationalitäten %s', (nationen, field) => {
    const lines = replace(
      'PNMELDUNG:Muster, Lea;0;2;W;2011;;;GER;;;',
      `PNMELDUNG:Muster, Lea;0;2;W;2011;;;${nationen};`,
    );
    expect(codes(lines)).toEqual(field === null ? [] : [['conditional-field-required', field]]);
  });
});

describe('Listart', () => {
  it('wird in der Schreibweise der Spezifikation geschrieben', () => {
    const records = recordsOf([
      LINES[0]!.replace('Vereinsmelde', 'VEREINSMELDE'),
      ...LINES.slice(1),
    ]);
    expect(writeVereinsmeldeliste(records)).toBe(toText(LINES));
    expect(writeVereinsmeldelistePreservingDefects(records).text).toBe(toText(LINES));
  });

  it('wird nicht stillschweigend aus einer anderen Listart', () => {
    const records = recordsOf(LINES).map((r) =>
      r.element === 'FORMAT'
        ? { ...r, values: { ...r.values, listart: 'Vereinsergebnisliste' } }
        : r,
    );
    expect(() => writeVereinsmeldeliste(records)).toThrow(DsvWriteError);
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

  const ABSCHNITT = 'ABSCHNITT:1;10.05.2026;09:00;;';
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
    [
      'ausländischer Verein mit deutschem Verband',
      VEREIN,
      VEREIN.replace('1234;10;GER', '0;17;AUT'),
      'landesschwimmverband',
    ],
    [
      'ausländischer Verein mit Kennzahl',
      VEREIN,
      VEREIN.replace('1234;10;GER', '1234;0;AUT'),
      'vereinskennzahl',
    ],
    [
      'ausländischer Verein als Auswahl',
      VEREIN,
      VEREIN.replace('1234;10;GER', '0;99;AUT'),
      'landesschwimmverband',
    ],
    [
      'deutscher Verein mit Verband 0',
      VEREIN,
      VEREIN.replace(';10;', ';0;'),
      'landesschwimmverband',
    ],
    ['Abschnitt im Jahr 26', ABSCHNITT, ABSCHNITT.replace('2026', '0026'), 'abschnittsdatum'],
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
    ['ausländischer Verein', VEREIN.replace('1234;10;GER', '0;0;NED')],
    ['deutscher Verein ausserhalb des DSV', VEREIN.replace('1234', '0')],
    ['deutscher Verein ausserhalb des DSV ohne Verband', VEREIN.replace('1234;10', '0;0')],
    ['Auswahl mit eigener Kennzahl', VEREIN.replace('1234;10', '0100;99')],
    ['Auswahl mit der Nummer ihres Verbands', VEREIN.replace('1234;10', '1800;18')],
    ['Auswahl ohne eigene Kennzahl', VEREIN.replace('1234;10', '0;99')],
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
