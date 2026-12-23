// Vereinsmeldung bauen, schreiben und wieder lesen, dazu der Vergleich mit 1.2.0.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import * as v1 from 'dsv-1';

import {
  check,
  DsvDocument,
  index,
  isDsvError,
  read,
  unpack,
  write,
  Zeit,
} from '@schroeer-haren/dsv';
import type { DiagnosticCode, Input, Vereinsmeldeliste } from '@schroeer-haren/dsv';

const fixtures = new URL('../../test/fixtures/', import.meta.url);
const synth = readFileSync(new URL('synth/vereinsmeldung.dsv8', fixtures), 'utf8');

/** 9.4 ohne Ausschreibung: Abschnitte und Wettkämpfe von Hand. */
const meldung = {
  listenart: 'Vereinsmeldeliste',
  erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
  veranstaltung: {
    bezeichnung: 'Neujahrsschwimmen',
    ort: 'Haren',
    bahnlaenge: '25',
    zeitmessung: 'automatisch',
  },
  abschnitte: [
    { nummer: 1, datum: '2027-01-10', anfangszeit: '09:00', relativ: false },
    { nummer: 2, datum: '2027-01-10', anfangszeit: '00:30', relativ: true },
  ],
  wettkaempfe: [
    {
      nummer: 1,
      art: 'entscheidung',
      abschnitt: 1,
      strecke: { starter: 1, meter: 50 },
      technik: 'freistil',
      ausuebung: 'ganze-lage',
      geschlecht: 'weiblich',
    },
    {
      nummer: 12,
      art: 'entscheidung',
      abschnitt: 2,
      strecke: { starter: 4, meter: 50 },
      technik: 'freistil',
      ausuebung: 'ganze-lage',
      geschlecht: 'weiblich',
    },
  ],
  verein: { name: 'SV Musterstadt', kennzahl: '0123', landesverband: 9, nation: 'GER' },
  ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  kampfrichter: [
    {
      nummer: 1,
      name: 'Meier, Jan',
      gruppe: 'wettkampfrichter',
      einsaetze: [{ abschnitt: 1 }, { abschnitt: 2, wunsch: 'starter' }],
    },
  ],
  trainer: [{ nummer: 1, name: 'Coach, Kai' }],
  personen: [
    {
      id: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'weiblich',
      jahrgang: 2012,
      trainer: 1,
      nationen: ['GER'],
      starts: [{ wettkampf: 1, meldezeit: Zeit.parse('32,10') }],
    },
    { id: 2, name: 'Berg, Mia', dsvId: null, geschlecht: 'weiblich', jahrgang: 2012 },
    { id: 3, name: 'Lang, Ida', geschlecht: 'weiblich', jahrgang: 2013 },
    { id: 4, name: 'Kurz, Eva', geschlecht: 'weiblich', jahrgang: 2013 },
  ],
  staffeln: [
    {
      id: 5,
      mannschaft: 1,
      klasse: { typ: 'jahrgang', von: 2012, bis: 2013 },
      starts: [
        {
          wettkampf: 12,
          meldezeit: Zeit.parse('2:18,40'),
          besetzung: [1, 2, 3, 4].map((person, i) => ({ position: i + 1, person })),
        },
      ],
    },
  ],
} satisfies Input<Vereinsmeldeliste>;

const tag = { day: 10, month: 1, year: 2027 };
const freistil = {
  art: 'E',
  einzelstrecke: 50,
  technik: 'F',
  ausuebung: 'GL',
  geschlecht: 'W',
} as const;

