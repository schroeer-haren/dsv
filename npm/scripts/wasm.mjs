// Baut die Browser-Hülle nach dsv-web/native/. Braucht Rust und wasm-bindgen in der Version
// aus crates/dsv-wasm/Cargo.toml.
//
// `wasm-opt` fehlt mit Absicht: Es verkleinert die Datei, aber nicht das, was gepackt
// übertragen wird.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

const root = fileURLToPath(new URL('../..', import.meta.url));
const target = 'wasm32-unknown-unknown';
const out = `${root}npm/dsv-web/native`;
const run = (command, args) => execFileSync(command, args, { cwd: root, stdio: 'inherit' });

run('cargo', ['build', '--profile', 'wasm', '--package', 'dsv-wasm', '--target', target]);
run('wasm-bindgen', [
  ...['--target', 'web', '--no-typescript', '--out-name', 'dsv', '--out-dir', out],
  `target/${target}/wasm/dsv_wasm.wasm`,
]);

const packed = gzipSync(readFileSync(`${out}/dsv_bg.wasm`), { level: 9 });
writeFileSync(`${out}/dsv-base64.js`, `export default '${packed.toString('base64')}';\n`);
