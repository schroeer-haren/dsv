// Was ein Editor zu den Typen zeigt: Doku-Kommentare, auch durch `Input<T>` hindurch.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import ts from '@typescript/typescript6';

const root = fileURLToPath(new URL('..', import.meta.url));
const file = `${root}tests/types/editor.ts`;
const source = `
import { read, type Ergebnisliste, type Input } from '@schroeer-haren/dsv';
const a: Ergebnisliste.Person = null!;
a.dsvId;
const b: Input<Ergebnisliste.Person> = null!;
b.dsvId; b.name; b.starts;
read('', { expect: 'Ergebnisliste' }).liste;
`;

const host: ts.LanguageServiceHost = {
  getCompilationSettings: () => ({
    strict: true,
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
    target: ts.ScriptTarget.ES2022,
    types: [],
  }),
  getScriptFileNames: () => [file],
  getScriptVersion: () => '1',
  getScriptSnapshot: (name) => {
    const text = name === file ? source : ts.sys.readFile(name);
    return text === undefined ? undefined : ts.ScriptSnapshot.fromString(text);
  },
  getCurrentDirectory: () => root,
  getDefaultLibFileName: ts.getDefaultLibFilePath,
  fileExists: (name) => name === file || ts.sys.fileExists(name),
  readFile: ts.sys.readFile,
  directoryExists: ts.sys.directoryExists,
  getDirectories: ts.sys.getDirectories,
  ...(ts.sys.realpath === undefined ? {} : { realpath: ts.sys.realpath }),
};
const service = ts.createLanguageService(host);

function hover(text: string): { type: string; doc: string } {
  const info = service.getQuickInfoAtPosition(file, source.indexOf(text) + text.length - 1);
  return {
    type: ts.displayPartsToString(info?.displayParts),
    doc: ts.displayPartsToString(info?.documentation),
  };
}

await test('Die ausgelieferten Typen übersetzen ohne Fehler', () => {
  const messages = service
    .getSemanticDiagnostics(file)
    .map((d) => ts.flattenDiagnosticMessageText(d.messageText, '\n'));
  assert.deepEqual(messages, []);
});

await test('Der Editor zeigt die Doku-Kommentare', () => {
  assert.match(hover('a.dsvId').doc, /DSV-ID/);
  assert.match(hover('b.dsvId').doc, /DSV-ID/);
  assert.match(hover('b.name').doc, /Nachname, Vorname/);
  assert.match(hover('b.starts').doc, /Einzelstarts/);
  assert.match(hover('import { read').doc, /Liest eine DSV-Datei/);
});

await test('Der Editor nennt die Typen beim Namen', () => {
  assert.match(hover(').liste').type, /Ergebnisliste$/);
  assert.match(hover('a.dsvId').type, /number \| undefined/);
});
