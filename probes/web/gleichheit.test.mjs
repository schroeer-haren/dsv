// Liest, prüft und schreibt jede Testdatei im Browser und nativ. Neue Listenarten und neue
// Testdateien sind von selbst dabei.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

import * as nativ from '@schroeer-haren/dsv';

import { ergebnis, summe } from './ergebnis.mjs';
import { browserName, files, fixtures, html, launch, paket, serve } from './hilfe.mjs';

await test(`Alle Testdateien ergeben in ${browserName} dasselbe wie nativ`, async () => {
  const server = await serve({
    '/': { from: html('') },
    '/paket/': { from: paket },
    '/daten/': { from: fixtures },
    '/ergebnis.mjs': { from: readFileSync(new URL('ergebnis.mjs', import.meta.url)) },
  });
  const browser = await launch();
  try {
    const page = await browser.newPage();
    await page.goto(server.url);
    const web = await page.evaluate(async (names) => {
      const dsv = await import('/paket/dist/index.js');
      const { ergebnis, summe } = await import('/ergebnis.mjs');
      await dsv.init();
      const sums = {};
      for (const name of names) {
        const data = await (await fetch(`/daten/${encodeURI(name)}`)).arrayBuffer();
        sums[name] = await summe(ergebnis(dsv, new Uint8Array(data)));
      }
      return { sums, isolated: globalThis.crossOriginIsolated };
    }, files);

    assert.equal(web.isolated, false, 'der Server setzt keine besonderen Kopfzeilen');
    const outcomes = {};
    for (const name of files) {
      const text = ergebnis(nativ, readFileSync(join(fixtures, name)));
      assert.equal(web.sums[name], await summe(text), name);
      const { lesen } = JSON.parse(text);
      const outcome = lesen.liste?.listenart ?? lesen.code;
      outcomes[outcome] = (outcomes[outcome] ?? 0) + 1;
    }
    console.log(`${browserName} ${browser.version()}: ${files.length} Dateien gleich`, outcomes);
    assert.ok(files.length >= 172);
  } finally {
    await browser.close();
    server.close();
  }
});
