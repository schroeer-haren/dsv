// Laden des Browser-Pakets: Wege, Fehler, strenge Content-Security-Policy, Worker, Absturz.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, test } from 'node:test';

import { BLOCKED, browserName, fixtures, html, launch, paket, serve, STRICT } from './hilfe.mjs';

const wasm = readFileSync(join(paket, 'native/dsv_bg.wasm'));
const text = (name) => readFileSync(new URL(name, import.meta.url));
const seite = html(
  '<p id="direkt"></p><p id="worker"></p><script type="module" src="/seite.js"></script>',
);

/** Dieselbe Datei aus einer anderen Version: Die Nummer steht als Text am Ende. */
const veraltet = Buffer.from(wasm);
veraltet.write('1', wasm.lastIndexOf('dsv-version') + 'dsv-version'.length);

/** Dieselbe Datei mit wenig Speicher: Eine große Datei bringt sie wirklich zum Absturz. */
function knapp(bytes, pages) {
  let at = 8;
  const number = () => {
    let value = 0;
    for (let shift = 0; ; shift += 7) {
      const byte = bytes[at++];
      value += (byte & 127) * 2 ** shift;
      if (byte < 128) return value;
    }
  };
  const encode = (value) => {
    const out = [];
    do {
      out.push((value & 127) | (value > 127 ? 128 : 0));
      value >>>= 7;
    } while (value > 0);
    return out;
  };
  for (;;) {
    const start = at;
    const id = bytes[at++];
    const size = number();
    const content = at;
    if (id === 5) {
      assert.equal(number(), 1);
      number(); // Merkmale; bisher ohne Obergrenze
      const initial = number();
      const section = [1, 1, ...encode(initial), ...encode(initial + pages)];
      const head = bytes.subarray(0, start);
      const rest = bytes.subarray(content + size);
      return Buffer.concat([head, Buffer.from([5, ...encode(section.length), ...section]), rest]);
    }
    at = content + size;
  }
}

let server;
let browser;
before(async () => {
  const own = { '/seite.js': { from: text('seite.js') } };
  server = await serve({
    '/': { from: html('') },
    '/streng/': { from: seite, headers: { 'content-security-policy': STRICT } },
    '/gesperrt/': { from: seite, headers: { 'content-security-policy': BLOCKED } },
    // Ein Worker hat seine eigene Policy, sobald sein Skript eine mitbringt.
    '/worker.js': { from: text('worker.js') },
    ...own,
    '/paket/': { from: paket },
    '/daten/': { from: fixtures },
    '/eigene.wasm': { from: wasm },
    '/ohne-typ': { from: wasm },
    '/veraltet.wasm': { from: veraltet },
    '/knapp.wasm': { from: knapp(wasm, 8) },
    '/seite.wasm': { from: html('Startseite statt Datei') },
    '/kaputt.wasm': { from: wasm, status: 503 },
  });
  browser = await launch();
});
after(async () => {
  await browser?.close();
  server?.close();
});

/** Führt `run` in einer frischen Seite aus, in der noch nichts geladen ist. */
async function frisch(run, prepare = async () => {}) {
  const context = await browser.newContext();
  const page = await context.newPage();
  try {
    await page.goto(server.url);
    await prepare(page);
    return await page.evaluate(run);
  } finally {
    await context.close();
  }
}

await test('Vor init() lädt nur der kleine Teil, danach genügt ein Aufruf', async () => {
  server.requests.length = 0;
  const result = await frisch(async () => {
    const dsv = await import('/paket/dist/index.js');
    let before;
    try {
      dsv.read('x');
    } catch (error) {
      before = error.code;
    }
    // Werttypen brauchen kein init().
    const zeit = dsv.Zeit.format(dsv.Zeit.parse('1:02,45'));
    const loaded = performance.getEntriesByType('resource').map(({ name }) => name);
    const start = performance.now();
    const [a, b] = [dsv.init(), dsv.init()];
    await Promise.all([a, b]);
    const ms = performance.now() - start;
    const again = dsv.init();
    let empty;
    try {
      dsv.read('');
    } catch (error) {
      empty = error.code;
    }
    return { before, zeit, loaded, same: a === b && a === again, empty, ms };
  });
  console.log(`${browserName}: init() ${result.ms.toFixed(0)} ms`);
  assert.equal(result.before, 'not-initialized');
  assert.equal(result.zeit, '1:02,45');
  assert.ok(!result.loaded.some((name) => name.includes('native')), result.loaded.join());
  assert.equal(result.same, true);
  assert.equal(result.empty, 'empty');
  assert.ok(!server.requests.some((path) => path.endsWith('.wasm')));
});

