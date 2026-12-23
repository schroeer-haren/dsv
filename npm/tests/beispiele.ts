// Die Beispiele aus Abschnitt 9 des Entwurfs, wie ein Nutzer sie schreibt.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

import {
  Betrag,
  convert,
  DsvDocument,
  fuerVerein,
  gueltigeZeit,
  index,
  isDsvError,
  Meldegeldtyp,
  neueMeldung,
  read,
  Technik,
  umfasst,
  write,
  Zeit,
  type Ergebnisliste,
} from '@schroeer-haren/dsv';
import type { Input, Vereinsmeldeliste } from '@schroeer-haren/dsv';

const datei = new URL('../../test/fixtures/synth/vereinsergebnis.dsv8', import.meta.url);

const synth = (name: string): Promise<string> => readFile(new URL(name, datei), 'utf8');

await test('9.3 Ausschreibung lesen', async () => {
  const { liste: ausschreibung } = read(await synth('ausschreibung.dsv8'), {
    expect: 'Wettkampfdefinitionsliste',
  });
  assert.deepEqual(ausschreibung.meldeschluss, { datum: '2027-01-03', uhrzeit: '18:00' });

  // Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
  const zeilen: string[] = [];
  for (const { nummer, strecke, technik, wertungen } of ausschreibung.wettkaempfe) {
    const klassen = wertungen
      .filter(({ geschlecht }) => geschlecht === 'weiblich' || geschlecht === 'gemischt')
      .map(({ klasse }) => umfasst(klasse, 2012));

    const passt = klassen.includes(true);
    if (!passt && !klassen.includes(undefined)) continue;

    const hinweis = passt ? 'passt' : 'Altersklasse bitte prüfen';
    zeilen.push(
      `${String(nummer)}: ${String(strecke.meter)} m ${Technik.label(technik)}, ${hinweis}`,
    );
  }
  assert.deepEqual(zeilen, [
    '1: 100 m Freistil, passt',
    '12: 50 m Lagen, Altersklasse bitte prüfen',
    '101: 100 m Freistil, passt',
  ]);

  const nachschlag = index(ausschreibung);
  assert.equal(nachschlag.wettkampf({ nummer: 101, art: 'finale' })?.abschnitt, 2);
  assert.equal(nachschlag.wertung(4)?.wettkampf.strecke.starter, 4);
  assert.deepEqual(
    nachschlag.wettkaempfe(1).map(({ nummer }) => nummer),
    [1, 12, 3],
  );
  assert.equal(nachschlag.abschnitt(2)?.relativ, true);
  assert.equal(nachschlag.abschnitt(3), undefined);
});

await test('9.7 Von DSV7 zu DSV8', async () => {
  const { liste: alt } = read(await synth('bankverbindung-dsv7.dsv7'), {
    expect: 'Wettkampfdefinitionsliste',
  });
  const { liste: neu, changes } = convert(alt, { version: 8 });
  assert.deepEqual(changes, [
    {
      kind: 'meaning-changed',
      path: 'meldegelder[0].art',
      before: 'pauschale-je-meldung',
      after: 'pauschale-je-verein',
    },
    { kind: 'input-needed', path: 'bankverbindung.kontoinhaber' },
  ]);
  assert.throws(() => write(neu, { version: 8 }), isDsvError);

  if (neu.bankverbindung) neu.bankverbindung.kontoinhaber = 'SV Musterstadt';
  assert.match(write(neu, { version: 8 }).text, /^FORMAT:Wettkampfdefinitionsliste;8;/);
});

