import { readFileSync } from 'node:fs';
import { crc32, deflateRawSync } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import { parseVereinsmeldeliste } from '../../src/index.js';
import type { DsvZipErrorCode } from '../../src/zip/index.js';
import { DsvZipError, packDsv8z, unpackDsv8z } from '../../src/zip/index.js';

const text = readFileSync('test/fixtures/synth/vereinsmeldung.dsv8', 'utf8');
const NAME = '2026-03-15-Musterst-SVMusterstadt-Me.DSV8';

function codeOf(action: () => unknown): DsvZipErrorCode {
  try {
    action();
  } catch (error) {
    expect(error).toBeInstanceOf(DsvZipError);
    return (error as DsvZipError).code;
  }
  return expect.unreachable('hätte werfen müssen');
}

/** Kopie des Archivs mit geänderten Bytes. */
function patched(data: Uint8Array, patch: (view: DataView, bytes: Uint8Array) => void): Uint8Array {
  const copy = data.slice();
  patch(new DataView(copy.buffer), copy);
  return copy;
}

/** Stelle des Verzeichniseintrags, aus dem Verzeichnisende gelesen. */
const centralOf = (view: DataView): number => view.getUint32(view.byteLength - 22 + 16, true);

interface ZipFile {
  readonly name: string;
  readonly content: Uint8Array;
}

/**
 * Baut ein Archiv, wie andere Programme es schreiben. Mit `descriptor` stehen
 * Prüfsumme und Grössen erst hinter den Daten und im lokalen Kopf nur Nullen —
 * so schreiben macOS und alles, was die Grösse vorab nicht kennt.
 */
function buildZip(files: readonly ZipFile[], descriptor = false): Uint8Array {
  const chunks: Uint8Array[] = [];
  const directory: Uint8Array[] = [];
  let offset = 0;
  const push = (chunk: Uint8Array): void => {
    chunks.push(chunk);
    offset += chunk.length;
  };
  const record = (size: number, fill: (view: DataView) => void): Uint8Array => {
    const bytes = new Uint8Array(size);
    fill(new DataView(bytes.buffer));
    return bytes;
  };

  for (const { name, content } of files) {
    const encoded = new TextEncoder().encode(name);
    const packed = new Uint8Array(deflateRawSync(content));
    const checksum = crc32(content);
    const local = offset;
    const common = (view: DataView, at: number, sizes: boolean): void => {
      view.setUint16(at, 20, true);
      view.setUint16(at + 2, descriptor ? 8 : 0, true);
      view.setUint16(at + 4, 8, true);
      if (sizes) {
        view.setUint32(at + 10, checksum, true);
        view.setUint32(at + 14, packed.length, true);
        view.setUint32(at + 18, content.length, true);
      }
      view.setUint16(at + 22, encoded.length, true);
    };

    push(
      record(30, (view) => {
        view.setUint32(0, 0x04034b50, true);
        common(view, 4, !descriptor);
      }),
    );
    push(encoded);
    push(packed);
    if (descriptor) {
      push(
        record(16, (view) => {
          view.setUint32(0, 0x08074b50, true);
          view.setUint32(4, checksum, true);
          view.setUint32(8, packed.length, true);
          view.setUint32(12, content.length, true);
        }),
      );
    }
    directory.push(
      record(46, (view) => {
        view.setUint32(0, 0x02014b50, true);
        common(view, 6, true);
        view.setUint32(42, local, true);
      }),
      encoded,
    );
  }

  const start = offset;
  directory.forEach(push);
  const size = offset - start;
  push(
    record(22, (view) => {
      view.setUint32(0, 0x06054b50, true);
      view.setUint16(8, files.length, true);
      view.setUint16(10, files.length, true);
      view.setUint32(12, size, true);
      view.setUint32(16, start, true);
    }),
  );
  return new Uint8Array(Buffer.concat(chunks));
}

const utf8 = (value: string): Uint8Array => new TextEncoder().encode(value);

/** Ersetzt den Namen gleicher Länge an beiden Stellen. */
function renamed(data: Uint8Array, name: string): Uint8Array {
  const bytes = new TextEncoder().encode(name);
  expect(bytes).toHaveLength(NAME.length);
  return patched(data, (view, copy) => {
    copy.set(bytes, 30);
    copy.set(bytes, centralOf(view) + 46);
  });
}

/**
 * Von Info-ZIP (`zip`) gepackt, nicht von dieser Bibliothek: mit Zusatzfeldern,
 * deren Länge im lokalen Kopf und im Verzeichnis verschieden ist. Inhalt ist
 * `FORMAT:Vereinsmeldeliste;8;`, CRLF, `DATEIENDE`, CRLF.
 */
