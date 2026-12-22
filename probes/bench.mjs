// Median aus 50 Läufen nach 20 Läufen Aufwärmen, je Weg und Datei.
import { readFileSync } from 'node:fs';
import * as v2 from '@schroeer-haren/dsv';
import * as v1 from 'dsv-1';

const real = '../test/fixtures/real/';
const files = [
  'gh-dsvparser-sdm26.dsv7',
  'b-shsv-2024-09-29_FSK_Foerdepokal-Pr.dsv7',
  'b-shsv-2025-06-28_KSV_Kiel_Sommerwettkampf-Pr.dsv7',
];

function median(run) {
  for (let i = 0; i < 20; i++) run();
  const times = [];
  for (let i = 0; i < 50; i++) {
    const start = performance.now();
    run();
    times.push(performance.now() - start);
  }
  times.sort((a, b) => a - b);
  return (times[24] + times[25]) / 2;
}

console.log(`Node.js ${process.version}, ${process.arch}\n`);
for (const file of files) {
  const data = readFileSync(new URL(real + file, import.meta.url));
  const liste = v2.read(data, { expect: 'Ergebnisliste' });
  const alt = v1.parseWettkampfergebnisliste(data.toString('utf8')).document;
  const base = median(() =>
    v1.projectWettkampfergebnisliste(
      v1.parseWettkampfergebnisliste(data.toString('utf8')).document,
    ),
  );
  const rows = [
    ['1.2.0: lesen und projizieren', base],
    ['2.0: read()', median(() => v2.read(data))],
  ];
  console.log(
    `### ${(data.length / 1024).toFixed(0)} KB, ${liste.liste.personen.length} Personen\n\n| Weg | ms | gegen 1.2.0 |\n|---|---|---|`,
  );
  for (const [name, ms] of rows)
    console.log(`| ${name} | ${ms.toFixed(1)} | ${(ms / base).toFixed(2)} |`);
  try {
    const write1 = median(() => v1.writeWettkampfergebnisliste(alt.records));
    const write2 = median(() => v2.write(liste.liste, { version: liste.version }));
    console.log(
      `| 1.2.0: schreiben | ${write1.toFixed(1)} | |\n| 2.0: write() | ${write2.toFixed(1)} | ${(write2 / write1).toFixed(2)} |`,
    );
  } catch (error) {
    console.log(`| schreiben | – | ${String(error.message).slice(0, 80)} |`);
  }
  console.log();
}
