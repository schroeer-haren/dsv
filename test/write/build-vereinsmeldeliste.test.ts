import { describe, expect, it } from 'vitest';
import type { Diagnostic } from '../../src/diagnostics/types.js';
import { projectVereinsmeldeliste } from '../../src/document/vereinsmeldeliste.js';
import { parseVereinsmeldeliste } from '../../src/parse/parse-vereinsmeldeliste.js';
import type { VereinsmeldungInput } from '../../src/write/build-vereinsmeldeliste.js';
import { buildVereinsmeldeliste } from '../../src/write/build-vereinsmeldeliste.js';
import { DsvWriteError } from '../../src/write/write-error.js';

/** Eine Meldung mit allem, was ein Verein schickt — von Grund auf gebaut. */
const MELDUNG: VereinsmeldungInput = {
  erzeuger: { software: 'Test', version: '1.0', kontakt: 'info@example.org' },
  veranstaltung: {
    bezeichnung: 'Testwettkampf',
    ort: 'Köln',
    bahnlaenge: '25',
    zeitmessung: 'HANDZEIT',
  },
  abschnitte: [
    { nummer: 1, datum: { day: 9, month: 1, year: 2027 }, anfangszeit: 9 * 60 },
    {
      nummer: 2,
      datum: { day: 9, month: 1, year: 2027 },
      anfangszeit: 90,
      relativeAngabe: true,
    },
  ],
  wettkaempfe: [
    {
      nummer: 1,
      art: 'V',
      abschnittsnr: 1,
      anzahlStarter: 1,
      einzelstrecke: 100,
      technik: 'F',
      ausuebung: 'GL',
      geschlecht: 'W',
    },
    {
      nummer: 2,
      art: 'E',
      abschnittsnr: 2,
      anzahlStarter: 4,
      einzelstrecke: 50,
      technik: 'L',
      ausuebung: 'GL',
      geschlecht: 'X',
    },
  ],
  verein: {
    bezeichnung: 'SV Test',
    kennzahl: '0123',
    landesschwimmverband: 10,
    nationenkuerzel: 'GER',
    lastschrift: true,
  },
  ansprechpartner: { name: 'Muster, Max', land: 'GER', email: 'max@example.org' },
  kampfrichter: [
    {
      nummer: 1,
      name: 'Muster, Rita',
      kampfrichtergruppe: 'WKR',
      geschlecht: 'W',
      einsaetze: [{ abschnittsnummer: 1 }, { abschnittsnummer: 2, einsatzwunsch: 'ZN' }],
    },
  ],
  trainer: [{ nummer: 1, name: 'Muster, Tom', geschlecht: 'M' }],
  personen: [
    {
      veranstaltungsId: 11,
      name: 'Müster, Mia',
      dsvId: 100001,
      geschlecht: 'W',
      jahrgang: 2010,
      nummerTrainer: 1,
      nationalitaeten: ['GER', 'POL'],
      handicap: { startklasse: 'S9', startklasseBrust: 'SB8', startklasseLagen: 'SM9' },
      starts: [{ wettkampfnr: 1, meldezeit: 6102 }],
    },
    // Reiner Staffelschwimmer ohne bekannte DSV-ID.
    { veranstaltungsId: 12, name: 'Muster, Ben', geschlecht: 'M', jahrgang: 2009 },
  ],
  staffeln: [
    {
      veranstaltungsId: 90,
      nummerDerMannschaft: 1,
      wertungsklasseTyp: 'JG',
      mindestJgAk: '2009',
      maximalJgAk: '2010',
      name: 'Team A',
      starts: [
        {
          wettkampfnr: 2,
          personen: [
            { veranstaltungsId: 12, startnummer: 1 },
            { veranstaltungsId: 11, startnummer: 2 },
          ],
        },
      ],
    },
  ],
};