await test('Eine Ausschreibung von Hand bauen', () => {
  const datei = write(
    {
      listenart: 'Wettkampfdefinitionsliste',
      erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'x@example.org' },
      veranstaltung: {
        bezeichnung: 'Vereinsmeisterschaft',
        ort: 'Haren',
        bahnlaenge: '25',
        zeitmessung: 'handzeit',
      },
      schwimmhalle: { name: 'Hallenbad', ort: 'Haren', land: 'GER' },
      veranstalter: 'SV Haren',
      ausrichter: { name: 'SV Haren', kontakt: { name: 'Muster, Max', email: 'a@example.org' } },
      meldeadresse: { name: 'Muster, Max', email: 'a@example.org' },
      meldeschluss: { datum: '2027-01-03', uhrzeit: '18:00' },
      abschnitte: [{ nummer: 1, datum: '2027-01-10', anfangszeit: '09:00', relativ: false }],
      wettkaempfe: [
        {
          nummer: 1,
          art: 'entscheidung',
          abschnitt: 1,
          strecke: { meter: 50 },
          technik: 'freistil',
          ausuebung: 'ganze-lage',
          geschlecht: 'weiblich',
          bestenliste: 'standard',
          wertungen: [{ id: 1, klasse: { typ: 'offen' }, geschlecht: 'weiblich', name: 'Offen' }],
        },
      ],
      meldegelder: [{ art: 'einzelmeldegeld', betrag: Betrag.parse('5,00') }],
    },
    { version: 8 },
  );
  assert.equal(datei.name, '2027-01-10-Haren-Wk.DSV8');
  assert.deepEqual(datei.diagnostics, []);
  assert.match(datei.text, /\r\nWETTKAMPF:1;E;1;;50;F;GL;W;SW;;;\r\n/);
});

await test('9.6 Ergebnisse lesen, Bestzeiten entnehmen', async () => {
  const { liste } = read(await readFile(datei), { expect: 'Ergebnisliste' });
  const { bahnlaenge } = liste.veranstaltung;
  const nachschlag = index(liste);
  const zeilen: string[] = [];

  for (const person of liste.personen.filter((p) => p.verein.kennzahl === '1234')) {
    const bestzeiten = new Map<string, Zeit>();

    for (const start of person.starts) {
      const wettkampf = nachschlag.wettkampf(start.wettkampf);
      const zeit = gueltigeZeit(start);
      if (!wettkampf || zeit === undefined) continue;

      const { strecke, technik, ausuebung } = wettkampf;
      const disziplin = [bahnlaenge, strecke.meter, technik, ausuebung].join('/');
      const bisher = bestzeiten.get(disziplin);
      if (bisher === undefined || zeit < bisher) bestzeiten.set(disziplin, zeit);
    }
    for (const [disziplin, zeit] of bestzeiten) {
      zeilen.push(`${person.name}: ${disziplin} ${Zeit.format(zeit)}`);
    }
  }
  assert.deepEqual(zeilen, ['Muster, Mia: 50/100/freistil/ganze-lage 1:02,11']);
});

await test('9.7 Eine fehlerhafte Datei bleibt brauchbar', async () => {
  const text = (await readFile(datei, 'utf8')).replace('00:01:02,11', '00:01:O2,11');
  const { liste, diagnostics, complete, hasErrors } = read(text, { language: 'de' });

  assert.equal(complete, false);
  assert.equal(hasErrors, true);
  const [fehler] = diagnostics.filter(({ severity }) => severity === 'error');
  assert.equal(fehler?.path, 'personen[0].starts[0].endzeit');
  assert.match(fehler.message, /^Zeile 49: PERSONENERGEBNIS, Endzeit/);

  // `losses` wandert mit dem Modell mit; aus dem Tippfehler wird keine Falschangabe.
  assert.throws(
    () => write({ ...liste }, { version: 8 }),
    (error) => isDsvError(error) && error.diagnostics[0]?.code === 'data-lost',
  );
});

await test('9.7 Unbrauchbare Dateien werfen einen DsvError', () => {
  assert.throws(
    () => read('FORMAT:Wettkampfergebnisliste;6;'),
    (error) => isDsvError(error) && error.code === 'unsupported-version',
  );
});

await test('9.7 Einen Mangel in einer fremden Datei beheben', async () => {
  const original = await readFile(datei, 'utf8');
  const document = DsvDocument.parse(
    original.replace('Richter, R1;SV Musterstadt', 'Richter, R1;'),
  );
  document.setFields(
    document
      .elements()
      .filter((e) => e.name === 'KAMPFGERICHT' && e.field('vereinDesKampfrichters') === '')
      .map(({ line }) => ({ line, field: 'vereinDesKampfrichters', value: 'SV Musterstadt' })),
  );
  assert.equal(document.text, original);
});

