// Laden im Browser: Wege, Fehler, strenge Content-Security-Policy, Worker, Absturz.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

import { BLOCKED, browserName, fixtures, html, launch, paket, serve, STRICT } from './hilfe.mjs';

const wasm = readFileSync(join(paket, 'web/dsv.wasm'));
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

const server = await serve({
  '/': html(''),
  '/streng/': { ...seite, headers: { 'content-security-policy': STRICT } },
  '/gesperrt/': { ...seite, headers: { 'content-security-policy': BLOCKED } },
  // Ein Worker hat seine eigene Policy, sobald sein Skript eine mitbringt.
  '/worker.js': { from: text('worker.js') },
  '/seite.js': { from: text('seite.js') },
  '/paket/': { from: paket },
  '/daten/': { from: fixtures },
  '/eigene.wasm': { from: wasm },
  '/ohne-typ': { from: wasm },
  '/veraltet.wasm': { from: veraltet },
  '/knapp.wasm': { from: knapp(wasm, 8) },
  '/seite.wasm': html('Startseite statt Datei'),
  '/kaputt.wasm': { from: wasm, status: 503 },
});
const browser = await launch();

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
    const dsv = await import('/paket/web/index.mjs');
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
  assert.ok(!result.loaded.some((name) => /glue|base64/.test(name)), result.loaded.join());
  assert.equal(result.same, true);
  assert.equal(result.empty, 'empty');
  assert.ok(!server.requests.some((path) => path.endsWith('.wasm')));
});

