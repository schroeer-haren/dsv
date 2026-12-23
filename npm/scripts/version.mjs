// Eine Version für Rust und beide npm-Pakete.
//
// node version.mjs                  prüft, dass alle Stellen übereinstimmen, und nennt die Version
// node version.mjs 2.0.0-beta.1     setzt sie überall
// node version.mjs --tag v2.0.0-…   prüft zusätzlich, dass ein Tag eine Vorversion davon meint
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (file) => readFileSync(root + file, 'utf8');
const MANIFEST = /^version = "(.+)"$/m;
const PACKAGES = ['npm/dsv/package.json', 'npm/dsv-web/package.json'];
const EXAMPLES = ['examples/react/package.json', 'examples/next/package.json'];
/** Eigene Crates in den Lockfiles; ihre Version steht unter dem Namen. */
const LOCKED = /(name = "(?:dsv-schwimmen|dsv-bridge|dsv-node|dsv-wasm|xtask)"\nversion = ")[^"]+/g;

const [first, tag] = process.argv.slice(2);
const current = MANIFEST.exec(read('Cargo.toml'))?.[1];
if (first !== undefined && first !== '--tag') {
  if (!/^\d+\.\d+\.\d+(-[a-z]+\.\d+)?$/.test(first)) throw new Error(`Keine Version: ${first}`);
  const edit = (file, change) => writeFileSync(root + file, change(read(file)));
  edit('Cargo.toml', (text) => text.replace(MANIFEST, `version = "${first}"`));
  for (const file of ['Cargo.lock', 'fuzz/Cargo.lock']) {
    edit(file, (text) => text.replace(LOCKED, `$1${first}`));
  }
  const entry = (text) => text.replace(/^( {2}"version": ")[^"]+/m, `$1${first}`);
  for (const file of PACKAGES) edit(file, entry);
  for (const file of EXAMPLES) {
    edit(file, (text) => text.replace(/("@schroeer-haren\/dsv-web": ")[^"]+/, `$1^${first}`));
  }
  edit('npm/package-lock.json', (text) => {
    const lock = JSON.parse(text);
    for (const name of ['dsv', 'dsv-web']) lock.packages[name].version = first;
    return `${JSON.stringify(lock, null, 2)}\n`;
  });
  console.log(`${current} → ${first}`);
} else {
  for (const file of PACKAGES) {
    const { version } = JSON.parse(read(file));
    if (version !== current) throw new Error(`${file}: ${version}, aber Cargo.toml: ${current}`);
  }
  if (first === '--tag') {
    if (tag !== `v${current}`) throw new Error(`Der Tag ${tag} passt nicht zur Version ${current}`);
    // Von hier erscheinen nur Vorversionen. 1.x kommt aus `main` und behält `latest`.
    if (!/^2\.\d+\.\d+-(alpha|beta|rc)\.\d+$/.test(current)) {
      throw new Error(`${current} ist keine Vorversion von 2.x`);
    }
  }
  console.log(current);
}
