/* oxlint-disable typescript/no-require-imports -- hier geht es um `require` */
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { init, isDsvError, read } = require('@schroeer-haren/dsv');

const datei = join(__dirname, '../../test/fixtures/synth/vereinsergebnis.dsv8');

test('liest eine Datei, wie sie ein Eingabefeld liefert', async () => {
  expect(typeof window).toBe('object');
  await init();
  expect(read(readFileSync(datei)).liste.personen).toHaveLength(3);
  // Bytes mit der Klasse, die jsdom in der Seite bereitstellt.
  const kopie = new Uint8Array([...readFileSync(datei)]);
  expect(read(kopie).liste.personen).toHaveLength(3);
  let error;
  try {
    read('');
  } catch (caught) {
    error = caught;
  }
  expect(isDsvError(error)).toBe(true);
});
