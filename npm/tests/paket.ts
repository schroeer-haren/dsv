// Das gebaute Paket: ESM und CommonJS, Fehler über Aufrufgrenzen, fremde Umgebungen.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { Worker } from 'node:worker_threads';

import * as esm from '@schroeer-haren/dsv';

const cjs = createRequire(import.meta.url)('@schroeer-haren/dsv') as typeof esm;

await test('ESM und CommonJS sind dasselbe Modul', () => {
  assert.equal(esm.DsvError, cjs.DsvError);
  assert.equal(esm.read, cjs.read);
  // Node.js erkennt die Namen eines CommonJS-Moduls nur an ihrer Schreibweise.
  const names = Object.keys(cjs).filter((name) => name !== '__esModule');
  assert.deepEqual(
    names.filter((name) => !(name in esm)),
    [],
  );
});

await test('Läuft in einem Worker', async () => {
  const code = `
    const { parentPort } = require('node:worker_threads');
    const { read } = require(${JSON.stringify(createRequire(import.meta.url).resolve('@schroeer-haren/dsv'))});
    try { read(''); } catch (error) { parentPort.postMessage(error.code); }
  `;
  const worker = new Worker(code, { eval: true });
  const [message] = (await new Promise((resolve, reject) => {
    worker.once('message', (value) => resolve([value]));
    worker.once('error', reject);
  })) as [string];
  assert.equal(message, 'empty');
});