/** Dieselbe Meldung für `buildVereinsmeldeliste` aus 1.2.0. */
const alt: v1.VereinsmeldungInput = {
  erzeuger: meldung.erzeuger,
  veranstaltung: { ...meldung.veranstaltung, bahnlaenge: '25', zeitmessung: 'AUTOMATISCH' },
  abschnitte: [
    { nummer: 1, datum: tag, anfangszeit: 540, relativeAngabe: false },
    { nummer: 2, datum: tag, anfangszeit: 30, relativeAngabe: true },
  ],
  wettkaempfe: [
    { nummer: 1, abschnittsnr: 1, anzahlStarter: 1, ...freistil },
    { nummer: 12, abschnittsnr: 2, anzahlStarter: 4, ...freistil },
  ],
  verein: {
    bezeichnung: 'SV Musterstadt',
    kennzahl: '0123',
    landesschwimmverband: 9,
    nationenkuerzel: 'GER',
  },
  ansprechpartner: meldung.ansprechpartner,
  kampfrichter: [
    {
      nummer: 1,
      name: 'Meier, Jan',
      kampfrichtergruppe: 'WKR',
      einsaetze: [{ abschnittsnummer: 1 }, { abschnittsnummer: 2, einsatzwunsch: 'STA' }],
    },
  ],
  trainer: [{ nummer: 1, name: 'Coach, Kai' }],
  personen: [
    {
      veranstaltungsId: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'W',
      jahrgang: 2012,
      nummerTrainer: 1,
      nationalitaeten: ['GER'],
      starts: [{ wettkampfnr: 1, meldezeit: 3210 }],
    },
    { veranstaltungsId: 2, name: 'Berg, Mia', geschlecht: 'W', jahrgang: 2012 },
    { veranstaltungsId: 3, name: 'Lang, Ida', geschlecht: 'W', jahrgang: 2013 },
    { veranstaltungsId: 4, name: 'Kurz, Eva', geschlecht: 'W', jahrgang: 2013 },
  ],
  staffeln: [
    {
      veranstaltungsId: 5,
      nummerDerMannschaft: 1,
      wertungsklasseTyp: 'JG',
      mindestJgAk: '2012',
      maximalJgAk: '2013',
      starts: [
        {
          wettkampfnr: 12,
          meldezeit: 13840,
          personen: [1, 2, 3, 4].map((id, i) => ({ veranstaltungsId: id, startnummer: i + 1 })),
        },
      ],
    },
  ],
};

await test('Dieselben Bytes wie buildVereinsmeldeliste', () => {
  for (const version of [7, 8] as const) {
    const datei = write(meldung, { version });
    assert.equal(datei.text, v1.buildVereinsmeldeliste(alt, { version, eol: '\r\n' }));
    assert.equal(datei.name, `2027-01-10-Haren-SVMusterstadt-Me.DSV${String(version)}`);
  }
});

/** Der Code des `DsvError`, den die Aktion wirft. */
function codeOf(action: () => unknown): string | undefined {
  try {
    action();
  } catch (error) {
    if (isDsvError(error)) return error.code;
    throw error;
  }
  return undefined;
}

await test('Packen und wieder lesen', () => {
  const datei = write(meldung, { version: 8 });
  const { name, bytes } = datei.pack();
  assert.equal(name, '2027-01-10-Haren-SVMusterstadt-Me.DSV8z');
  assert.deepEqual(read(bytes), { name: datei.name, ...read(datei.text) });
  assert.deepEqual(unpack(bytes), { name: datei.name, text: datei.text });
  assert.deepEqual(unpack(datei.text), { text: datei.text });
  const document = DsvDocument.parse(bytes);
  assert.equal(document.name, datei.name);
  assert.equal(document.text, datei.text);
  document.setField(2, 'software', 'Neu');
  assert.match(document.text, /^ERZEUGER:Neu;/m);
  assert.equal(DsvDocument.parse(datei.text).name, undefined);
  // Auch als Nachricht an einen Worker, dann ohne die Methode.
  assert.equal(structuredClone(datei).text, datei.text);

  const packOld = (): unknown => write(meldung, { version: 7 }).pack();
  assert.equal(codeOf(packOld), 'not-packable');
  const readLimited = (): unknown => read(bytes, { maxBytes: 100 });
  assert.equal(codeOf(readLimited), 'too-large');
  const readPlain = (): unknown => read(datei.text, { maxBytes: 100 });
  assert.equal(codeOf(readPlain), 'too-large');
  const readPart = (): unknown => read(bytes.subarray(0, 200));
  assert.equal(codeOf(readPart), 'archive-damaged');
  // Das Kennzeichen für ein Kennwort steht im Verzeichnis am Ende, 8 Bytes hinter dessen Beginn.
  const encrypted = bytes.slice();
  const directory = new DataView(bytes.buffer).getUint32(bytes.length - 6, true);
  encrypted[directory + 8] = 1;
  for (const open of [read, unpack, DsvDocument.parse]) {
    assert.equal(
      codeOf(() => open(encrypted)),
      'archive-encrypted',
    );
    assert.equal(
      codeOf(() => open(bytes, { maxBytes: 100 })),
      'too-large',
    );
  }
});

