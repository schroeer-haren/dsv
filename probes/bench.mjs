// Median aus 50 Läufen nach 20 Läufen Aufwärmen, je Weg und Datei.
import { readFileSync } from 'node:fs';
import * as v2 from '@schroeer-haren/dsv';
import * as v1 from 'dsv-1';

const real = '../test/fixtures/real/';
const files = [
  ['Wettkampfergebnisliste', 'gh-dsvparser-sdm26.dsv7'],
  ['Wettkampfergebnisliste', 'b-shsv-2024-09-29_FSK_Foerdepokal-Pr.dsv7'],
  ['Wettkampfergebnisliste', 'b-shsv-2025-06-28_KSV_Kiel_Sommerwettkampf-Pr.dsv7'],
  ['Wettkampfdefinitionsliste', 'user-emsland-25kurzde.dsv7'],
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

// So lange darf Version 2 im Verhältnis zu 1.2.0 höchstens brauchen. Gemessen sind 0,43 bis 0,56
// und 0,68; je nach Prozessor des Runners schwankt das Verhältnis derselben Fassung um ein Viertel.
// Eine Ausschreibung liest und schreibt Version 2 je KB genauso schnell, 1.2.0 aber schneller als
// ein Protokoll: gemessen 0,74 und 0,85. Langsamer als 1.2.0 darf auch sie nicht sein.
const LIMITS = {
  Wettkampfergebnisliste: { read: 0.65, write: 0.85 },
  Wettkampfdefinitionsliste: { read: 0.95, write: 1 },
};
let slow = false;
const ratio = (art, kind, ms, base) => {
  const limit = LIMITS[art][kind];
  const over = ms / base > limit;
  slow ||= over;
  return `${(ms / base).toFixed(2)}${over ? ` **über ${limit}**` : ''}`;
};

console.log(`Node.js ${process.version}, ${process.arch}\n`);
for (const [art, file] of files) {
  const data = readFileSync(new URL(real + file, import.meta.url));
  const liste = v2.read(data);
  const parse = () => v1[`parse${art}`](data.toString('utf8')).document;
  const alt = parse();
  const base = median(() => v1[`project${art}`](parse()));
  const read2 = median(() => v2.read(data));
  console.log(
    `### ${(data.length / 1024).toFixed(0)} KB, ${art}\n\n| Weg | ms | gegen 1.2.0 |\n|---|---|---|`,
  );
  console.log(`| 1.2.0: lesen und projizieren | ${base.toFixed(1)} | |`);
  console.log(`| 2.0: read() | ${read2.toFixed(1)} | ${ratio(art, 'read', read2, base)} |`);
  try {
    const write1 = median(() => v1[`write${art}`](alt.records));
    const write2 = median(() => v2.write(liste.liste, { version: liste.version }));
    console.log(
      `| 1.2.0: schreiben | ${write1.toFixed(1)} | |\n| 2.0: write() | ${write2.toFixed(1)} | ${ratio(art, 'write', write2, write1)} |`,
    );
  } catch (error) {
    console.log(`| schreiben | – | ${String(error.message).slice(0, 80)} |`);
  }
  console.log();
}
process.exitCode = slow ? 1 : 0;