const EXPECTED = [
  'FORMAT:Vereinsmeldeliste;8;',
  'ERZEUGER:Test;1.0;info@example.org;',
  'VERANSTALTUNG:Testwettkampf;Köln;25;HANDZEIT;',
  'ABSCHNITT:1;09.01.2027;09:00;;',
  'ABSCHNITT:2;09.01.2027;01:30;J;',
  'WETTKAMPF:1;V;1;1;100;F;GL;W;;;',
  'WETTKAMPF:2;E;2;4;50;L;GL;X;;;',
  'VEREIN:SV Test;0123;10;GER;J;',
  'ANSPRECHPARTNER:Muster, Max;;;;GER;;;max@example.org;',
  'KARIMELDUNG:1;Muster, Rita;WKR;W;',
  'KARIABSCHNITT:1;1;;',
  'KARIABSCHNITT:1;2;ZN;',
  'TRAINER:1;Muster, Tom;M;',
  'PNMELDUNG:Müster, Mia;100001;11;W;2010;;1;GER;POL;;',
  'HANDICAP:11;;;S9;SB8;SM9;;',
  'STARTPN:11;1;00:01:01,02;',
  'PNMELDUNG:Muster, Ben;0;12;M;2009;;;;;;',
  'STMELDUNG:1;90;JG;2009;2010;Team A;',
  'STARTST:90;2;;',
  'STAFFELPERSON:90;2;12;1;',
  'STAFFELPERSON:90;2;11;2;',
  'DATEIENDE',
];

function errorsOf(meldung: VereinsmeldungInput): readonly Diagnostic[] {
  try {
    buildVereinsmeldeliste(meldung, { version: 8 });
  } catch (error) {
    expect(error).toBeInstanceOf(DsvWriteError);
    return (error as DsvWriteError).diagnostics;
  }
  return expect.unreachable('das Schreiben hätte scheitern müssen');
}

const mia = MELDUNG.personen![0]!;
const ben = MELDUNG.personen![1]!;

