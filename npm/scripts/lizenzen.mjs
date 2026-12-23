// Schreibt THIRD-PARTY-LICENSES in beide Pakete: alles, was in den Binärdateien steckt, mit den
// Lizenztexten. Die CI ruft dies auf und meldet jede Abweichung vom eingecheckten Stand.
//
// Braucht Rust mit `rust-src`: Auch die Standardbibliothek ist eingebaut und bringt eigene
// Bibliotheken mit. Makros und Bauhilfen fehlen, weil von ihnen nichts in der Datei landet.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const run = (command, args) =>
  execFileSync(command, args, {
    cwd: root,
    encoding: 'utf8',
    maxBuffer: 2 ** 28,
    // Die Standardbibliothek benutzt Einstellungen, die sonst nur Nightly kennt.
    env: { ...process.env, RUSTC_BOOTSTRAP: '1' },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
const sysroot = run('rustc', ['--print', 'sysroot']).trim();
const rustDocs = join(sysroot, 'share/doc/rust');

const { napi } = JSON.parse(readFileSync(`${root}npm/dsv/package.json`, 'utf8'));
const PAKETE = {
  dsv: { crate: 'dsv-node', targets: napi.targets },
  'dsv-web': { crate: 'dsv-wasm', targets: ['wasm32-unknown-unknown'] },
};
const QUELLEN = [
  { manifest: `${root}Cargo.toml` },
  {
    manifest: join(sysroot, 'lib/rustlib/src/rust/library/Cargo.toml'),
    crate: 'std',
    features: ['--features', 'backtrace,panic-unwind'],
  },
];

/** Die Crates von napi-rs enthalten ihre Lizenz nicht; so steht sie in deren Repository. */
const NAPI = `MIT License

Copyright (c) 2020-present LongYinan

`;

const metadata = QUELLEN.map(({ manifest }) => {
  const args = [
    ...['metadata', '--format-version', '1', '--locked', '--all-features'],
    ...['--manifest-path', manifest],
  ];
  const { packages } = JSON.parse(run('cargo', args));
  return new Map(packages.map((entry) => [`${entry.name} v${entry.version}`, entry]));
});

/** Alle fremden Crates, die für diese Ziele übersetzt werden. */
function crates({ crate, targets }) {
  const found = new Map();
  for (const [i, { manifest, crate: own = crate, features = [] }] of QUELLEN.entries()) {
    for (const target of targets) {
      const tree = run('cargo', [
        ...['tree', '--locked', '--manifest-path', manifest, '--package', own, ...features],
        ...['--target', target, '--edges', 'normal,no-proc-macro'],
        ...['--prefix', 'none', '--format', '{p}'],
      ]);
      for (const line of tree.split('\n')) {
        const [key] = /^\S+ v\S+/.exec(line) ?? [];
        if (key === undefined) continue;
        const entry = metadata[i].get(key);
        if (entry === undefined) throw new Error(`cargo metadata kennt ${key} nicht`);
        if (entry.source !== null) found.set(key, entry);
      }
    }
  }
  return [...found].toSorted(([a], [b]) => (a < b ? -1 : 1));
}

const clean = (text) =>
  text
    .replaceAll('\r\n', '\n')
    .replaceAll(/[ \t]+$/gm, '')
    .trim();

const license = (name) => clean(readFileSync(join(rustDocs, 'licenses', `${name}.txt`), 'utf8'));
/** Der MIT-Text ohne seine Kopfzeilen. */
const MIT = license('MIT').replace(/^[^]*?(?=Permission is hereby)/, '');

/** Die Lizenztexte eines Crates. Wo MIT zur Wahl steht, genügt dieser Text. */
function texts({ name, license: terms, manifest_path: manifest }) {
  const folder = dirname(manifest);
  const files = readdirSync(folder)
    .filter((file) => /^(un)?licen[sc]e|^copying|^notice/i.test(file))
    .toSorted();
  if (files.length === 0 && name.startsWith('napi') && terms === 'MIT') return [NAPI + MIT];
  if (files.length === 0) throw new Error(`${name} (${terms}) enthält keinen Lizenztext`);
  const mit = files.filter((file) => /mit/i.test(file));
  const choice = /\bMIT\b/.test(terms ?? '') && !/\bAND\b/.test(terms) && mit.length > 0;
  const notices = files.filter((file) => /^notice/i.test(file));
  return (choice ? [...mit, ...notices] : files).map((file) =>
    clean(readFileSync(join(folder, file), 'utf8')),
  );
}

/** Was die Standardbibliothek über ihren eigenen Code sagt, aus der mitgelieferten Übersicht. */
function rust() {
  const html = readFileSync(join(rustDocs, 'COPYRIGHT-library.html'), 'utf8');
  const [, section] = /<h2 id="in-tree-files">.*?<\/h2>(.*?)<h2 id="out-of-tree/s.exec(html) ?? [];
  if (section === undefined) throw new Error('COPYRIGHT-library.html hat eine andere Form');
  const signs = { '#34': '"', '#38': '&', '#39': "'", '#60': '<', '#62': '>' };
  const text = section
    .replaceAll(/<[^>]*>/g, '')
    .replaceAll(/&(#\d+);/g, (all, sign) => signs[sign] ?? all)
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .join('\n')
    .replaceAll(/\n(?=File\/Directory:)/g, '\n\n');
  const names = ['MIT', 'Apache-2.0', 'LLVM-exception', 'Unicode-3.0', 'BSD-2-Clause'];
  return [text, ...names.map(license)].join(`\n\n${'- '.repeat(20).trim()}\n\n`);
}

const RULE = '-'.repeat(80);
const toolchain = readFileSync(`${root}rust-toolchain.toml`, 'utf8');
const std = `The Rust Standard Library ${/^channel = "(.+)"$/m.exec(toolchain)[1]}`;

for (const [name, source] of Object.entries(PAKETE)) {
  const used = crates(source);
  const byText = new Map();
  for (const [key, entry] of used) {
    for (const text of texts(entry)) byText.set(text, [...(byText.get(text) ?? []), key]);
  }
  const parts = [
    `@schroeer-haren/${name} is licensed under the MIT License, see LICENSE.\n` +
      'Its compiled files contain the software listed here.',
    [`${std} (Apache-2.0 OR MIT)`, ...used.map(([key, entry]) => `${key} (${entry.license})`)].join(
      '\n',
    ),
    ...[...byText].map(([text, users]) => `${users.join('\n')}\n\n${text}`),
    `${std}\n\n${rust()}`,
  ];
  writeFileSync(`${root}npm/${name}/THIRD-PARTY-LICENSES`, `${parts.join(`\n\n${RULE}\n\n`)}\n`);
  console.log(`${name}: ${used.length} Bibliotheken, ${byText.size} Texte`);
}