await test('Fehler beim Lesen nennen Wert und Zeile als Feld', () => {
  const fail = (text: string | Uint8Array): unknown => {
    try {
      return read(text, { expect: 'Vereinsmeldeliste' });
    } catch (error) {
      if (!isDsvError(error)) throw error;
      const { code, line, value, expected } = error;
      return { code, line, value, expected };
    }
  };
  const nothing = { line: undefined, value: undefined, expected: undefined };
  assert.deepEqual(fail('FORMAT:Vereinsmeldeliste;6;'), {
    ...nothing,
    code: 'unsupported-version',
    value: '6',
    expected: '7, 8',
  });
  assert.deepEqual(fail('FORMAT:Vereinsergebnisliste;8;'), {
    ...nothing,
    code: 'wrong-listenart',
    value: 'Vereinsergebnisliste',
    expected: 'Vereinsmeldeliste',
  });
  assert.deepEqual(fail(Uint8Array.of(97, 10, 255)), {
    ...nothing,
    code: 'invalid-encoding',
    line: 2,
  });
});

await test('Sätze nennen fremden Text nur gekürzt', () => {
  const name = 'Mustermann, Max geb. 2012 '.repeat(100);
  const found = (action: () => unknown): string => {
    try {
      action();
    } catch (error) {
      if (isDsvError(error)) return error.message;
      throw error;
    }
    return '';
  };
  const [person] = meldung.personen;
  const personen = [{ ...person, dsvId: name }] as unknown as typeof meldung.personen;
  for (const message of [
    found(() => read(`FORMAT:${name};8;`)),
    found(() => Zeit.parse(name)),
    found(() => write({ ...meldung, personen }, { version: 8 })),
  ]) {
    assert.match(message, /Mustermann/);
    assert.ok(message.length < 200, message);
  }
});

await test('Ein Kommentar am Wettkampf kommt hin und zurück', () => {
  const mit = (kommentar: string): Input<Vereinsmeldeliste> => ({
    ...meldung,
    wettkaempfe: meldung.wettkaempfe.map((wettkampf, i) =>
      i === 0 ? { ...wettkampf, kommentar } : wettkampf,
    ),
  });
  const { text } = write(mit(' 25 m Brustlage '), { version: 8 });
  assert.match(text, /^WETTKAMPF:1;E;1;1;50;F;GL;W;;; \(\* 25 m Brustlage \*\)\r$/m);
  const { liste, complete } = read(text, { expect: 'Vereinsmeldeliste' });
  assert.ok(complete);
  assert.equal(liste.wettkaempfe[0]?.kommentar, '25 m Brustlage');
  assert.equal(liste.wettkaempfe[1]?.kommentar, undefined);
  assert.equal(write(mit(' '), { version: 8 }).text, write(meldung, { version: 8 }).text);
  for (const kommentar of ['a; b', 'a *) b', '(* a', 'a\nb']) {
    assert.deepEqual(rejected(mit(kommentar)), [
      ['forbidden-character', 'wettkaempfe[0].kommentar'],
    ]);
  }
});

