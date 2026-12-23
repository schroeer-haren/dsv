import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { init, read } from '@schroeer-haren/dsv';

test('liest eine Datei', async () => {
  let vorher = 'nativ';
  try {
    read('');
  } catch (error) {
    if (error.code === 'not-initialized') vorher = 'WebAssembly';
  }
  console.log(`Fassung: ${vorher}`);
  await init();
  const datei = readFileSync('../../test/fixtures/synth/vereinsergebnis.dsv8');
  expect(read(datei).liste.personen).toHaveLength(3);
});