await test('Lesen, Ändern, Schreiben', async () => {
  const { liste, version } = read(await readFile(datei), { expect: 'Ergebnisliste' });
  const geschrieben = write(
    { ...liste, erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'x@y.z' } },
    { version, sequenceNumber: 2 },
  );
  assert.equal(geschrieben.name, '2026-03-16-Musterst2-SVMusterstadt-Pr.DSV8');
  assert.match(geschrieben.text, /^FORMAT:Vereinsergebnisliste;8;\r\n/);
  assert.deepEqual(
    read(geschrieben.text, { expect: 'Ergebnisliste' }).liste.personen,
    liste.personen,
  );
});

await test('Codes, Zeiten und falsche Eingaben', async () => {
  assert.equal(Technik.label('ruecken'), 'Rücken');
  assert.equal(Technik.fromCode('Q', 8), 'unbekannt:Q');
  assert.equal(Technik.code('unbekannt:Q'), 'Q');
  // Derselbe Code heißt je Version etwas anderes, ein Code aus DSV8 behält seinen Namen.
  assert.equal(Meldegeldtyp.fromCode('Meldegeldpauschale', 7), 'pauschale-je-meldung');
  assert.equal(Meldegeldtyp.fromCode('Meldegeldpauschale', 8), 'pauschale-je-verein');
  assert.equal(Meldegeldtyp.fromCode('Teilnehmermeldegeld', 7), 'teilnehmermeldegeld');
  assert.equal(Zeit.format(Zeit.parse('00:01:02,45')), '1:02,45');

  const { liste } = read(await readFile(datei), { expect: 'Ergebnisliste' });
  const personen = liste.personen.map((person) => ({
    ...person,
    starts: person.starts.map((start) => ({ ...start, endzeit: Number.NaN as Zeit })),
  }));
  assert.throws(
    () => write({ ...liste, personen }, { version: 8 }),
    (error) =>
      isDsvError(error) &&
      error.code === 'invalid-input' &&
      error.diagnostics[0]?.path === 'personen[0].starts[0].endzeit' &&
      error.diagnostics.filter(({ code }) => code === 'invalid-input').length === 6,
  );
});

