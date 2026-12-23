// Das fertige Paket in Umgebungen, die weder ein gewöhnliches Node.js noch ein Browser sind. Jede
// liest dieselbe Datei; auf dem Bildschirm steht, welche Fassung sie bekommt.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const cwd = import.meta.dirname;
const datei = new URL('../../test/fixtures/synth/vereinsergebnis.dsv8', import.meta.url);

function run(command, ...args) {
  const { status, stdout, stderr } = spawnSync(command, args, {
    cwd,
    encoding: 'utf8',
    timeout: 120_000,
    env: { ...process.env, WRANGLER_SEND_METRICS: 'false' },
  });
  assert.equal(status, 0, stdout + stderr);
  return stdout + stderr;
}

await test('Jest mit jsdom', () => {
  console.log(run('npx', 'jest').match(/\d+ passed/g));
});

for (const environment of ['node', 'jsdom', 'happy-dom']) {
  await test(`Vitest mit ${environment}`, () => {
    const output = run('npx', 'vitest', 'run', `--environment=${environment}`, 'vitest.probe.js');
    console.log(environment, output.match(/Fassung: .*/)?.[0]);
  });
}

await test('Electron: Hauptprozess und Fenster mit Node.js', () => {
  const output = run('npx', 'electron', '--no-sandbox', 'electron.cjs');
  const found = JSON.parse(/^ERGEBNIS (.*)$/m.exec(output)?.[1] ?? '{}');
  console.log(found);
  assert.deepEqual(found, { haupt: 3, fenster: 3 });
});

await test('Cloudflare Workers', async () => {
  const child = spawn('npx', ['wrangler', 'dev', '--port', '8787'], {
    cwd,
    detached: true,
    stdio: ['ignore', 'inherit', 'inherit'],
    env: { ...process.env, WRANGLER_SEND_METRICS: 'false' },
  });
  try {
    const post = (path) =>
      fetch(`http://localhost:8787${path}`, { method: 'POST', body: readFileSync(datei) });
    let response;
    for (let i = 0; response === undefined; i++) {
      response = await post('/ohne').catch(() => undefined);
      if (i === 60) throw new Error('Der Server antwortet nicht');
      if (response === undefined) await new Promise((resolve) => setTimeout(resolve, 1000));
    }
    // Zur Laufzeit übersetzen ist dort verboten; die Meldung nennt den Weg.
    assert.match(await response.text(), /^wasm-blocked: .*dsv\.wasm/);
    assert.equal(await (await post('/mit')).text(), '3 Personen');
  } finally {
    if (child.pid !== undefined) process.kill(-child.pid);
  }
});
