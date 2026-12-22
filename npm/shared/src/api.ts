import type { Ergebnisliste } from '../generated/types.js';
import { call, toBytes } from './bridge.js';
import { DsvError } from './errors.js';
import type { Diagnostic } from './errors.js';
import type { Input } from './input.js';
import { stringify } from './stringify.js';

/** Fassung des DSV-Standards. */
export type Version = 7 | 8;
/** Sprache der Meldungen. */
export type Language = 'de' | 'en';

/** Die Modelle nach ihrem Namen. */
export interface Modelle {
  Ergebnisliste: Ergebnisliste;
}
/** Eine Liste beliebiger Art, unterscheidbar über `listenart`. */
export type Liste = Modelle[keyof Modelle];

/** Einstellungen zum Lesen. */
export interface ReadOptions {
  /** Sprache von `message`; Vorgabe `en`. */
  language?: Language;
}

/** Eine gelesene Datei: das Modell und was beim Lesen auffiel. */
export interface Reading<L extends Liste = Liste> {
  /** Version der Datei. */
  version: Version;
  /** Der Inhalt. */
  liste: L;
  /** Befunde nach Zeilen. */
  diagnostics: Diagnostic[];
  /** Ob mindestens ein Befund ein Fehler ist. */
  hasErrors: boolean;
  /** Ob alles aus der Datei im Modell steht, also `liste.losses` leer ist. */
  complete: boolean;
}

/** Einstellungen zum Prüfen. */
export interface CheckOptions {
  /** Version, in der geschrieben werden soll. */
  version: Version;
  /** Sprache von `message`; Vorgabe `en`. */
  language?: Language;
}

/** Einstellungen zum Schreiben. */
export interface WriteOptions extends CheckOptions {
  /** Unterscheidet im Dateinamen mehrere Dateien vom selben Tag und Ort: `Haren2`. */
  sequenceNumber?: number;
}

/** Eine geschriebene DSV-Datei. */
export interface DsvFile {
  /** Der Dateiname nach der Norm. */
  readonly name: string;
  /** Der Inhalt; UTF-8 ohne Bytereihenfolge-Marke, Zeilenende CRLF. */
  readonly text: string;
  /** Warnungen und Hinweise; Fehler hätten die Datei verhindert. */
  readonly diagnostics: Diagnostic[];
}

/**
 * Liest eine DSV-Datei.
 *
 * Mängel stehen als Befunde neben dem Ergebnis. Geworfen wird ein `DsvError` nur, wenn es
 * nichts Verwertbares gibt oder die Datei eine andere Liste enthält als mit `expect` verlangt.
 */
export function read<M extends keyof Modelle>(
  data: Uint8Array | string,
  options: ReadOptions & { expect: M },
): Reading<Modelle[M]>;
export function read(data: Uint8Array | string, options?: ReadOptions): Reading;
export function read(
  data: Uint8Array | string,
  options: ReadOptions & { expect?: keyof Modelle } = {},
): Reading {
  return call((bridge) => bridge.read(toBytes(data), stringify(options)));
}

/** Prüft ein Modell, ohne es zu schreiben: dieselben Befunde wie bei `write`. */
export function check(liste: Input<Liste>, options: CheckOptions): Diagnostic[] {
  return call((bridge) => bridge.check(stringify(liste), stringify(options)));
}

/**
 * Prüft ein Modell und schreibt es als neue Datei.
 *
 * Wirft einen `DsvError` mit allen Befunden, wenn mindestens einer ein Fehler ist.
 */
export function write(liste: Input<Liste>, options: WriteOptions): DsvFile {
  return call((bridge) => bridge.write(stringify(liste), stringify(options)));
}

/** Eine Zeile einer Datei. */
export interface Line {
  /** Nummer, ab 1. */
  number: number;
  /** Inhalt ohne Zeilenende. */
  text: string;
  /** `\r\n`, `\n` oder leer am Ende der Datei. */
  ending: string;
  /** Was in der Zeile steht. */
  kind: 'element' | 'comment' | 'blank';
}

/** Ein Element der Norm mit seinen Feldern. */
export interface DsvElement {
  /** Nummer der Zeile, ab 1. */
  line: number;
  /** Name des Elements, wie er in der Datei steht. */
  name: string;
  /** Felder ohne umgebende Leerzeichen. */
  fields: string[];
  /** Ein Kommentar hinter dem letzten Feld. */
  comment?: string;
}

/** Eine Änderung an einem Feld. */
export interface FieldEdit {
  /** Nummer der Zeile, ab 1. */
  line: number;
  /** Name des Felds in der Norm. */
  field: string;
  /** Der neue Inhalt. */
  value: string;
}

interface DocumentData {
  text: string;
  listenart?: string;
  version?: string;
  lines: (Line & { element?: Omit<DsvElement, 'line'> })[];
}

/** Eine DSV-Datei, wie sie dasteht: Unverändert zurückgeschrieben ergibt sich derselbe Text. */
export class DsvDocument {
  #data: DocumentData;

  private constructor(data: DocumentData) {
    this.#data = data;
  }

  /** Nimmt eine Datei an, jede Version und jede Listenart. */
  static parse(data: Uint8Array | string): DsvDocument {
    return new DsvDocument(call((bridge) => bridge.document(toBytes(data))));
  }

  /** Der ganze Text. */
  get text(): string {
    return this.#data.text;
  }

  /** Die Listenart, wie sie im Element `FORMAT` steht. */
  get listenart(): string | undefined {
    return this.#data.listenart;
  }

  /** Die Version, wie sie im Element `FORMAT` steht. */
  get version(): string | undefined {
    return this.#data.version;
  }

  /** Alle Zeilen; zusammen ergeben sie den Text. */
  lines(): Line[] {
    return this.#data.lines.map(({ number, text, ending, kind }) => ({
      number,
      text,
      ending,
      kind,
    }));
  }

  /** Alle Elemente in ihrer Reihenfolge. */
  elements(): DsvElement[] {
    return this.#data.lines.flatMap(({ number, element }) =>
      element === undefined ? [] : [{ line: number, ...element }],
    );
  }

  /** Ändert ein Feld. Alle anderen Zeichen bleiben, wie sie sind. */
  setField(line: number, field: string, value: string): void {
    this.setFields([{ line, field, value }]);
  }

  /** Ändert mehrere Felder: alle oder, bei einem Fehler, keins. */
  setFields(edits: Iterable<FieldEdit>): void {
    const changes = stringify([...edits]);
    this.#data = call((bridge) => bridge.documentSetFields(toBytes(this.text), changes));
  }
}

export { DsvError };
