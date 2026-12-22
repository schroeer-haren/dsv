import { deflateRawSync, inflateRawSync } from 'node:zlib';
import { parseDsv } from '../parse/parse-dsv.js';

export type DsvZipErrorCode =
  /** Keine oder eine beschädigte ZIP-Datei. */
  | 'invalid-archive'
  /** Verschlüsselt, ZIP64, mehrteilig oder anders als mit Deflate gepackt. */
  | 'unsupported-archive'
  /** Nicht genau eine Datei im Archiv. */
  | 'wrong-entry-count'
  /** Name mit Pfad oder Steuerzeichen, oder beim Packen nicht auf `.DSV8` endend. */
  | 'invalid-name'
  /** Der entpackte Inhalt übersteigt `maxBytes`. */
  | 'too-large'
  /** Der entpackte Inhalt ist kein UTF-8, der zu packende keine DSV8-Datei. */
  | 'invalid-content'
  /** `maxBytes` ist keine endliche, nicht negative ganze Zahl. */
  | 'invalid-option';

/** Fehler beim Packen oder Entpacken einer `.DSV8z`-Datei. */
export class DsvZipError extends Error {
  constructor(
    readonly code: DsvZipErrorCode,
    message: string,
  ) {
    super(`${code}: ${message}`);
    this.name = 'DsvZipError';
  }
}

export interface UnpackOptions {
  /**
   * Höchstgrösse des entpackten Inhalts in Bytes; Vorgabe 16 MiB. Gezählt wird
   * alles im Archiv, auch die Beigaben von macOS.
   */
  readonly maxBytes?: number;
}

export interface UnpackedDsv8z {
  /** Dateiname im Archiv, stets ohne Pfad. */
  readonly name: string;
  readonly text: string;
}

/** Die grössten echten Dateien liegen bei wenigen MB. */
const DEFAULT_MAX_BYTES = 16 * 1024 * 1024;

/** `__MACOSX/` als Bytes. */
const MACOS_FOLDER = [0x5f, 0x5f, 0x4d, 0x41, 0x43, 0x4f, 0x53, 0x58, 0x2f];

const LOCAL_HEADER = 0x04034b50;
const CENTRAL_HEADER = 0x02014b50;
const END_OF_DIRECTORY = 0x06054b50;

const LOCAL_HEADER_SIZE = 30;
const CENTRAL_HEADER_SIZE = 46;
const END_OF_DIRECTORY_SIZE = 22;

const DEFLATE = 8;
const STORED = 0;
const FLAG_ENCRYPTED = 0x0001;
const FLAG_UTF8 = 0x0800;
/** Fester Zeitstempel (01.01.1980): Gleicher Inhalt ergibt gleiche Bytes. */
const DOS_DATE = 0x0021;

/** Prüfsumme nach CRC-32; `zlib.crc32` gibt es in Node 18 noch nicht. */
function crc32(data: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of data) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

/** Ein blosser Dateiname: kein Pfad, keine Steuerzeichen, nicht `.` oder `..`. */
function isPlainName(name: string): boolean {
  if (name === '' || name === '.' || name === '..' || /[/\\:]/.test(name)) return false;

  for (const character of name) {
    const codePoint = character.codePointAt(0) ?? 0;
    if (codePoint < 0x20 || (codePoint >= 0x7f && codePoint <= 0x9f)) return false;
  }
  return true;
}

/**
 * Packt eine DSV8-Datei zu einer `.DSV8z`.
 *
 * @param file `name` ist der Name der **ungepackten** Datei, wie ihn
 * `buildDsvFileName` liefert, etwa `2027-01-10-Haren-SVHaren-Me.DSV8`. Das
 * Archiv selbst heisst genauso mit der Endung `.DSV8z`.
 * @throws {DsvZipError} wenn der Name kein blosser Dateiname auf `.DSV8`
 * ist, der Text ein BOM oder eine einzelne Surrogathälfte enthält oder keine
 * DSV8-Datei ist — andere Fassungen dürfen nicht gepackt werden.
 */