await test('9.4 und 9.5 Vereinsmeldung schreiben und nachmelden', async () => {
  const { liste: ausschreibung } = read(await synth('ausschreibung.dsv8'), {
    expect: 'Wettkampfdefinitionsliste',
  });

  const meldung = {
    ...neueMeldung(ausschreibung, {
      erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
      verein: { name: 'SV Musterstadt', kennzahl: '1234', landesverband: 9, nation: 'GER' },
      ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
    }),
    personen: [
      {
        id: 1,
        name: 'Schmidt, Lea',
        dsvId: 123456,
        geschlecht: 'weiblich',
        jahrgang: 2012,
        starts: [{ wettkampf: 1, meldezeit: Zeit.parse('32,10') }],
      },
      { id: 2, name: 'Berg, Mia', dsvId: null, geschlecht: 'weiblich', jahrgang: 2012 },
      { id: 3, name: 'Lang, Ida', geschlecht: 'weiblich', jahrgang: 2013 },
      { id: 4, name: 'Kurz, Eva', geschlecht: 'weiblich', jahrgang: 2013 },
    ],
    staffeln: [
      {
        id: 1,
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
    kampfrichter: [
      {
        name: 'Meier, Jan',
        gruppe: 'wettkampfrichter',
        geschlecht: 'maennlich',
        einsaetze: [{ abschnitt: 1 }, { abschnitt: 2 }],
      },
    ],
  } satisfies Input<Vereinsmeldeliste>;

  assert.deepEqual(
    meldung.wettkaempfe.map(({ nummer, art }) => `${String(nummer)} ${art}`),
    ausschreibung.wettkaempfe
      .filter(({ art }) => art === 'vorlauf' || art === 'entscheidung')
      .map(({ nummer, art }) => `${String(nummer)} ${art}`),
  );

  const datei = write(meldung, { version: 8 });
  assert.equal(datei.name, '2027-01-10-Haren-SVMusterstadt-Me.DSV8');
  const gepackt = datei.pack();
  assert.equal(gepackt.name, '2027-01-10-Haren-SVMusterstadt-Me.DSV8z');
  assert.equal(read(gepackt.bytes, { expect: 'Vereinsmeldeliste' }).liste.personen.length, 4);

  // 9.5: Jemanden nachmelden
  const { liste, version } = read(datei.text, { expect: 'Vereinsmeldeliste' });
  const nachmeldung = write(
    {
      ...liste,
      erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
      personen: [
        ...liste.personen,
        {
          id: 5,
          name: 'Neu, Pia',
          geschlecht: 'weiblich',
          jahrgang: 2012,
          starts: [{ wettkampf: 1 }],
        },
      ],
    },
    { version, sequenceNumber: 2 },
  );
  assert.equal(nachmeldung.name, '2027-01-10-Haren2-SVMusterstadt-Me.DSV8');
});

await test('9.9 Ergebnisse eines Vereins aus dem Protokoll', async () => {
  const { liste: protokoll } = read(await synth('ergebnis-staffel.dsv7'), {
    expect: 'Ergebnisliste',
  });
  assert.equal(fuerVerein(protokoll, '4711'), undefined);
  assert.equal(fuerVerein(protokoll, '0'), undefined);
  const auszug = fuerVerein(protokoll, '1234');
  assert.ok(auszug);
  assert.deepEqual(auszug.diagnostics, []);
  const ergebnisse = auszug.liste;
  assert.deepEqual(
    ergebnisse.vereine.map(({ name }) => name),
    ['SV Musterstadt'],
  );
  assert.deepEqual(
    ergebnisse.staffeln.map(({ id }) => id),
    [9001, 9002],
  );
  assert.deepEqual(ergebnisse.staffeln[0]?.klasse, protokoll.wettkaempfe[0]?.wertungen[0]?.klasse);

  // Dieselbe Kennung in zwei Mannschaften geht nur im Protokoll.
  const [erste, zweite] = protokoll.staffeln;
  assert.ok(erste && zweite);
  const doppelt = { ...protokoll, staffeln: [erste, { ...zweite, id: erste.id }] };
  assert.deepEqual(
    fuerVerein(doppelt, '1234')?.liste.staffeln.map(({ id }) => id),
    [9001, 1],
  );

  // Zwei Vereine mit derselben Kennzahl.
  const [verein] = protokoll.vereine;
  assert.ok(verein);
  const person = (id: number, name: string): Ergebnisliste.Person => ({
    id,
    name: `Test, T${String(id)}`,
    geschlecht: 'weiblich',
    nationen: [],
    starts: [],
    verein: { name, kennzahl: '1234' },
  });
  const geteilt = {
    ...protokoll,
    vereine: [verein, { ...verein, name: 'SV Zwei' }],
    personen: [person(1, verein.name), person(2, 'SV Zwei'), person(3, 'SV Zwo')],
  };
  const auswahl = (name?: string): unknown => {
    const options = name === undefined ? {} : { name };
    const found = fuerVerein(geteilt, '1234', { ...options, language: 'de' });
    return found && [found.liste.personen.map(({ id }) => id), found.diagnostics.map(kurz)];
  };
  assert.deepEqual(auswahl(), [
    [1, 2, 3],
    [
      `ambiguous-reference vereine[1].kennzahl: VEREIN, Vereinskennzahl: „1234“ ist mehrfach vergeben, erwartet: ${verein.name} | SV Zwei.`,
    ],
  ]);
  const zwo =
    'unknown-verein personen[2].verein.name: PNERGEBNIS, Verein: Der Verein „SV Zwo“ steht nicht in der Liste der Vereine.';
  assert.deepEqual(auswahl('SV Zwei'), [[2], [zwo]]);
  assert.equal(auswahl('SV Zwo'), undefined);
});

function kurz({ code, message }: { code: string; message: string }): string {
  return `${code} ${message}`;
}
