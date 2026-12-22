// 9.7; ausstehend bis Paket P6. Wird weder übersetzt noch ausgeführt.
import { readFile } from 'node:fs/promises';
import { convert, read, write } from '@schroeer-haren/dsv';

const { liste: alt } = read(await readFile('ausschreibung.dsv7'), {
  expect: 'Wettkampfdefinitionsliste',
});
const { liste: neu, changes } = convert(alt, { version: 8 });

console.log(changes);
// [
//   { kind: 'meaning-changed', path: 'meldegelder[0].art',
//     before: 'pauschale-je-meldung', after: 'pauschale-je-verein' },
//   { kind: 'input-needed', path: 'bankverbindung.kontoinhaber' },
// ]

if (neu.bankverbindung) neu.bankverbindung.kontoinhaber = 'SV Musterstadt';
write(neu, { version: 8 });