const FOREIGN =
  'UEsDBAoAAAAAAAC4n1tlAeqtKAAAACgAAAAJABwAYS1NZS5EU1Y4VVQJAAPwqlVp8KpVaXV4CwABBPUBAAAEAAAAAEZPUk1BVDpWZXJlaW5zbWVsZGVsaXN0ZTs4Ow0KREFURUlFTkRFDQpQSwECHgMKAAAAAAAAuJ9bZQHqrSgAAAAoAAAACQAYAAAAAAABAAAApIEAAAAAYS1NZS5EU1Y4VVQFAAPwqlVpdXgLAAEE9QEAAAQAAAAAUEsFBgAAAAABAAEATwAAAGsAAAAAAA==';

describe('packDsv8z und unpackDsv8z', () => {
  const packed = packDsv8z({ name: NAME, text });

  it('ergeben denselben Namen und Text', () => {
    expect(unpackDsv8z(packed)).toEqual({ name: NAME, text });
    expect(packed.length).toBeLessThan(text.length);
    expect(parseVereinsmeldeliste(unpackDsv8z(packed).text).ok).toBe(true);
  });

  it('packen gleichen Inhalt zu gleichen Bytes', () => {
    expect(packDsv8z({ name: NAME, text })).toEqual(packed);
  });

  it('lesen auch ein Archiv eines anderen Programms', () => {
    expect(unpackDsv8z(new Uint8Array(Buffer.from(FOREIGN, 'base64')))).toEqual({
      name: 'a-Me.DSV8',
      text: 'FORMAT:Vereinsmeldeliste;8;\r\nDATEIENDE\r\n',
    });
  });

  it('kommen mit einem Ausschnitt eines grösseren Puffers zurecht', () => {
    const buffer = new Uint8Array(packed.length + 20);
    buffer.set(packed, 7);
    expect(unpackDsv8z(buffer.subarray(7, 7 + packed.length)).text).toBe(text);
  });

  it.each(['a.DSV7', 'a.txt', '.DSV8', 'x/a.DSV8', '..\\a.DSV8', ''])(
    'packen nicht unter dem Namen „%s"',
    (name) => {
      expect(codeOf(() => packDsv8z({ name, text }))).toBe('invalid-name');
    },
  );

  it.each([
    ['ein BOM', `\uFEFF${text}`],
    ['eine einzelne Surrogathälfte', text.replace('Muster, Mia', 'Muster, \uD800')],
  ])('packen keinen Text, der %s enthält', (_name, broken) => {
    expect(broken).not.toBe(text);
    expect(codeOf(() => packDsv8z({ name: NAME, text: broken }))).toBe('invalid-content');
  });

  it('packen auch Zeichen ausserhalb der BMP', () => {
    const emoji = text.replace('Muster, Mia', 'Muster, 😀');
    expect(unpackDsv8z(packDsv8z({ name: NAME, text: emoji })).text).toBe(emoji);
  });

  it('packen keine DSV7-Datei', () => {
    const dsv7 = text.replace('Vereinsmeldeliste;8;', 'Vereinsmeldeliste;7;');
    expect(codeOf(() => packDsv8z({ name: NAME, text: dsv7 }))).toBe('invalid-content');
  });
});

describe('unpackDsv8z bei Archiven von macOS', () => {
  const metadata = { name: `__MACOSX/._${NAME}`, content: new Uint8Array(163) };
  const folder = { name: '__MACOSX/', content: new Uint8Array(0) };
  const file = { name: NAME, content: utf8(text) };

  it.each([true, false])('übergeht die Beigaben unter __MACOSX/ (Data Descriptor: %s)', (dd) => {
    const archive = buildZip([file, folder, metadata], dd);
    expect(unpackDsv8z(archive)).toEqual({ name: NAME, text });
    // Die Reihenfolge der Einträge ist nicht festgelegt.
    expect(unpackDsv8z(buildZip([metadata, file], dd)).name).toBe(NAME);
  });

  it('liest auch eine einzelne Datei mit Data Descriptor', () => {
    expect(unpackDsv8z(buildZip([file], true))).toEqual({ name: NAME, text });
  });

  it('verlangt daneben weiter genau eine Datei', () => {
    const second = { name: 'zweite.DSV8', content: utf8(text) };
    expect(codeOf(() => unpackDsv8z(buildZip([file, second, metadata])))).toBe('wrong-entry-count');
    expect(codeOf(() => unpackDsv8z(buildZip([folder, metadata])))).toBe('wrong-entry-count');
    expect(codeOf(() => unpackDsv8z(buildZip([])))).toBe('wrong-entry-count');
    // Nur der Ordner selbst ist gemeint, nicht jeder ähnliche Name.
    const similar = { name: '__MACOSX.DSV8', content: utf8(text) };
    expect(codeOf(() => unpackDsv8z(buildZip([file, similar])))).toBe('wrong-entry-count');
  });

  it('zählt die Beigaben zur Grenze mit', () => {
    const archive = buildZip([file, metadata]);
    const total = file.content.length + metadata.content.length;
    expect(unpackDsv8z(archive, { maxBytes: total }).text).toBe(text);
    expect(codeOf(() => unpackDsv8z(archive, { maxBytes: total - 1 }))).toBe('too-large');
  });
});

