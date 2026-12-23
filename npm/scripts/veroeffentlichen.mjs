// Veröffentlicht ein fertig geprüftes Paket: Vorversionen unter `next`, fertige unter `latest`.
//
// node veroeffentlichen.mjs [--echt]. Ohne `--echt` spielt npm alles nur durch.
// Ein zweiter Aufruf schadet nicht: Was schon da ist, wird verglichen und übersprungen.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { marke, vorwaerts } from './regeln.mjs';

const [real] = process.argv.slice(2);
const root = fileURLToPath(new URL('../../', import.meta.url));
const { version } = JSON.parse(readFileSync(`${root}npm/dsv/package.json`, 'utf8'));
const full = '@schroeer-haren/dsv';
const file = `schroeer-haren-dsv-${version}.tgz`;
const tag = marke(version);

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
const next = () => registry((data) => data['dist-tags'].next);

const before = await latest();
const known = await published();
if (tag === 'latest' && !vorwaerts(before, version)) {
  throw new Error(`latest steht auf ${before} und darf nicht auf ${version} zurück`);
}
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
  const args = ['publish', `./pakete/${file}`, '--tag', tag, '--access', 'public'];
  process.chdir(root);
  console.log(npm(...args, ...(real === '--echt' ? ['--provenance'] : ['--dry-run'])));
}

if (real === '--echt') {
  // Die Registry braucht nach dem Veröffentlichen einen Moment.
  const ready = async () =>
    (await published()) === integrity && (tag !== 'latest' || (await latest()) === version);
  for (let i = 0; !(await ready()); i++) {
    if (i === 20)
      throw new Error(`${full}@${version} erscheint nicht unter ${tag} in der Registry`);
    await new Promise((resolve) => setTimeout(resolve, 15_000));
  }
  // `latest` gehört der fertigen Version; eine Vorversion darf es nicht verändern.
  const wanted = tag === 'latest' ? version : before;
  const after = await latest();
  if (after !== wanted) {
    throw new Error(
      `latest steht auf ${after} statt ${wanted}: npm dist-tag add ${full}@${wanted} latest`,
    );
  }
  console.log(`${full}@${version} ist da, latest steht auf ${after}.`);

  // Wer `@next` installiert, soll nach 2.0.0 nicht auf einer Beta bleiben. Das Recht dazu ist bei npm
  // eine eigene Einstellung der Verknüpfung; ohne sie bleibt das Release trotzdem gelungen.
  // Steht dort schon eine Vorversion der nächsten Reihe, bleibt sie: 2.1.0-beta.1 vor 2.0.1.
  const current = await next();
  if (tag === 'latest' && current !== undefined && !vorwaerts(current, version)) {
    console.log(`next bleibt auf ${current}, das ist neuer als ${version}.`);
  } else if (tag === 'latest' && current !== version) {
    try {
      npm('dist-tag', 'add', `${full}@${version}`, 'next');
      console.log(`next steht jetzt auch auf ${version}.`);
    } catch {
      console.log(
        `::warning::next bleibt, wo es war. Bei npm in der Verknüpfung „Allow npm dist-tag“ ` +
          `einschalten oder von Hand: npm dist-tag add ${full}@${version} next`,
      );
    }
  }
}
