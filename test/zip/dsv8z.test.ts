import { readFileSync } from 'node:fs';
import { deflateRawSync } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import { parseVereinsmeldeliste } from '../../src/index.js';
import type { DsvZipErrorCode } from '../../src/zip/index.js';
import { DsvZipError, packDsv8z, unpackDsv8z } from '../../src/zip/index.js';

const text = readFileSync('test/fixtures/synth/vereinsmeldung.dsv8', 'utf8');
const NAME = '2026-03-15-Mustersta-SVMusterstadt-Me.DSV8';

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

  it('packen keine DSV7-Datei', () => {
    const dsv7 = text.replace('Vereinsmeldeliste;8;', 'Vereinsmeldeliste;7;');
    expect(codeOf(() => packDsv8z({ name: NAME, text: dsv7 }))).toBe('invalid-content');
  });
});

describe('unpackDsv8z bei fremden Eingaben', () => {
  const packed = packDsv8z({ name: NAME, text });
  const size = new TextEncoder().encode(text).length;

  it('hält die Grenze für den entpackten Inhalt genau ein', () => {
    expect(unpackDsv8z(packed, { maxBytes: size }).text).toBe(text);
    expect(codeOf(() => unpackDsv8z(packed, { maxBytes: size - 1 }))).toBe('too-large');
  });

  it('begrenzt nach der tatsächlichen Menge, nicht nach der Angabe im Archiv', () => {
    // Das Archiv behauptet, nur 10 Bytes zu enthalten.
    const lying = patched(packed, (view) => view.setUint32(centralOf(view) + 24, 10, true));
    expect(codeOf(() => unpackDsv8z(lying, { maxBytes: 100 }))).toBe('too-large');
    expect(codeOf(() => unpackDsv8z(lying))).toBe('invalid-archive');
  });

  it('bricht bei einer ZIP-Bombe mit der Vorgabegrenze ab', () => {
    const bomb = deflateRawSync(new Uint8Array(17 * 1024 * 1024));
    const data = new Uint8Array(30 + NAME.length + bomb.length + 46 + NAME.length + 22);
    const view = new DataView(data.buffer);
    const central = 30 + NAME.length + bomb.length;
    data.set(packed.subarray(0, 30 + NAME.length));
    data.set(bomb, 30 + NAME.length);
    const from = centralOf(new DataView(packed.buffer));
    data.set(packed.subarray(from), central);
    view.setUint32(central + 20, bomb.length, true);
    view.setUint32(data.length - 22 + 16, central, true);

    expect(codeOf(() => unpackDsv8z(data))).toBe('too-large');
  });

  it.each(['../', '/', 'C:\\', 'a\u0000b'])('weist einen Namen mit „%s" zurück', (prefix) => {
    const evil = renamed(packed, prefix + 'x'.repeat(NAME.length - prefix.length));
    expect(codeOf(() => unpackDsv8z(evil))).toBe('invalid-name');
  });

  it('weist mehr als eine Datei zurück', () => {
    const two = patched(packed, (view) => view.setUint16(view.byteLength - 22 + 10, 2, true));
    expect(codeOf(() => unpackDsv8z(two))).toBe('wrong-entry-count');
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
