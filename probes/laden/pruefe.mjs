// Lädt das gepackte Paket auf dem System, für das es gebaut ist, und liest, prüft und schreibt
// jede Testdatei. Überall muss dasselbe herauskommen wie beim ersten Mal.
//
// Aufruf: node pruefe.mjs <ziel> <ordner mit Testdateien> <soll.json> [schreiben]
// Der Aufruf läuft in einem Ordner, in dem das Paket installiert ist, und braucht sonst nichts.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { Worker } from 'node:worker_threads';

import { ergebnis, summe } from './ergebnis.mjs';

const [target, fixtures, sollDatei, schreiben] = process.argv.slice(2);
const require = createRequire(join(process.cwd(), 'x.cjs'));
const path = require.resolve('@schroeer-haren/dsv');
const cjs = require('@schroeer-haren/dsv');
const esm = await import(pathToFileURL(join(path, '../../index.mjs')).href);

assert.equal(esm.DsvError, cjs.DsvError, 'ESM und CommonJS sind dasselbe Modul');
const natives = process.report
  .getReport()
  .sharedObjects.map((file) => file.split(/[\\/]/).at(-1))
  .filter((file) => /^dsv\..*\.node$/.test(file));
assert.deepEqual(natives, [`dsv.${target}.node`], 'geladen ist nur die Datei für dieses System');

const sums = {};
for (const folder of ['real', 'synth']) {
  for (const name of readdirSync(join(fixtures, folder)).sort()) {
    if (!/\.(dsv\w*|txt)$/i.test(name)) continue;
    sums[`${folder}/${name}`] = await summe(
      ergebnis(cjs, readFileSync(join(fixtures, folder, name))),
    );
  }
}
const count = Object.keys(sums).length;
assert.ok(count >= 172, `${count} Dateien`);
if (schreiben) writeFileSync(sollDatei, JSON.stringify(sums, null, 1));
else assert.deepEqual(sums, JSON.parse(readFileSync(sollDatei, 'utf8')));

const inWorker = await new Promise((done, fail) => {
  const code = `
    const { parentPort, workerData } = require('node:worker_threads');
    try { require(workerData).read(''); } catch (error) { parentPort.postMessage(error.code); }`;
  const worker = new Worker(code, { eval: true, workerData: path });
  worker.once('message', done);
  worker.once('error', fail);
});
assert.equal(inWorker, 'empty');

// Auf einem System ohne eigene Datei sagt schon der Import, woran es liegt.
const code = `
  Object.defineProperty(process, 'platform', { value: 'freebsd' });
  try { require(${JSON.stringify(resolve(path))}); }
  catch (error) { console.log(error.code + '|' + error.message); }`;
const { stdout } = spawnSync(process.execPath, ['-e', code], { encoding: 'utf8' });
assert.match(stdout, /^unsupported-platform\|.*freebsd-.*linux-x64-musl.*dsv\/web/);

console.log(`${target}, Node.js ${process.version}: ${count} Dateien, alles gleich`);
