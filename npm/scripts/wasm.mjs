// Baut die Browser-Hülle nach dsv/web/. Braucht Rust und wasm-bindgen in der Version
// aus crates/dsv-wasm/Cargo.toml.
//
// `wasm-opt` fehlt mit Absicht: Es verkleinert die Datei, aber nicht das, was gepackt
// übertragen wird.
import { execFileSync } from 'node:child_process';
import { appendFileSync, copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import zopfli from '@gfx/zopfli';

const root = fileURLToPath(new URL('../..', import.meta.url));
const target = 'wasm32-unknown-unknown';
const raw = `${root}target/wasm-bindgen`;
const out = `${root}npm/dsv/web`;
const run = (command, args) => execFileSync(command, args, { cwd: root, stdio: 'inherit' });

run('cargo', ['build', '--profile', 'wasm', '--package', 'dsv-wasm', '--target', target]);
run('wasm-bindgen', [
  ...['--target', 'web', '--no-typescript', '--out-name', 'dsv', '--out-dir', raw],
  // `init()` übergibt immer ein fertiges Modul. Mit dem üblichen Verweis auf die Datei kopierten
  // Bundler sie zusätzlich in jede Anwendung.
  '--omit-default-module-path',
  // Nach einem Absturz ist die Instanz unbrauchbar; damit entsteht sofort eine neue.
  '--experimental-reset-state-function',
  `target/${target}/wasm/dsv_wasm.wasm`,
]);

// Wer `dsv.wasm` selbst ausliefert, vergisst sie leicht beim Aktualisieren. Die Version steht
// deshalb in der Datei, als eigener Abschnitt, und `init()` vergleicht sie.
const [, version] = /^version = "(.+)"$/m.exec(readFileSync(`${root}Cargo.toml`, 'utf8'));
// `init()` übergibt immer ein fertiges Modul. Die erzeugte Prüfung darauf scheitert, wenn es aus einer
// anderen Umgebung stammt, etwa in Edge-Routen von Next.js, und übersetzte es noch einmal.
const glue = readFileSync(`${raw}/dsv.js`, 'utf8');
const check =
  /    if \(!\(module instanceof WebAssembly\.Module\)\) \{\n +module = new WebAssembly\.Module\(module\);\n    \}\n/;
if (!check.test(glue)) throw new Error('wasm-bindgen erzeugt initSync anders als erwartet');
writeFileSync(
  `${out}/glue.mjs`,
  `${glue.replace(check, '')}\nexport const VERSION = '${version}';\n`,
);
copyFileSync(`${raw}/dsv_bg.wasm`, `${out}/dsv.wasm`);
const text = (value) => [Buffer.byteLength(value), ...Buffer.from(value)];
const section = [...text('dsv-version'), ...Buffer.from(version)];
appendFileSync(`${out}/dsv.wasm`, Uint8Array.of(0, section.length, ...section));

// Dasselbe Format wie gzip, ein Zwanzigstel kleiner. Das Packen dauert dafür einige Sekunden.
const packed = await zopfli.gzipAsync(readFileSync(`${out}/dsv.wasm`), { numiterations: 50 });
writeFileSync(`${out}/base64.mjs`, `export default '${Buffer.from(packed).toString('base64')}';\n`);
