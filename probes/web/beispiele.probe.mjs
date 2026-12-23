// Baut die Beispiele aus dem gepackten Paket und öffnet sie, im Entwicklungsmodus und fertig.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { join } from 'node:path';
import { test } from 'node:test';

import { browserName, fixtures, launch, serve, STRICT } from './hilfe.mjs';

const examples = new URL('../../examples/', import.meta.url).pathname;
const datei = join(fixtures, 'real/gh-dsvparser-sdm26.dsv7');
const falsch = join(fixtures, 'synth/README.md');

const browser = await launch();

async function freePort() {
  const server = createServer();
  await new Promise((resolve) => server.listen(0, resolve));
  const { port } = server.address();
  await new Promise((resolve) => server.close(resolve));
  return port;
}

/** Startet einen Server aus einem Beispiel, wartet auf ihn und beendet ihn danach. */
async function mitServer(folder, args, use) {
  const port = await freePort();
  // Eigene Prozessgruppe, damit auch die Kinder von `npx` enden.
  const child = spawn('npx', [...args, String(port)], {
    cwd: join(examples, folder),
    detached: true,
    stdio: ['ignore', 'inherit', 'inherit'],
    env: { ...process.env, NEXT_TELEMETRY_DISABLED: '1' },
  });
  try {
    const url = `http://localhost:${port}`;
    for (let i = 0; ; i++) {
      const ready = await fetch(url).then(
        ({ ok }) => ok,
        () => false,
      );
      if (ready) return await use(url);
      if (i === 60) throw new Error(`${folder}: Der Server antwortet nicht`);
      await new Promise((resolve) => setTimeout(resolve, 1000));
    }
  } finally {
    if (child.pid !== undefined) process.kill(-child.pid);
  }
}

async function pruefe(url, labels) {
  const context = await browser.newContext();
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  try {
    await page.goto(url, { waitUntil: 'networkidle' });
    assert.equal(await page.evaluate('globalThis.crossOriginIsolated'), false);
    for (const label of labels) {
      const input = page.getByLabel(label, { exact: true });
      const area = input.locator('xpath=..');
      await input.setInputFiles(datei);
      await area.getByText('1118 Personen').waitFor({ timeout: 30_000 });
      await input.setInputFiles(falsch);
      await area.getByRole('alert').filter({ hasText: 'keine DSV-Datei' }).waitFor();
    }
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }
}

const react = ['Ergebnisdatei: Unmittelbar', 'Ergebnisdatei: Im Worker'];

await test(`Vite, Entwicklungsmodus (${browserName})`, () =>
  mitServer('react', ['vite', '--strictPort', '--port'], (url) => pruefe(url, react)));

await test(`Vite, fertig gebaut, strenge Content-Security-Policy (${browserName})`, async () => {
  const headers = { 'content-security-policy': STRICT };
  const server = await serve({ '/': { from: join(examples, 'react/dist'), headers } });
  try {
    await pruefe(server.url, react);
    // Die Datei steckt im nachgeladenen Skript; einzeln kopierte Bundler sie nur unnütz mit.
    assert.ok(!server.requests.some((path) => path.endsWith('.wasm')));
  } finally {
    server.close();
  }
});

await test(`Next.js, Entwicklungsmodus (${browserName})`, () =>
  mitServer('next', ['next', 'dev', '--port'], (url) => pruefe(url, ['Ergebnisdatei'])));

await test(`Next.js, fertig gebaut, mit Content-Security-Policy (${browserName})`, () =>
  mitServer('next', ['next', 'start', '--port'], (url) => pruefe(url, ['Ergebnisdatei'])));

await test(`Next.js mit dem Einstieg /web, ohne Einstellung (${browserName})`, () =>
  mitServer('next-web', ['next', 'start', '--port'], (url) => pruefe(url, ['Ergebnisdatei'])));

await test('Der Browser bekommt nur das WebAssembly', () => {
  for (const folder of ['react/dist', 'next/.next/static', 'next-web/.next/static']) {
    const root = join(examples, folder);
    const files = readdirSync(root, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => join(entry.parentPath, entry.name));
    assert.ok(files.length > 0, folder);
    const native = files.filter(
      (file) => file.endsWith('.node') || readFileSync(file, 'utf8').includes('linux-x64-gnu'),
    );
    assert.deepEqual(native, [], folder);
  }
});

await browser.close();
