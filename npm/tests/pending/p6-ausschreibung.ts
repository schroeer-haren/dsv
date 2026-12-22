// 9.3; ausstehend bis Paket P6. Wird weder übersetzt noch ausgeführt.
import { readFile } from 'node:fs/promises';
import { read, Technik, umfasst } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

console.log(ausschreibung.meldeschluss); // { datum: '2027-01-03', uhrzeit: '18:00' }

// Was kann eine Schwimmerin des Jahrgangs 2012 schwimmen?
for (const { nummer, strecke, technik, wertungen } of ausschreibung.wettkaempfe) {
  const klassen = wertungen
    .filter(({ geschlecht }) => geschlecht === 'weiblich' || geschlecht === 'gemischt')
    .map(({ klasse }) => umfasst(klasse, 2012));

  const passt = klassen.includes(true);
  if (!passt && !klassen.includes(undefined)) continue;

  const hinweis = passt ? 'passt' : 'Altersklasse bitte prüfen';
  console.log(`${nummer}: ${strecke.meter} m ${Technik.label(technik)}, ${hinweis}`);
}