describe('buildVereinsmeldeliste', () => {
  it('schreibt DSV8 in der Reihenfolge des Beispiels der Spezifikation', () => {
    expect(buildVereinsmeldeliste(MELDUNG, { version: 8 })).toBe(`${EXPECTED.join('\r\n')}\r\n`);
  });

  it('schreibt DSV7 ohne die Felder, die es erst ab DSV8 gibt', () => {
    const lines = buildVereinsmeldeliste(MELDUNG, { version: 7, eol: '\n' }).split('\n');

    expect(lines).toContain('FORMAT:Vereinsmeldeliste;7;');
    expect(lines).toContain('VEREIN:SV Test;0123;10;GER;');
    expect(lines).toContain('KARIMELDUNG:1;Muster, Rita;WKR;');
    expect(lines).toContain('TRAINER:1;Muster, Tom;');
  });

  it('ergibt eine Datei, die ohne Befund wieder gelesen und aufgelöst wird', () => {
    const { document, diagnostics } = parseVereinsmeldeliste(
      buildVereinsmeldeliste(MELDUNG, { version: 8 }),
    );
    const projected = projectVereinsmeldeliste(document);

    expect(diagnostics).toEqual([]);
    expect(projected.diagnostics).toEqual([]);
    expect(projected.graph.personById.get(11)?.trainer?.name).toBe('Muster, Tom');
    expect(projected.graph.staffelById.get(90)?.personen).toHaveLength(2);
  });

  it('nennt zu jedem Befund die Stelle in der Eingabe', () => {
    const errors = errorsOf({
      ...MELDUNG,
      personen: [mia, { ...ben, jahrgang: 9, starts: [{ wettkampfnr: 1 }, { wettkampfnr: 77 }] }],
    });

    expect(errors.map((d) => [d.code, d.data?.['path']])).toEqual([
      ['invalid-value', 'personen[1]'],
      ['dangling-reference', 'personen[1].starts[1]'],
    ]);
  });

  it('nennt die Stelle auch bei einem eingeschleusten Zeilenumbruch', () => {
    const errors = errorsOf({
      ...MELDUNG,
      staffeln: [{ ...MELDUNG.staffeln![0]!, name: 'Team;\r\nSTARTPN:12;1;' }],
    });

    expect(errors).toHaveLength(1);
    expect(errors[0]?.data).toMatchObject({ field: 'nameDerStaffel', path: 'staffeln[0]' });
  });

  /** Eingabe mit Feldern, die der Typ nicht kennt — wie aus einem `map`. */
  const untyped = (over: object): VereinsmeldungInput => ({ ...MELDUNG, ...over });
  const relay = MELDUNG.staffeln![0]!;
  const extra = { zuviel: 1 };

  it.each<[string, VereinsmeldungInput, string]>([
    [
      'meldzeit statt meldezeit',
      untyped({ personen: [{ ...mia, starts: [{ wettkampfnr: 1, meldzeit: 6102 }] }] }),
      'personen[0].starts[0].meldzeit',
    ],
    [
      'start statt starts bei der Person',
      untyped({ personen: [{ ...ben, start: [{ wettkampfnr: 1 }] }] }),
      'personen[0].start',
    ],
    [
      'start statt starts bei der Staffel, die Pflichtliste fehlt',
      untyped({ staffeln: [{ ...relay, starts: undefined, start: relay.starts }] }),
      'staffeln[0].start',
    ],
    [
      'wettkampf statt wettkaempfe, die Pflichtliste fehlt',
      untyped({ wettkaempfe: undefined, wettkampf: MELDUNG.wettkaempfe }),
      'wettkampf',
    ],
    ['Erzeuger', untyped({ erzeuger: { ...MELDUNG.erzeuger, ...extra } }), 'erzeuger.zuviel'],
    [
      'Veranstaltung',
      untyped({ veranstaltung: { ...MELDUNG.veranstaltung, ...extra } }),
      'veranstaltung.zuviel',
    ],
    [
      'Abschnitt',
      untyped({ abschnitte: [{ ...MELDUNG.abschnitte[0], ...extra }] }),
      'abschnitte[0].zuviel',
    ],
    [
      'Datum',
      untyped({ abschnitte: [{ nummer: 1, datum: { day: 1, month: 1, year: 2027, ...extra } }] }),
      'abschnitte[0].datum.zuviel',
    ],
    [
      'Wettkampf',
      untyped({ wettkaempfe: [{ ...MELDUNG.wettkaempfe[0], ...extra }] }),
      'wettkaempfe[0].zuviel',
    ],
    [
      'Qualifikation',
      untyped({ wettkaempfe: [{ qualifikationAus: { nummer: 1, art: 'V', ...extra } }] }),
      'wettkaempfe[0].qualifikationAus.zuviel',
    ],
    ['Verein', untyped({ verein: { ...MELDUNG.verein, ...extra } }), 'verein.zuviel'],
    [
      'Ansprechpartner',
      untyped({ ansprechpartner: { ...MELDUNG.ansprechpartner, ...extra } }),
      'ansprechpartner.zuviel',
    ],
    [
      'Kampfrichter',
      untyped({ kampfrichter: [{ ...MELDUNG.kampfrichter![0], ...extra }] }),
      'kampfrichter[0].zuviel',
    ],
    [
      'Einsatz',
      untyped({ kampfrichter: [{ einsaetze: [{ abschnittsnummer: 1, ...extra }] }] }),
      'kampfrichter[0].einsaetze[0].zuviel',
    ],
    ['Trainer', untyped({ trainer: [{ ...MELDUNG.trainer![0], ...extra }] }), 'trainer[0].zuviel'],
    [
      'Handicap',
      untyped({ personen: [{ ...mia, handicap: { ...mia.handicap, ...extra } }] }),
      'personen[0].handicap.zuviel',
    ],
    [
      'Staffelstart',
      untyped({ staffeln: [{ ...relay, starts: [{ wettkampfnr: 2, ...extra }] }] }),
      'staffeln[0].starts[0].zuviel',
    ],
    [
      'Staffelperson',
      untyped({
        staffeln: [
          {
            ...relay,
            starts: [{ wettkampfnr: 2, personen: [{ veranstaltungsId: 11, platz: 1 }] }],
          },
        ],
      }),
      'staffeln[0].starts[0].personen[0].platz',
    ],
  ])('weist ein unbekanntes Feld ab: %s', (_name, meldung, path) => {
    const errors = errorsOf(meldung);
    expect(errors.map((d) => [d.code, d.data?.['path']])).toEqual([['unknown-field', path]]);
    expect(path.endsWith(String(errors[0]?.data?.['field']))).toBe(true);
  });

  it('stört sich nicht an einem unbekannten Feld ohne Wert', () => {
    const meldung = untyped({ zuviel: undefined });
    expect(buildVereinsmeldeliste(meldung, { version: 8 })).toBe(`${EXPECTED.join('\r\n')}\r\n`);
  });

  it.each(['Z', 'F', 'A', 'N'])('nimmt keinen Wettkampf der Art %s an', (art) => {
    const errors = errorsOf(
      untyped({
        wettkaempfe: [...MELDUNG.wettkaempfe, { ...MELDUNG.wettkaempfe[0], nummer: 101, art }],
      }),
    );
    expect(errors.map((d) => [d.code, d.data?.['path'], d.data?.['value']])).toEqual([
      ['invalid-enum-value', 'wettkaempfe[2].art', art],
    ]);
  });

  it.each([
    [undefined, 'missing-required-field'],
    [null, 'missing-required-field'],
    ['', 'invalid-value'],
    [' ', 'invalid-value'],
    ['4', 'invalid-value'],
    [0, 'invalid-value'],
    [-1, 'invalid-value'],
    [1.5, 'invalid-value'],
    [Number.NaN, 'invalid-value'],
  ])('verlangt anzahlStarter als ganze Zahl ab 1: %j', (anzahl, code) => {
    const errors = errorsOf(
      untyped({
        wettkaempfe: MELDUNG.wettkaempfe.map((w, i) =>
          i === 0 ? { ...w, anzahlStarter: anzahl } : w,
        ),
      }),
    );
    expect(errors.map((d) => [d.code, d.data?.['path']])).toEqual([
      [code, 'wettkaempfe[0].anzahlStarter'],
    ]);
  });

  it.each(['N', 'J', '', 'false', 0, 1, null])('hält %j nicht für ein Ja oder Nein', (value) => {
    const errors = errorsOf(
      untyped({
        verein: { ...MELDUNG.verein, lastschrift: value },
        abschnitte: MELDUNG.abschnitte.map((a) => ({ ...a, relativeAngabe: value })),
      }),
    );
    expect(errors.map((d) => [d.code, d.data?.['path']])).toEqual([
      ['invalid-value', 'abschnitte[0].relativeAngabe'],
      ['invalid-value', 'abschnitte[1].relativeAngabe'],
      ['invalid-value', 'verein.lastschrift'],
    ]);
  });

  it('schreibt true und false als J und N', () => {
    const mit = (lastschrift: boolean): string =>
      buildVereinsmeldeliste(
        { ...MELDUNG, verein: { ...MELDUNG.verein, lastschrift } },
        { version: 8 },
      );
    expect(mit(true)).toContain('VEREIN:SV Test;0123;10;GER;J;');
    expect(mit(false)).toContain('VEREIN:SV Test;0123;10;GER;N;');
  });

  it('weist ein zweistelliges Jahr ab, statt 0027 zu schreiben', () => {
    const errors = errorsOf(
      untyped({
        abschnitte: [{ ...MELDUNG.abschnitte[0], datum: { day: 9, month: 1, year: 27 } }],
      }),
    );
    expect(errors.some((d) => d.data?.['field'] === 'abschnittsdatum')).toBe(true);
  });

  it('sammelt alle Werte, die sich nicht darstellen lassen', () => {
    const errors = errorsOf({
      ...MELDUNG,
      abschnitte: [{ nummer: 1, datum: { day: 31, month: 2, year: 2027 }, anfangszeit: 1440 }],
      personen: [
        {
          ...mia,
          nationalitaeten: ['GER', 'POL', 'UKR', 'AUT'],
          starts: [{ wettkampfnr: 1, meldezeit: -1 }],
        },
      ],
    });

    expect(errors.map((d) => d.data?.['path'])).toEqual([
      'abschnitte[0].datum',
      'abschnitte[0].anfangszeit',
      'personen[0].nationalitaeten',
      'personen[0].starts[0].meldezeit',
    ]);
  });

  it('weist eine Zahl zurück, die keine ist', () => {
    const errors = errorsOf({ ...MELDUNG, personen: [mia, { ...ben, jahrgang: Number.NaN }] });
    expect(errors).toContainEqual(
      expect.objectContaining({
        code: 'invalid-value',
        data: expect.objectContaining({ field: 'jahrgang', path: 'personen[1]' }) as unknown,
      }),
    );
  });
});