describe('unpackDsv8z bei fremden Eingaben', () => {
  const packed = packDsv8z({ name: NAME, text });
  const size = new TextEncoder().encode(text).length;

  it('hält die Grenze für den entpackten Inhalt genau ein', () => {
    expect(unpackDsv8z(packed, { maxBytes: size }).text).toBe(text);
    expect(codeOf(() => unpackDsv8z(packed, { maxBytes: size - 1 }))).toBe('too-large');
  });

  it.each([Number.NaN, Infinity, -1, 1.5])('nimmt %s nicht als Grenze an', (maxBytes) => {
    expect(codeOf(() => unpackDsv8z(packed, { maxBytes }))).toBe('invalid-option');
  });

  it('nimmt 0 als Grenze an', () => {
    expect(codeOf(() => unpackDsv8z(packed, { maxBytes: 0 }))).toBe('too-large');
  });

  it('weist ein grosses Archiv mit der Vorgabegrenze ab', () => {
    const big = buildZip([{ name: NAME, content: new Uint8Array(17 * 1024 * 1024) }]);
    expect(codeOf(() => unpackDsv8z(big))).toBe('too-large');
  });

  it('entpackt nicht mehr, als das Archiv angibt', () => {
    // Gibt 10 Bytes an, enthält aber 17 MiB: Die Prüfung gegen `maxBytes`
    // besteht es, das Entpacken bricht trotzdem ab.
    const bomb = buildZip([{ name: NAME, content: new Uint8Array(17 * 1024 * 1024) }]);
    const lying = patched(bomb, (view) => view.setUint32(centralOf(view) + 24, 10, true));
    expect(codeOf(() => unpackDsv8z(lying))).toBe('invalid-archive');
  });

  it.each(['../', '/', 'C:\\', 'a\u0000b'])('weist einen Namen mit „%s" zurück', (prefix) => {
    const evil = renamed(packed, prefix + 'x'.repeat(NAME.length - prefix.length));
    expect(codeOf(() => unpackDsv8z(evil))).toBe('invalid-name');
  });

  it('bemerkt ein Verzeichnis mit weniger Einträgen als angegeben', () => {
    const two = patched(packed, (view) => view.setUint16(view.byteLength - 22 + 10, 2, true));
    expect(codeOf(() => unpackDsv8z(two))).toBe('invalid-archive');
  });

  it('weist ein verschlüsseltes Archiv zurück', () => {
    const encrypted = patched(packed, (view) => {
      const flags = centralOf(view) + 8;
      view.setUint16(flags, view.getUint16(flags, true) | 1, true);
    });
    expect(codeOf(() => unpackDsv8z(encrypted))).toBe('unsupported-archive');
  });

  it('bemerkt einen veränderten Inhalt', () => {
    const damaged = patched(packed, (view) => {
      const checksum = centralOf(view) + 16;
      view.setUint32(checksum, view.getUint32(checksum, true) ^ 1, true);
    });
    expect(codeOf(() => unpackDsv8z(damaged))).toBe('invalid-archive');
  });

  it('weist einen Inhalt zurück, der kein UTF-8 ist', () => {
    // Unkomprimiert abgelegt, damit sich ein Byte gezielt ändern lässt; die
    // Prüfsumme gehört zum Byte 0xFF.
    const stored = new Uint8Array(30 + 1 + 1 + 46 + 1 + 22);
    const view = new DataView(stored.buffer);
    view.setUint32(0, 0x04034b50, true);
    view.setUint16(26, 1, true);
    stored.set([0x61, 0xff], 30);
    view.setUint32(32, 0x02014b50, true);
    view.setUint32(32 + 16, 0xff000000, true);
    view.setUint32(32 + 20, 1, true);
    view.setUint32(32 + 24, 1, true);
    view.setUint16(32 + 28, 1, true);
    stored[32 + 46] = 0x61;
    view.setUint32(79, 0x06054b50, true);
    view.setUint16(79 + 10, 1, true);
    view.setUint32(79 + 16, 32, true);

    expect(codeOf(() => unpackDsv8z(stored))).toBe('invalid-content');
  });

  it('wirft bei jeder Verstümmelung einen DsvZipError', () => {
    for (let length = 0; length < packed.length; length += 7) {
      codeOf(() => unpackDsv8z(packed.subarray(0, length)));
    }
    codeOf(() => unpackDsv8z(new TextEncoder().encode(text)));
  });
});
