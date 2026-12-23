// Führt jeden ```ts-Block der Anleitungen aus. `ausdruck; // → wert` ist eine Prüfung, und jeder
// Block muss auch die Typprüfung bestehen. Was unter „Vorher“ steht, läuft gegen 1.2.0.
//
// Dazu: Jede exportierte Angabe trägt einen Kommentar, den der Editor zeigt.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import ts from '@typescript/typescript6';

import * as dsv from '@schroeer-haren/dsv';

const root = fileURLToPath(new URL('../../', import.meta.url));
const folder = `${root}npm/tests/.doku/`;
const DATEIEN = {
  'ausschreibung.dsv8': 'ausschreibung.dsv8',
  'protokoll.dsv8': 'ergebnis-dsv8.dsv8',
  'vereinsergebnis.dsv8': 'vereinsergebnis.dsv8',
};

const blocks = ['docs/migration-2.md', 'npm/dsv/README.md', 'npm/dsv/README.en.md'].flatMap(
  (doc) => {
    const text = readFileSync(root + doc, 'utf8');
    return [...text.matchAll(/^```ts\n(.*?)^```$/gms)].map((found) => {
      const before = text.slice(0, found.index);
      const line = before.split('\n').length + 1;
      const old = before.trimEnd().endsWith('**Vorher (1.x)**');
      const name = `${(doc.split('/').at(-1) ?? '').replaceAll('.', '-')}-${String(line)}.ts`;
      return { title: `${doc}:${String(line)}`, name, old, code: found[1] ?? '' };
    });
  },
);

/** Aus `ausdruck; // → wert` wird eine Prüfung. */
const executable = ({ code, old }: (typeof blocks)[number]): string =>
  `${code.includes('; // → ') ? "import assert from 'node:assert/strict';\n" : ''}${code}`
    .replaceAll("'@schroeer-haren/dsv'", old ? "'dsv-1'" : "'@schroeer-haren/dsv'")
    .replaceAll("'@schroeer-haren/dsv/zip'", "'dsv-1/zip'")
    .replaceAll(/^(\S.*); \/\/ → (.+)$/gm, 'assert.deepEqual($1, $2);');

await test('Die Beispiele der Anleitungen', async (t) => {
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  for (const [name, source] of Object.entries(DATEIEN)) {
    cpSync(`${root}test/fixtures/synth/${source}`, folder + name);
  }
  for (const block of blocks) writeFileSync(folder + block.name, executable(block));
  assert.ok(blocks.length >= 18, `${String(blocks.length)} Beispiele`);

  for (const { title, name } of blocks) {
    await t.test(title, () => {
      const { status, stderr } = spawnSync(process.execPath, ['--no-warnings', name], {
        cwd: folder,
        encoding: 'utf8',
      });
      assert.equal(status, 0, stderr);
    });
  }

  await t.test('Typen', () => {
    writeFileSync(
      `${folder}tsconfig.json`,
      JSON.stringify({ extends: '../../tsconfig.json', include: ['*.ts'], exclude: [] }),
    );
    const { status, stdout } = spawnSync('npx', ['tsc', '--noEmit', '-p', folder], {
      cwd: `${root}npm`,
      encoding: 'utf8',
      shell: process.platform === 'win32',
    });
    assert.equal(status, 0, stdout);
  });
});

await test('Jede exportierte Angabe ist beschrieben', () => {
  const entry = `${root}npm/dsv/src/index.ts`;
  const program = ts.createProgram([entry], {
    target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
    strict: true,
    noEmit: true,
    types: [],
  });
  const checker = program.getTypeChecker();
  const source = program.getSourceFile(entry);
  const module = source && checker.getSymbolAtLocation(source);
  assert.ok(module);

  const missing: string[] = [];
  let count = 0;
  const seen = new Set<ts.Symbol>();
  const own = (symbol: ts.Symbol): boolean =>
    (symbol.declarations ?? []).some((at) =>
      /\/npm\/(shared|dsv\/src)\//.test(at.getSourceFile().fileName),
    );
  const visit = (symbol: ts.Symbol, path: string): void => {
    const target = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
    const [declaration] = target.declarations ?? [];
    if (seen.has(target) || !own(target) || declaration === undefined) return;
    // `#feld` ist von außen nicht zu sehen.
    const name = ts.getNameOfDeclaration(declaration);
    if (name !== undefined && ts.isPrivateIdentifier(name)) return;
    seen.add(target);
    const flags = ts.getCombinedModifierFlags(declaration);
    if (flags & ts.ModifierFlags.Private || /^__/.test(target.name)) return;
    const onlyNamespace = target.flags === ts.SymbolFlags.NamespaceModule;
    if (!onlyNamespace) {
      count++;
      if (target.getDocumentationComment(checker).length === 0) missing.push(path);
    }
    for (const child of target.exports?.values() ?? []) visit(child, `${path}.${child.name}`);
    for (const child of target.members?.values() ?? []) {
      if (
        child.flags &
        (ts.SymbolFlags.Property | ts.SymbolFlags.Method | ts.SymbolFlags.Accessor)
      ) {
        visit(child, `${path}.${child.name}`);
      }
    }
  };
  for (const symbol of checker.getExportsOfModule(module)) visit(symbol, symbol.name);
  console.log(`${String(count)} Angaben, ${String(missing.length)} ohne Beschreibung`);
  assert.ok(count > 300);
  assert.deepEqual(missing, []);
  // Was der Haupteinstieg zur Laufzeit hat, kennen auch seine Typen. `module.exports` fügt
  // Node.js ab 23 jedem CommonJS-Modul hinzu.
  const names = new Set([
    'module.exports',
    ...checker.getExportsOfModule(module).map(({ name }) => name),
  ]);
  assert.deepEqual(
    Object.keys(dsv).filter((name) => !names.has(name)),
    [],
  );
});
