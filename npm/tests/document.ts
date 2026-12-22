// `DsvDocument` über die Hülle. Die Regeln selbst prüft `crates/dsv/tests/document.rs`.
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { DsvDocument, type FieldEdit, isDsvError } from '@schroeer-haren/dsv';

const text =
  '\uFEFF(* Erzeuger *)\r\nFORMAT:Vereinsergebnisliste;8;\n' +
  '(* neu *) ABSCHNITT: 1 ;15.03.2026;09:00;N; (* früh *)\r\nconstructor:1;\nABSCHNITT:2;\r(* offen';

await test('Zeilen und Elemente', () => {
  for (const input of [text, new TextEncoder().encode(text)]) {
    const document = DsvDocument.parse(input);
    assert.equal(document.text, text);
    assert.equal(document.listenart, 'Vereinsergebnisliste');
    assert.equal(document.version, '8');
    const lines = document.lines();
    assert.equal(lines.map((line) => line.text + line.ending).join(''), text);
    assert.deepEqual(
      lines.map(({ kind }) => kind),
      ['comment', 'element', 'element', 'element', 'element', 'comment'],
    );
    assert.deepEqual(lines[4], { number: 5, text: 'ABSCHNITT:2;', ending: '\r', kind: 'element' });
  }

  const [format, abschnitt, unbekannt, kurz] = DsvDocument.parse(text).elements();
  assert.equal(format?.field('version'), '8');
  assert.equal(abschnitt?.line, 3);
  assert.deepEqual(abschnitt.fields, ['1', '15.03.2026', '09:00', 'N']);
  assert.equal(abschnitt.leadingComment, '(* neu *)');
  assert.equal(abschnitt.comment, '(* früh *)');
  assert.equal(abschnitt.fieldNames[1], 'abschnittsdatum');
  assert.equal(abschnitt.field('abschnittsdatum'), '15.03.2026');
  assert.equal(abschnitt.field('toString'), undefined);
  assert.deepEqual(unbekannt?.fieldNames, []);
  assert.equal(kurz?.field('abschnittsdatum'), undefined);
});

await test('Felder ändern, alle oder keins', () => {
  const document = DsvDocument.parse(text);
  const change = { line: 3, field: 'abschnittsdatum', value: '16.03.2026' };
  for (const [edit, code] of [
    [{ line: 1, field: 'abschnittsdatum', value: 'x' }, 'no-element'],
    [{ line: 3, field: 'datum', value: 'x' }, 'unknown-field'],
    [{ line: 3, field: 'abschnittsdatum', value: 'a;b' }, 'forbidden-character'],
    [{ line: 3, field: 'abschnittsdatum', value: '*)' }, 'not-representable'],
    [{ line: 3, field: 'abschnittsdatum', value: 1 as unknown as string }, 'invalid-input'],
  ] as [FieldEdit, string][]) {
    assert.throws(
      () => document.setFields([change, edit]),
      (error) => isDsvError(error) && error.code === code,
    );
    assert.equal(document.text, text);
  }
  document.setFields(new Set([change]));
  assert.equal(document.text, text.replace('15.03.2026', '16.03.2026'));
  assert.equal(document.elements()[1]?.field('abschnittsdatum'), '16.03.2026');
  document.setField(3, 'abschnittsdatum', '15.03.2026');
  assert.equal(document.text, text);
});

await test('DSV6 und unbekannte Listen', () => {
  const alt = DsvDocument.parse('FORMAT:Wettkampfergebnisliste;6;\nABSCHNITT:1;2;');
  assert.equal(alt.version, '6');
  assert.deepEqual(alt.elements()[1]?.fields, ['1', '2']);
  assert.equal(alt.elements()[1]?.field('abschnittsnr'), undefined);
  assert.equal(DsvDocument.parse('irgendwas').listenart, undefined);
  const endings = DsvDocument.parse('a\r\r\nb\r\nc\rd\n\r').lines();
  assert.deepEqual(
    endings.map(({ ending }) => ending),
    ['\r\r\n', '\r\n', '\r', '\n', '\r'],
  );
});

/** Vorher brauchten 5 MB Leerzeilen 1,5 GB, und 10 MB scheiterten. */
await test('Große Dateien aus Leerzeilen', () => {
  const size = 10_000_000;
  const before = process.memoryUsage().rss;
  const document = DsvDocument.parse('\n'.repeat(size));
  assert.equal(document.elements().length, 0);
  assert.equal(document.text.length, size);
  const used = (process.memoryUsage().rss - before) / 1e6;
  console.log(`10 MB Leerzeilen: ${used.toFixed(0)} MB Speicher`);
  assert.ok(used < 400, `${String(used)} MB`);
});