await test('Alle Formfehler auf einmal, dazu die fachlichen', () => {
  const [person, ...personen] = meldung.personen;
  const kaputt = {
    ...meldung,
    verein: { ...meldung.verein, kennzahl: '12' },
    abschnitte: [{ ...meldung.abschnitte[0], nummer: Number.NaN }, meldung.abschnitte[1]],
    ansprechpartner: { name: 'Meier, Anna', email: 5, mail: 'x' },
    personen: [
      { ...person, id: new Date() },
      { ...personen[0], jahrgang: 1850 },
    ],
  };
  const stellen = [
    ['invalid-input', 'abschnitte[0].nummer'],
    ['invalid-input', 'personen[0].id'],
    ['invalid-input', 'verein.kennzahl'],
    ['invalid-input', 'ansprechpartner.email'],
    ['invalid-input', 'ansprechpartner.mail'],
    ['implausible-value', 'personen[1].jahrgang'],
  ];
  const sorted = (list: unknown[]): unknown[] => list.map(String).toSorted();
  assert.deepEqual(sorted(rejected(kaputt)), sorted(stellen));
  assert.throws(
    () => check(kaputt as unknown as Input<Vereinsmeldeliste>, { version: 8, language: 'de' }),
    (error) =>
      isDsvError(error) &&
      error.message ===
        'abschnitte[0].nummer: NaN ist keine endliche Zahl. Dazu 5 weitere Fehler.' &&
      error.diagnostics.every(({ dataLost }) => !dataLost),
  );
  const viele = Array.from({ length: 80 }, () => ({ ...person, id: Number.NaN }));
  assert.equal(rejected({ ...meldung, personen: viele }).length, 51);
  assert.equal(rejected({ ...meldung, personen: viele }).at(-1)?.[0], 'too-many-diagnostics');
});

await test('Nachmelden und Nachschlagen', () => {
  const { liste, version } = read(write(meldung, { version: 8 }).text, {
    expect: 'Vereinsmeldeliste',
  });
  const pia = {
    id: 6,
    name: 'Neu, Pia',
    geschlecht: 'weiblich',
    jahrgang: 2012,
    starts: [{ wettkampf: 1 }],
  } as const;
  const datei = write(
    { ...liste, personen: [...liste.personen, pia] },
    { version, sequenceNumber: 2 },
  );
  assert.equal(datei.name, '2027-01-10-Haren2-SVMusterstadt-Me.DSV8');

  const nachschlag = index(read(datei.text, { expect: 'Vereinsmeldeliste' }).liste);
  const namen = nachschlag.starts(1).map(({ person }) => person.name);
  assert.deepEqual(namen, ['Schmidt, Lea', 'Neu, Pia']);
  const [staffel] = nachschlag.staffeln(12);
  const besetzung = staffel?.start.besetzung.map(({ person }) => nachschlag.person(person)?.name);
  assert.deepEqual(besetzung, ['Schmidt, Lea', 'Berg, Mia', 'Lang, Ida', 'Kurz, Eva']);
  assert.equal(nachschlag.trainer(1)?.name, 'Coach, Kai');
  assert.equal(nachschlag.wettkampf(12)?.strecke.starter, 4);
});

/** Code und Pfad je Befund, mit dem `write` ablehnt. */
function rejected(liste: unknown): [DiagnosticCode, string | undefined][] {
  try {
    write(liste as Input<Vereinsmeldeliste>, { version: 8 });
  } catch (error) {
    if (isDsvError(error)) {
      const codes = error.diagnostics.map(({ code }) => code);
      assert.equal(codes.includes('checks-skipped'), error.code === 'invalid-input');
      return error.diagnostics
        .filter(({ code }) => code !== 'checks-skipped')
        .map(({ code, path }) => [code, path]);
    }
    throw error;
  }
  return [];
}

await test('Falsche Eingaben nennen ihre Stelle', () => {
  const verein = (angaben: object): object => ({
    ...meldung,
    verein: { ...meldung.verein, ...angaben },
  });
  assert.deepEqual(rejected(verein({ lastschrift: true })), []);
  // Der Text „N“ wäre für JavaScript wahr.
  for (const lastschrift of ['N', 1]) {
    assert.deepEqual(rejected(verein({ lastschrift })), [['invalid-input', 'verein.lastschrift']]);
  }
  // Als Zahl verlöre die Kennzahl ihre führende Null.
  assert.deepEqual(rejected(verein({ kennzahl: 100 })), [['invalid-input', 'verein.kennzahl']]);
  // Ein Verein aus einem Landesverband hat eine Kennzahl; ohne Verband geht es auch ohne sie.
  const fehlt = [['conditional-field-required', 'verein.kennzahl']];
  assert.deepEqual(rejected(verein({ kennzahl: '0' })), fehlt);
  assert.deepEqual(rejected(verein({ kennzahl: undefined })), fehlt);
  assert.deepEqual(rejected(verein({ kennzahl: '0', landesverband: 0 })), []);
  assert.deepEqual(rejected(verein({ kennzahl: undefined, landesverband: 99 })), []);
  // Ein Tippfehler ergäbe sonst still eine Meldung ohne Zeit.
  const [person] = meldung.personen;
  const tippfehler = { ...person, starts: [{ wettkampf: 1, meldzeit: 3210 }] };
  assert.deepEqual(rejected({ ...meldung, personen: [tippfehler] }), [
    ['invalid-input', 'personen[0].starts[0].meldzeit'],
  ]);
  assert.deepEqual(rejected({ ...meldung, listenart: null }), [['invalid-input', 'listenart']]);
  assert.deepEqual(rejected({ ...meldung, trainer: { nummer: 1 } }), [
    ['invalid-input', 'trainer'],
  ]);
  const falsch = { ...person, starts: [{ wettkampf: 12 }] };
  assert.deepEqual(rejected({ ...meldung, personen: [falsch, ...meldung.personen.slice(1)] }), [
    ['start-type-mismatch', 'personen[0].starts[0].wettkampf'],
  ]);
});

