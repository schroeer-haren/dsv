// Laden der nativen Datei unter Umständen, die sich nur vortäuschen lassen. Jeder Fall läuft in
// einem eigenen Prozess, weil der Import nur einmal lädt.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { test } from 'node:test';

const path = createRequire(import.meta.url).resolve('@schroeer-haren/dsv');

/** Lädt das Paket nach `vorher` und nennt, was der Import oder ein Aufruf wirft. */
function load(vorher: string): { code: string; message: string; name: string; cause?: string } {
  const code = `
    ${vorher}
    let found;
    try { require(${JSON.stringify(path)}).read(''); } catch (error) { found = error; }
    console.log(JSON.stringify({
      code: found.code, message: found.message, name: found.name, cause: found.cause?.message,
    }));`;
  const { stdout, stderr } = spawnSync(process.execPath, ['-e', code], { encoding: 'utf8' });
  assert.notEqual(stdout, '', stderr);
  return JSON.parse(stdout) as ReturnType<typeof load>;
}
const replace = (name: string, value: string): string =>
  `Object.defineProperty(process, '${name}', { value: ${value} });`;

for (const [title, report] of [
  ['fehlt', 'undefined'],
  ['ist verboten', "{ getReport() { throw new Error('verboten'); } }"],
  ['ist leer', '{ getReport: () => undefined }'],
] as const) {
  await test(`Lädt auch, wenn der Bericht des Prozesses ${title}`, () => {
    assert.equal(load(replace('report', report)).code, 'empty');
  });
}

const linux = { skip: process.platform !== 'linux' };
await test('Nimmt die andere Datei, wenn die Erkennung irrt', linux, () => {
  const { header } = process.report.getReport() as { header: { glibcVersionRuntime?: string } };
  const falsch =
    header.glibcVersionRuntime === undefined ? "{ glibcVersionRuntime: '2.39' }" : '{}';
  const report = `{ getReport: () => ({ header: ${falsch} }) }`;
  assert.equal(load(replace('report', report)).code, 'empty');
});

await test('Nennt den echten Grund, wenn das Laden scheitert', () => {
  const error = load(`require('node:module')._extensions['.node'] = () => {
    throw new Error('GLIBC_2.99 not found\\nmehr');
  };`);
  assert.equal(error.name, 'DsvError');
  assert.equal(error.code, 'load-failed');
  assert.match(error.message, /could not be loaded: GLIBC_2\.99 not found \(If a bundler/);
  assert.match(error.cause ?? '', /^GLIBC_2\.99 not found/);
});

await test('Nennt auf anderen Systemen, was es gibt', () => {
  const { code, message } = load(replace('platform', "'freebsd'"));
  assert.equal(code, 'unsupported-platform');
  assert.match(
    message,
    /for freebsd-.*linux-x64-musl.*Import @schroeer-haren\/dsv\/web .*await init\(\)/,
  );
});
