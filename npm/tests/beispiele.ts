// Die Beispiele aus Abschnitt 9 des Entwurfs, wie ein Nutzer sie schreibt.
//
// Was spätere Pakete liefern, liegt unter `pending/` und steht hier als `todo`. Das Paket,
// das ein Beispiel erfüllt, verschiebt es hierher.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

import {
  DsvDocument,
  gueltigeZeit,
  index,
  isDsvError,
  Meldegeldtyp,
  read,
  Technik,
  write,
  Zeit,
} from '@schroeer-haren/dsv';

const datei = new URL('../../test/fixtures/synth/vereinsergebnis.dsv8', import.meta.url);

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
      error.diagnostics.length === 6,
  );
});

for (const [name, file] of [
  ['9.3 Ausschreibung lesen (P6)', 'p6-ausschreibung.ts'],
  [
    '9.4 und 9.5 Vereinsmeldung schreiben und nachmelden (P6: `neueMeldung`)',
    'p5-vereinsmeldung.ts',
  ],
  ['9.7 Versionswechsel (P6)', 'p6-versionswechsel.ts'],
  ['9.8 Im Browser mit React (P8)', 'p8-react.tsx'],
] as const) {
  void test.todo(`${name}: tests/pending/${file}`);
}