await test('Fehlertexte nennen den Weg zur richtigen Eingabe', () => {
  const [person] = meldung.personen;
  const text = (liste: object): string => {
    try {
      write(liste as Input<Vereinsmeldeliste>, { version: 8, language: 'de' });
    } catch (error) {
      if (isDsvError(error)) return error.message;
      throw error;
    }
    return '';
  };
  const mitStart = (meldezeit: unknown): object => ({
    ...meldung,
    personen: [{ ...person, starts: [{ wettkampf: 1, meldezeit }] }],
  });
  const verein = { ...meldung.verein, kennzahl: 100 };
  assert.equal(
    text({ ...meldung, verein }),
    "verein.kennzahl: 100 passt nicht, erwartet: als Text angeben, zum Beispiel '0100'",
  );
  assert.match(text(mitStart('1:02,45')), /personen\[0\]\.starts\[0\]\.meldezeit: .*Zeit\.parse/);
  assert.match(text(mitStart(Number.NaN)), /meldezeit: NaN ist keine endliche Zahl$/);
  assert.match(
    text({ ...meldung, personen: [{ ...person, dsvId: '123456' }] }),
    /personen\[0\]\.dsvId: "123456" passt nicht, erwartet: eine Zahl/,
  );
});

await test('Echte Meldelisten schreiben beide Fassungen gleich', () => {
  const folder = new URL('real/', fixtures);
  // Die Reihenfolge der Zeilen bestimmt hier das Modell. Eine Meldezeit aus Nullen heißt
  // dasselbe wie keine.
  const lines = (written: string): string[] =>
    written
      .split('\r\n')
      .map((line) => line.replace(/^(START\w\w:\d+;\d+;)00:00:00,00;$/, '$1;'))
      .toSorted();
  let count = 0;
  for (const name of readdirSync(folder)) {
    const text = readFileSync(new URL(name, folder), 'utf8');
    if (v1.parseDsv(text).document.listenart !== 'Vereinsmeldeliste') continue;
    count++;
    const { document } = v1.parseVereinsmeldeliste(text);
    const { liste } = read(text, { expect: 'Vereinsmeldeliste' });
    for (const version of [7, 8] as const) {
      const records = document.records.map((record) =>
        record.element === 'FORMAT'
          ? { ...record, values: { ...record.values, version: String(version) } }
          : record,
      );
      const expected = v1.writeVereinsmeldeliste(records, { eol: '\r\n' });
      assert.deepEqual(lines(write(liste, { version }).text), lines(expected), name);
    }
  }
  assert.equal(count, 34);
});

/**
 * Steht die zweite Nationalität ohne die erste da, rückt sie beim Lesen mit Warnung auf. 1.2.0
 * lehnt das beim Schreiben ab.
 */
const NATIONENLUECKE = /^PNMELDUNG:(?:[^;]*;){7}(?:;[^;]+;|[^;]*;;[^;]+;)/m;

