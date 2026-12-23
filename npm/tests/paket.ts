// Das gebaute Paket: ESM und CommonJS, Fehler über Aufrufgrenzen, fremde Umgebungen.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { Worker } from 'node:worker_threads';

import * as esm from '@schroeer-haren/dsv';
import * as web from '@schroeer-haren/dsv/web';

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

await test('Beide Fassungen exportieren dasselbe', () => {
  const names = (module: object): string[] =>
    Object.keys(module)
      .filter((name) => name !== '__esModule')
      .toSorted();
  assert.deepEqual(names(web), names(cjs));
  // Ein Fehler aus der einen Fassung zählt auch in der anderen.
  assert.equal(web.isDsvError(new cjs.DsvError('internal', '')), true);
});

await test('init() ist in Node.js sofort fertig und ändert nichts', async () => {
  const promise = esm.init();
  assert.equal(esm.init('/dsv.wasm', { retry: true }), promise);
  assert.equal(await promise, undefined);
});

await test('Vor init() sagt die Fassung mit WebAssembly, was fehlt', () => {
  assert.throws(() => web.read(''), { code: 'not-initialized', message: /await init\(\)/ });
});

/** Welche Datei ein Import oder `require` unter diesen Bedingungen bekommt. */
function resolved(conditions: string[], how: 'import' | 'require', path = ''): string {
  const name = JSON.stringify(`@schroeer-haren/dsv${path}`);
  const [type, code] =
    how === 'import'
      ? ['module', `import.meta.resolve(${name})`]
      : ['commonjs', `require.resolve(${name})`];
  const { stdout, stderr } = spawnSync(
    process.execPath,
    [
      ...conditions.map((condition) => `--conditions=${condition}`),
      ...[`--input-type=${type}`, '-p', code].filter(() => how === 'require'),
      ...[`--input-type=${type}`, '-e', `console.log(${code})`].filter(() => how === 'import'),
    ],
    { cwd: import.meta.dirname, encoding: 'utf8' },
  );
  assert.notEqual(stdout, '', stderr);
  return stdout.trim().replaceAll('\\', '/').split('/dsv/').at(-1) ?? '';
}

await test('Jede Umgebung bekommt ihre Fassung', () => {
  assert.equal(resolved([], 'import'), 'index.mjs');
  assert.equal(resolved([], 'require'), 'dist/index.cjs');
  for (const condition of ['browser', 'workerd', 'edge-light']) {
    assert.equal(resolved([condition], 'import'), 'web/index.mjs', condition);
  }
  // Bundler nennen `module`. Jest mit jsdom nennt nur `browser` und läuft in Node.js.
  assert.equal(resolved(['browser', 'module'], 'require'), 'web/index.mjs');
  assert.equal(resolved(['browser'], 'require'), 'dist/index.cjs');
  assert.equal(resolved([], 'import', '/web'), 'web/index.mjs');
  assert.equal(resolved([], 'require', '/web'), 'web/index.mjs');
});