await test('Eigene Datei: Adresse, URL, Antwort und Bytes, auch mit falschem Dateityp', async () => {
  for (const art of ['text', 'url', 'typ', 'antwort', 'bytes', 'puffer']) {
    const found = await frisch(
      `(async () => {
        const dsv = await import('/paket/dist/index.js');
        const antwort = () => fetch('/eigene.wasm');
        const wege = {
          text: () => '/eigene.wasm',
          url: () => new URL('/eigene.wasm', location.href),
          typ: () => '/ohne-typ',
          antwort,
          bytes: async () => new Uint8Array(await (await antwort()).arrayBuffer()),
          puffer: async () => (await antwort()).arrayBuffer(),
        };
        await dsv.init(await wege.${art}());
        const data = await (await fetch('/daten/synth/vereinsergebnis.dsv8')).arrayBuffer();
        const namen = performance.getEntriesByType('resource').map(({ name }) => name);
        return { personen: dsv.read(data).liste.personen.length, base64: namen.some((n) => n.includes('base64')) };
      })()`,
    );
    assert.deepEqual(found, { personen: 3, base64: false }, art);
  }
});

await test('Fehler beim Laden nennen den Grund, und der nächste Versuch gelingt', async () => {
  const found = await frisch(async () => {
    const dsv = await import('/paket/dist/index.js');
    const errors = {};
    for (const path of ['/fehlt/x.wasm', '/kaputt.wasm', '/seite.wasm', '/veraltet.wasm']) {
      errors[path] = await dsv.init(path).then(
        () => 'geladen',
        (error) => [dsv.isDsvError(error), error.code, error.message],
      );
    }
    errors.netz = await dsv.init('http://localhost:1/dsv.wasm').then(
      () => 'geladen',
      (error) => [dsv.isDsvError(error), error.code, error.message],
    );
    await dsv.init('/eigene.wasm');
    let code;
    try {
      dsv.read('');
    } catch (error) {
      code = error.code;
    }
    return { errors, code };
  });
  console.log(found.errors);
  for (const [path, error] of Object.entries(found.errors)) {
    assert.deepEqual(error.slice(0, 2), [true, 'load-failed'], path);
  }
  assert.match(found.errors['/kaputt.wasm'][2], /status 503/);
  assert.match(found.errors['/veraltet.wasm'][2], /has version 1\./);
  assert.equal(found.code, 'empty');
});

await test('Ausfall der mitgelieferten Fassung', async () => {
  let blocked = true;
  const found = await frisch(
    async () => {
      const dsv = await import('/paket/dist/index.js');
      const first = await dsv.init().then(
        () => 'geladen',
        (error) => error.code,
      );
      await fetch('/wieder-da');
      const second = await dsv.init().then(
        () => 'geladen',
        (error) => error.code,
      );
      if (second !== 'geladen') await dsv.init('/eigene.wasm');
      return { first, second };
    },
    async (page) => {
      await page.route('**/dsv-base64.js', (route) => (blocked ? route.abort() : route.continue()));
      await page.route('**/wieder-da', (route) => {
        blocked = false;
        return route.fulfill({ body: '' });
      });
    },
  );
  // Ob ein Browser einen gescheiterten Import wiederholt, ist seine Sache.
  console.log(`${browserName}: zweiter Versuch ohne Adresse: ${found.second}`);
  assert.equal(found.first, 'load-failed');
});

await test('Nach einem Absturz geht es mit einer neuen Instanz weiter', async () => {
  const found = await frisch(async () => {
    const dsv = await import('/paket/dist/index.js');
    await dsv.init('/knapp.wasm');
    const lade = async (name) => (await fetch(`/daten/${name}`)).arrayBuffer();
    const [klein, gross] = await Promise.all([
      lade('synth/vereinsergebnis.dsv8'),
      lade('real/gh-dsvparser-sdm26.dsv7'),
    ]);
    const lies = (data) => {
      try {
        return dsv.read(data).liste.personen.length;
      } catch (error) {
        return [error.code, error.cause?.constructor.name];
      }
    };
    return [lies(klein), lies(gross), lies(klein), lies(gross), lies(klein)];
  });
  const crash = ['internal', 'RuntimeError'];
  assert.deepEqual(found, [3, crash, 3, crash, 3]);
});

await test('Strenge Content-Security-Policy, auch im Worker', async () => {
  const lese = async (path) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    try {
      await page.goto(server.url + path);
      const found = {};
      for (const id of ['direkt', 'worker']) {
        const place = page.locator(`#${id}:not(:empty)`);
        await place.waitFor({ timeout: 20_000 });
        found[id] = await place.textContent();
      }
      return found;
    } finally {
      await context.close();
    }
  };
  assert.deepEqual(await lese('/streng/'), { direkt: '3 Personen', worker: '3 Personen' });
  const { direkt } = await lese('/gesperrt/');
  assert.match(direkt, /^wasm-blocked: .*'wasm-unsafe-eval'/);
});