await test('Eine Lücke in den Nationalitäten schließt sich, mit Warnung', () => {
  const text = synth.replace(';2;M;2007;;;;;;', ';2;M;2007;;;;GER;;');
  assert.match(text, NATIONENLUECKE);
  assert.throws(() => v1.writeVereinsmeldeliste(v1.parseVereinsmeldeliste(text).document.records));
  const { liste, version, diagnostics } = read(text, { expect: 'Vereinsmeldeliste' });
  const codes = diagnostics.map(({ code, field }) => `${code} ${field ?? ''}`);
  assert.ok(codes.includes('conditional-field-required nationalitaet1'));
  assert.deepEqual(liste.personen[1]?.nationen, ['GER']);
  assert.match(write(liste, { version }).text, /;2;M;2007;;;GER;;;/);
});

await test('Was 1.2.0 ablehnt, lehnt auch Version 2 ab', () => {
  let state = 7;
  const random = (max: number): number => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return Math.floor((state / 2 ** 32) * max);
  };
  const values = [
    ...['', '0', '1', '2', '3', '4', '5', '12', '99', '1234', '1899', '2010', '2027', '9999'],
    ...['A', 'E', 'J', '100+', '80+', 'JG', 'AK', 'V', 'E', 'F', 'Z', 'X', 'M', 'W', 'D', 'N'],
    ...['S', 'KB', 'GER', 'AUT', 'de', 'SB10', '00:00:00,00', '00:01:00,50', 'T  A', '§'],
  ];
  const counts = { beide: 0, keine: 0, nurNeu: 0 };
  for (let round = 0; round < 8000; round++) {
    const lines = synth.trimEnd().split(/\r?\n/);
    for (let change = 0; change <= random(2); change++) {
      // Der Rahmen entsteht beim Schreiben immer neu.
      const at = 1 + random(lines.length - 2);
      const line = lines[at] ?? '';
      const action = random(6);
      if (action === 0) {
        lines.splice(at, 1);
      } else if (action === 1 && !line.startsWith('HANDICAP')) {
        // Ein wörtlich wiederholtes HANDICAP ergibt dasselbe Modell und stört nicht.
        lines.splice(at, 0, line);
      } else {
        const fields = line.split(';');
        const field = random(fields.length - 1);
        const value = values[random(values.length)] ?? '';
        fields[field] = field === 0 ? `${line.split(':')[0] ?? ''}:${value}` : value;
        lines[at] = fields.join(';');
      }
    }
    const text = lines.join('\r\n');
    const codes = new Set<string>();
    try {
      // Eine zu kurze Kennzahl füllt der Schreiber auf; sie bleibt dieselbe Nummer.
      const padded = text.replace(
        /^(VEREIN:[^;]*;)(\d*[1-9]\d*);/m,
        (_, start: string, number: string) => `${start}${number.padStart(4, '0')};`,
      );
      v1.writeVereinsmeldeliste(v1.parseVereinsmeldeliste(padded).document.records);
    } catch (error) {
      if (!(error instanceof v1.DsvWriteError)) throw error;
      for (const { code } of error.diagnostics) codes.add(code);
    }
    // Die Reihenfolge stellt der Schreiber selbst her.
    codes.delete('element-order-violation');
    if (NATIONENLUECKE.test(text)) codes.delete('conditional-field-required');
    let written = true;
    try {
      const { liste, version } = read(text, { expect: 'Vereinsmeldeliste' });
      write(liste, { version });
    } catch (error) {
      if (!isDsvError(error)) throw error;
      written = false;
    }
    assert.ok(codes.size === 0 || !written, `1.2.0 meldet ${[...codes].join(', ')}:\n${text}`);
    counts[codes.size > 0 ? 'beide' : written ? 'keine' : 'nurNeu']++;
  }
  console.log('abgelehnt', counts);
});

await test('Aus- und Nachschwimmen in einer Meldeliste ergeben eine Warnung', () => {
  const [erster, ...rest] = meldung.wettkaempfe;
  assert.ok(erster);
  for (const art of ['ausschwimmen', 'nachschwimmen'] as const) {
    const eingabe: Input<Vereinsmeldeliste> = {
      ...meldung,
      wettkaempfe: [erster, ...rest, { ...erster, nummer: 99, art }],
    };
    const { diagnostics } = write(eingabe, { version: 8 });
    const path = `wettkaempfe[${String(rest.length + 1)}].art`;
    const found = diagnostics.find((d) => d.path === path);
    assert.deepEqual([found?.code, found?.severity], ['unlisted-code', 'warning']);
  }
});
