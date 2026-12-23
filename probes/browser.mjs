// Liest dieselbe Datei in Chromium und nativ und vergleicht das JSON. Der Server setzt
// keine besonderen Kopfzeilen, also kein COOP und COEP.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join } from 'node:path';
import { gzipSync } from 'node:zlib';
import { chromium } from 'playwright';
import { read } from '@schroeer-haren/dsv';

const root = new URL('./node_modules/@schroeer-haren/dsv/', import.meta.url).pathname;
const fixtures = new URL('../test/fixtures/', import.meta.url).pathname;
const types = {
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.wasm': 'application/wasm',
  '.html': 'text/html',
};
const server = createServer((request, response) => {
  const path = new URL(request.url, 'http://x').pathname;
  if (path === '/')
    return response.writeHead(200, { 'content-type': 'text/html' }).end('<!doctype html>');
  const file = path.startsWith('/daten/') ? join(fixtures, path.slice(7)) : join(root, path);
  try {
    response
      .writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' })
      .end(readFileSync(file));
  } catch {
    response.writeHead(404).end();
  }
}).listen(0);
const url = `http://localhost:${server.address().port}`;

const kb = (n) => `${(n / 1024).toFixed(1)} KB`;
const gz = (file) => gzipSync(readFileSync(join(root, file)), { level: 9 }).length;
console.log('## Größe im Browser\n');
for (const file of ['web/dsv.wasm', 'web/base64.mjs', 'web/glue.mjs', 'web/index.mjs']) {
  console.log(`- ${file}: ${kb(readFileSync(join(root, file)).length)}, gzip ${kb(gz(file))}`);
}
const LIMIT = 350 * 1024;
const loaded = gz('web/base64.mjs') + gz('web/glue.mjs');
console.log(`- was init() lädt: gzip ${kb(loaded)}, Grenze ${kb(LIMIT)}`);

const browser = await chromium.launch();
const page = await browser.newPage();
page.on('pageerror', (error) => console.error('Seite:', error.message));
await page.goto(url);
console.log(`\n## Gleichheit in Chromium ${browser.version()}\n`);
let failed = false;
for (const name of [
  'real/gh-dsvparser-sdm26.dsv7',
  'synth/vereinsergebnis.dsv8',
  'synth/ergebnis-staffel.dsv7',
]) {
  const result = await page.evaluate(async (path) => {
    const dsv = await import('/web/index.mjs');
    const beforeInit = performance.now();
    await dsv.init();
    const init = performance.now() - beforeInit;
    const data = new Uint8Array(await (await fetch(`/daten/${path}`)).arrayBuffer());
    // So liefert der Browser eine Datei; beide Formen müssen dasselbe ergeben.
    const reading = dsv.read(data.buffer);
    const times = [];
    for (let i = 0; i < 70; i++) {
      const start = performance.now();
      dsv.read(data);
      if (i >= 20) times.push(performance.now() - start);
    }
    times.sort((a, b) => a - b);
    let written = '';
    try {
      written = dsv.write(reading.liste, { version: reading.version }).text;
    } catch (e) {
      written = e.code;
    }
    return {
      json: JSON.stringify(reading),
      init,
      time: times[25],
      isolated: crossOriginIsolated,
      written: written.length,
    };
  }, name);
  const native = JSON.stringify(read(readFileSync(join(fixtures, name))));
  const same = result.json === native;
  failed ||= !same;
  const hash = (text) => createHash('sha256').update(text).digest('hex').slice(0, 12);
  console.log(
    `- ${name}: ${same ? 'gleich' : 'VERSCHIEDEN'} (${hash(result.json)}/${hash(native)}), read ${result.time.toFixed(1)} ms, init ${result.init.toFixed(0)} ms, crossOriginIsolated ${result.isolated}`,
  );
}
await browser.close();
server.close();
process.exitCode = failed || loaded > LIMIT ? 1 : 0;
