// Eine Version für Rust und das npm-Paket.
//
// node version.mjs                  prüft, dass alle Stellen übereinstimmen, und nennt die Version
// node version.mjs 2.0.0-beta.1     setzt sie überall
// node version.mjs --release <tag> <vorversion: true|false> <zweige, mit Komma>
//                                   prüft ein Release und nennt seine Marke bei npm
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { pruefeRelease } from './regeln.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (file) => readFileSync(root + file, 'utf8');
const MANIFEST = /^version = "(.+)"$/m;
const PACKAGES = ['npm/dsv/package.json'];
const EXAMPLES = ['examples/react/package.json', 'examples/next/package.json'];
/** Eigene Crates in den Lockfiles; ihre Version steht unter dem Namen. */
const LOCKED = /(name = "(?:dsv-schwimmen|dsv-bridge|dsv-node|dsv-wasm|xtask)"\nversion = ")[^"]+/g;

const [first, tag, vorversion, zweige = ''] = process.argv.slice(2);
const current = MANIFEST.exec(read('Cargo.toml'))?.[1];
if (first !== undefined && first !== '--release') {
  if (!/^\d+\.\d+\.\d+(-[a-z]+\.\d+)?$/.test(first)) throw new Error(`Keine Version: ${first}`);
  const edit = (file, change) => writeFileSync(root + file, change(read(file)));
  edit('Cargo.toml', (text) => text.replace(MANIFEST, `version = "${first}"`));
  for (const file of ['Cargo.lock', 'fuzz/Cargo.lock']) {
    edit(file, (text) => text.replace(LOCKED, `$1${first}`));
  }
  const entry = (text) => text.replace(/^( {2}"version": ")[^"]+/m, `$1${first}`);
  for (const file of PACKAGES) edit(file, entry);
  for (const file of EXAMPLES) {
    edit(file, (text) => text.replace(/("@schroeer-haren\/dsv": ")[^"]+/, `$1^${first}`));
  }
  edit('npm/package-lock.json', (text) => {
    const lock = JSON.parse(text);
    lock.packages.dsv.version = first;
    return `${JSON.stringify(lock, null, 2)}\n`;
  });
  console.log(`${current} → ${first}`);
} else {
  for (const file of PACKAGES) {
    const { version } = JSON.parse(read(file));
    if (version !== current) throw new Error(`${file}: ${version}, aber Cargo.toml: ${current}`);
  }
  if (first === '--release') {
    const release = { tag, vorversion: vorversion === 'true', zweige: zweige.split(',') };
    console.log(pruefeRelease({ ...release, version: current }));
  } else {
    console.log(current);
  }
}
