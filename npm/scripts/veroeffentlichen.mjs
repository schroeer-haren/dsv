// Veröffentlicht ein fertig geprüftes Paket unter der Marke `next`, nie unter `latest`.
//
// node veroeffentlichen.mjs dsv|dsv-web [--echt]. Ohne `--echt` spielt npm alles nur durch.
// Ein zweiter Aufruf schadet nicht: Was schon da ist, wird verglichen und übersprungen.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const [name, real] = process.argv.slice(2);
const root = fileURLToPath(new URL('../../', import.meta.url));
const { version } = JSON.parse(readFileSync(`${root}npm/${name}/package.json`, 'utf8'));
const full = `@schroeer-haren/${name}`;
const file = `schroeer-haren-${name}-${version}.tgz`;
if (!/^2\.\d+\.\d+-(alpha|beta|rc)\.\d+$/.test(version))
  throw new Error(`Keine Vorversion: ${version}`);

const bytes = readFileSync(`${root}pakete/${file}`);
const digest = (algorithm, encoding) => createHash(algorithm).update(bytes).digest(encoding);
const sums = readFileSync(`${root}pakete/SHA256SUMS`, 'utf8');
if (!sums.includes(`${digest('sha256', 'hex')}  ${file}`)) throw new Error(`${file} ist verändert`);
const integrity = `sha512-${digest('sha512', 'base64')}`;

const npm = (...args) =>
  execFileSync('npm', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
/** Eine Angabe aus der Registry; `undefined`, solange es das Paket oder die Version nicht gibt. */
async function registry(path) {
  const response = await fetch(`https://registry.npmjs.org/${full.replace('/', '%2f')}`, {
    headers: { 'cache-control': 'no-cache' },
  });
  if (response.status === 404) return undefined;
  if (!response.ok) throw new Error(`Die Registry antwortet mit ${response.status}`);
  return path(await response.json());
}

const published = () => registry((data) => data.versions[version]?.dist.integrity);
const latest = () => registry((data) => data['dist-tags'].latest);

const before = await latest();
const known = await published();
if (known !== undefined) {
  const same = known === integrity;
  if (!same && real === '--echt') {
    throw new Error(`${full}@${version} gibt es schon, mit anderem Inhalt`);
  }
  console.log(
    same
      ? `${full}@${version} ist schon veröffentlicht.`
      : `${full}@${version} gibt es schon. Vor dem nächsten Release braucht es eine neue Version.`,
  );
} else {
  const args = ['publish', `./pakete/${file}`, '--tag', 'next', '--access', 'public'];
  process.chdir(root);
  console.log(npm(...args, ...(real === '--echt' ? ['--provenance'] : ['--dry-run'])));
}

if (real === '--echt') {
  // Die Registry braucht nach dem Veröffentlichen einen Moment.
  for (let i = 0; (await published()) !== integrity; i++) {
    if (i === 20) throw new Error(`${full}@${version} erscheint nicht in der Registry`);
    await new Promise((resolve) => setTimeout(resolve, 15_000));
  }
  const after = await latest();
  if (before !== undefined && after !== before) {
    throw new Error(
      `latest ist von ${before} auf ${after} gesprungen: npm dist-tag add ${full}@${before} latest`,
    );
  }
  console.log(`${full}@${version} ist da, latest bleibt ${after}.`);
}