export function packDsv8z(file: { readonly name: string; readonly text: string }): Uint8Array {
  if (!isPlainName(file.name) || !/.\.dsv8$/i.test(file.name)) {
    throw new DsvZipError('invalid-name', 'expected a plain file name ending in .DSV8');
  }
  // Die Spezifikation verlangt UTF-8 ohne BOM (dsv8.md:140), und eine einzelne
  // Surrogathälfte würde beim Kodieren still zu U+FFFD.
  if (file.text.startsWith('\uFEFF') || /\p{Surrogate}/u.test(file.text)) {
    throw new DsvZipError('invalid-content', 'the text has a BOM or a lone surrogate');
  }
  if (parseDsv(file.text).document.version !== 8) {
    throw new DsvZipError('invalid-content', 'only DSV8 files may be packed');
  }

  const name = new TextEncoder().encode(file.name);
  const content = new TextEncoder().encode(file.text);
  const packed = deflateRawSync(content);

  const centralOffset = LOCAL_HEADER_SIZE + name.length + packed.length;
  const endOffset = centralOffset + CENTRAL_HEADER_SIZE + name.length;
  const archive = new Uint8Array(endOffset + END_OF_DIRECTORY_SIZE);
  const view = new DataView(archive.buffer);

  /** Die Felder, die in beiden Köpfen gleich aufeinanderfolgen. */
  const writeCommon = (offset: number): void => {
    view.setUint16(offset, 20, true); // benötigte ZIP-Version 2.0
    view.setUint16(offset + 2, FLAG_UTF8, true);
    view.setUint16(offset + 4, DEFLATE, true);
    view.setUint16(offset + 6, 0, true); // Uhrzeit
    view.setUint16(offset + 8, DOS_DATE, true);
    view.setUint32(offset + 10, crc32(content), true);
    view.setUint32(offset + 14, packed.length, true);
    view.setUint32(offset + 18, content.length, true);
    view.setUint16(offset + 22, name.length, true);
  };

  view.setUint32(0, LOCAL_HEADER, true);
  writeCommon(4);
  archive.set(name, LOCAL_HEADER_SIZE);
  archive.set(packed, LOCAL_HEADER_SIZE + name.length);

  view.setUint32(centralOffset, CENTRAL_HEADER, true);
  view.setUint16(centralOffset + 4, 20, true);
  writeCommon(centralOffset + 6);
  archive.set(name, centralOffset + CENTRAL_HEADER_SIZE);

  view.setUint32(endOffset, END_OF_DIRECTORY, true);
  view.setUint16(endOffset + 8, 1, true); // Einträge auf diesem Datenträger
  view.setUint16(endOffset + 10, 1, true); // Einträge insgesamt
  view.setUint32(endOffset + 12, CENTRAL_HEADER_SIZE + name.length, true);
  view.setUint32(endOffset + 16, centralOffset, true);

  return archive;
}

/** Sucht das Verzeichnisende; dahinter steht höchstens ein Archivkommentar. */
function findEndOfDirectory(view: DataView): number {
  const last = view.byteLength - END_OF_DIRECTORY_SIZE;
  const first = Math.max(0, last - 0xffff);

  for (let offset = last; offset >= first; offset--) {
    if (view.getUint32(offset, true) !== END_OF_DIRECTORY) continue;
    if (offset + END_OF_DIRECTORY_SIZE + view.getUint16(offset + 20, true) === view.byteLength) {
      return offset;
    }
  }
  throw new DsvZipError('invalid-archive', 'not a ZIP file');
}

function decodeUtf8(data: Uint8Array, code: DsvZipErrorCode, what: string): string {
  try {
    // Ein BOM bleibt stehen, damit `parseDsv` es melden kann.
    return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(data);
  } catch {
    throw new DsvZipError(code, `${what} is not valid UTF-8`);
  }
}

/**
 * Entpackt höchstens `size` Bytes — so viele, wie das Archiv angibt. Diese
 * Angabe ist zuvor gegen `maxBytes` geprüft; enthält es mehr, bricht das
 * Entpacken ab, bevor der Speicher belegt ist.
 */
function inflate(data: Uint8Array, size: number): Uint8Array {
  try {
    // `maxOutputLength` muss mindestens 1 sein.
    return inflateRawSync(data, { maxOutputLength: Math.max(1, size) });
  } catch {
    throw new DsvZipError('invalid-archive', 'the data is damaged or larger than stated');
  }
}

/** Ein Eintrag im Verzeichnis des Archivs. */
interface Entry {
  readonly rawName: Uint8Array;
  readonly flags: number;
  readonly method: number;
  readonly checksum: number;
  readonly packedSize: number;
  readonly size: number;
  /** Stelle des lokalen Kopfes. */
  readonly local: number;
}