await test('Eigene Datei: Adresse, URL, Antwort und Bytes, auch mit falschem Dateityp', async () => {
  for (const art of ['text', 'url', 'typ', 'antwort', 'bytes', 'puffer']) {
    const found = await frisch(
      `(async () => {
        const dsv = await import('/paket/web/index.mjs');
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
    const dsv = await import('/paket/web/index.mjs');
    const errors = {};
    for (const path of ['/fehlt/x.wasm', '/kaputt.wasm', '/seite.wasm', '/veraltet.wasm']) {
      errors[path] = await dsv.init(path, { retry: true }).then(
        () => 'geladen',
        (error) => [dsv.isDsvError(error), error.code, error.message],
      );
    }
    errors.netz = await dsv.init('http://localhost:1/dsv.wasm', { retry: true }).then(
      () => 'geladen',
      (error) => [dsv.isDsvError(error), error.code, error.message],
    );
    const gelesen = await fetch('/eigene.wasm');
    await gelesen.arrayBuffer();
    errors.gelesen = await dsv.init(gelesen, { retry: true }).then(
      () => 'geladen',
      (error) => [dsv.isDsvError(error), error.code, error.message],
    );
    await dsv.init('/eigene.wasm', { retry: true });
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
  assert.match(found.errors.gelesen[2], /already been read/);
  assert.match(found.errors.netz[2], /retry: true/);
  assert.equal(found.code, 'empty');
});

await test('Eine andere Quelle fällt auf, während des Ladens und danach', async () => {
  const found = await frisch(async () => {
    const dsv = await import('/paket/web/index.mjs');
    const grund = (promise) =>
      promise.then(
        () => 'geladen',
        (error) => error.message,
      );
    const first = dsv.init('/eigene.wasm');
    const during = await grund(dsv.init('/ohne-typ'));
    await first;
    const after = dsv.init('/ohne-typ');
    return {
      during,
      after: await grund(after),
      stable: after === dsv.init('/ohne-typ'),
      same: [
        dsv.init() === first,
        dsv.init('/eigene.wasm') === first,
        dsv.init(new URL('/eigene.wasm', location.href)) === first,
      ],
    };
  });
  assert.match(
    found.during,
    /already loaded from another source\. Call init\(\) without a source\.$/,
  );
  assert.equal(found.after, found.during);
  assert.equal(found.stable, true);
  assert.deepEqual(found.same, [true, true, true]);
});

await test('Ein fertiges Modul, auch wo WebAssembly nicht übersetzt werden darf', async () => {
  const found = await frisch(async () => {
    const dsv = await import('/paket/web/index.mjs');
    const module = await WebAssembly.compileStreaming(fetch('/eigene.wasm'));
    // So verhalten sich Edge-Umgebungen.
    WebAssembly.compile = () => Promise.reject(new Error('disallowed by embedder'));
    const ohne = await dsv.init().catch(({ code, message }) => [code, message]);
    await dsv.init(module, { retry: true });
    let code;
    try {
      dsv.read('');
    } catch (error) {
      code = error.code;
    }
    return { ohne, code };
  });
  assert.equal(found.ohne[0], 'wasm-blocked');
  assert.match(
    found.ohne[1],
    /edge runtime needs the compiled dsv\.wasm.*docs\/browser\.md#edge-umgebungen$/,
  );
  assert.equal(found.code, 'empty');
});

await test('Eine Quelle, die keine ist, nennt die richtige Form', async () => {
  const dsv = await import('@schroeer-haren/dsv/web');
  await assert.rejects(dsv.init({ retry: true }), {
    code: 'load-failed',
    message: /must be an address/,
  });
  // Ein Modul aus einer anderen Umgebung, wie in Edge-Routen von Next.js.
  const fremd = runInNewContext('new WebAssembly.Module(bytes)', { bytes: wasm });
  assert.ok(!(fremd instanceof WebAssembly.Module));
  await dsv.init(fremd, { retry: true });
  assert.throws(() => dsv.read(''), { code: 'empty' });
});

await test('React: use(init()) meldet einen Fehler genau einmal und lädt auf Wunsch neu', async () => {
  const root = new URL('react/', import.meta.url).pathname;
  const { build } = await import('vite');
  const outDir = new URL('react/dist/', import.meta.url).pathname;
  await build({ root, logLevel: 'warn', build: { outDir, emptyOutDir: true } });
  const app = await serve({ '/': { from: outDir } });
  try {
    for (const query of ['', '?streng']) {
      const context = await browser.newContext();
      const page = await context.newPage();
      let blocked = true;
      let versuche = 0;
      await page.route('**/base64*', (route) => {
        versuche++;
        return blocked ? route.abort() : route.continue();
      });
      await page.goto(app.url + query);
      const alert = page.getByRole('alert');
      await alert.waitFor({ timeout: 10_000 });
      assert.equal(await alert.textContent(), 'load-failed');
      // Eine Endlosschleife zeigte sich hier in Dutzenden Aufrufen.
      await page.waitForTimeout(1500);
      assert.equal(versuche, 1, query);
      assert.ok((await page.evaluate('globalThis.aufrufe')) < 10, query);

      blocked = false;
      await alert.click();
      const bereit = page.locator('#bereit');
      await bereit.waitFor({ timeout: 10_000 });
      assert.equal(await bereit.textContent(), 'empty');
      await context.close();
    }
  } finally {
    app.close();
  }
});

await test('Ausfall der mitgelieferten Fassung: Der Fehler bleibt, bis man es neu verlangt', async () => {
  let blocked = true;
  const found = await frisch(
    async () => {
      const dsv = await import('/paket/web/index.mjs');
      const versuch = (promise) =>
        promise.then(
          () => 'geladen',
          (error) => error.code,
        );
      const promise = dsv.init();
      const first = await versuch(promise);
      await fetch('/wieder-da');
      const same = dsv.init() === promise && dsv.init('/eigene.wasm') === promise;
      const second = await versuch(dsv.init(undefined, { retry: true }));
      return { first, same, second, stays: dsv.init() === dsv.init(undefined, { retry: true }) };
    },
    async (page) => {
      await page.route('**/base64.mjs', (route) => (blocked ? route.abort() : route.continue()));
      await page.route('**/wieder-da', (route) => {
        blocked = false;
        return route.fulfill({ body: '' });
      });
    },
  );
  assert.deepEqual(found, { first: 'load-failed', same: true, second: 'geladen', stays: true });
});

await test('Nach einem Absturz geht es mit einer neuen Instanz weiter', async () => {
  const found = await frisch(async () => {
    const dsv = await import('/paket/web/index.mjs');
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

await browser.close();
server.close();