/** Liest das Verzeichnis; massgeblich sind seine Angaben, nicht die lokalen. */
function readDirectory(data: Uint8Array, view: DataView, end: number): Entry[] {
  const count = view.getUint16(end + 10, true);
  const start = view.getUint32(end + 16, true);
  if (count === 0xffff || start === 0xffffffff || view.getUint16(end + 4, true) !== 0) {
    throw new DsvZipError('unsupported-archive', 'ZIP64 and split archives are not supported');
  }

  const entries: Entry[] = [];
  let offset = start;
  for (let i = 0; i < count; i++) {
    if (offset + CENTRAL_HEADER_SIZE > end || view.getUint32(offset, true) !== CENTRAL_HEADER) {
      throw new DsvZipError('invalid-archive', 'the directory is damaged');
    }
    const nameStart = offset + CENTRAL_HEADER_SIZE;
    const nameEnd = nameStart + view.getUint16(offset + 28, true);
    entries.push({
      rawName: data.subarray(nameStart, nameEnd),
      flags: view.getUint16(offset + 8, true),
      method: view.getUint16(offset + 10, true),
      checksum: view.getUint32(offset + 16, true),
      packedSize: view.getUint32(offset + 20, true),
      size: view.getUint32(offset + 24, true),
      local: view.getUint32(offset + 42, true),
    });
    // Hinter dem Namen stehen Zusatzfeld und Kommentar.
    offset = nameEnd + view.getUint16(offset + 30, true) + view.getUint16(offset + 32, true);
    if (offset > end) throw new DsvZipError('invalid-archive', 'the directory is damaged');
  }
  return entries;
}

/**
 * Ob ein Eintrag zu den Beigaben gehört, die macOS beim Komprimieren neben die
 * eigentliche Datei legt: der Ordner `__MACOSX/` mit den erweiterten Attributen.
 */
function isMacOsMetadata({ rawName }: Entry): boolean {
  return MACOS_FOLDER.every((byte, i) => rawName[i] === byte);
}

/**
 * Entpackt eine `.DSV8z`-Datei und gibt Name und Text ihrer einzigen Datei
 * zurück. Gelesen wird der Text anschliessend wie jeder andere, etwa mit
 * `parseVereinsmeldeliste`; ob er zur DSV8 gehört, prüft erst das.
 *
 * Gedacht für Dateien von aussen: Entpackt werden höchstens `maxBytes`, und zwar
 * nach der tatsächlichen Menge — ein Archiv, das mehr enthält, als es angibt,
 * wird abgewiesen. Ein Name mit Pfad ebenso. Die Prüfsumme muss stimmen.
 *
 * Der Ordner `__MACOSX/`, den macOS beim Komprimieren hinzufügt, bleibt ausser
 * Acht; zur Grenze zählt er mit.
 *
 * @throws {DsvZipError} mit einem `code`, der den Grund nennt.
 */
export function unpackDsv8z(data: Uint8Array, options: UnpackOptions = {}): UnpackedDsv8z {
  const maxBytes = options.maxBytes ?? DEFAULT_MAX_BYTES;
  // Ein `NaN` machte jeden Grössenvergleich unwahr und schaltete den Schutz ab.
  if (!Number.isSafeInteger(maxBytes) || maxBytes < 0) {
    throw new DsvZipError('invalid-option', 'maxBytes must be a non-negative integer');
  }

  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const end = findEndOfDirectory(view);
  const entries = readDirectory(data, view, end);
  const directory = view.getUint32(end + 16, true);

  if (entries.reduce((sum, entry) => sum + entry.size, 0) > maxBytes) {
    throw new DsvZipError('too-large', `the content exceeds ${String(maxBytes)} bytes`);
  }

  const files = entries.filter((entry) => !isMacOsMetadata(entry));
  const file = files[0];
  if (file === undefined || files.length > 1) {
    throw new DsvZipError('wrong-entry-count', `expected one file, found ${String(files.length)}`);
  }
  const { method, local, packedSize, size } = file;

  if ((file.flags & FLAG_ENCRYPTED) !== 0 || (method !== DEFLATE && method !== STORED)) {
    throw new DsvZipError('unsupported-archive', 'the file is encrypted or packed unusually');
  }

  const name = decodeUtf8(file.rawName, 'invalid-name', 'the file name');
  if (!isPlainName(name)) {
    throw new DsvZipError('invalid-name', 'the file name contains a path or control characters');
  }

  if (local + LOCAL_HEADER_SIZE > directory || view.getUint32(local, true) !== LOCAL_HEADER) {
    throw new DsvZipError('invalid-archive', 'the file header is damaged');
  }
  // Name und Zusatzfeld können im lokalen Kopf andere Längen haben als im
  // Verzeichnis; die Daten beginnen hinter denen des lokalen Kopfes. Seine
  // Grössenangaben sind bei einem Data Descriptor 0 und bleiben unbeachtet.
  const start =
    local + LOCAL_HEADER_SIZE + view.getUint16(local + 26, true) + view.getUint16(local + 28, true);
  if (start + packedSize > directory) {
    throw new DsvZipError('invalid-archive', 'the file is truncated');
  }

  const packed = data.subarray(start, start + packedSize);
  const content = method === STORED ? packed : inflate(packed, size);

  if (content.length !== size || crc32(content) !== file.checksum) {
    throw new DsvZipError('invalid-archive', 'the content does not match its checksum');
  }

  return { name, text: decodeUtf8(content, 'invalid-content', 'the content') };
}
