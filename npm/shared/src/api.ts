import type {
  Change,
  Ergebnisliste,
  Vereinsmeldeliste,
  Wettkampfdefinitionsliste,
} from '../generated/types.js';
import { call, toBytes } from './bridge.js';
import { DsvError } from './errors.js';
import type { Diagnostic } from './errors.js';
import type { Input } from './input.js';
import { stringify, submit } from './stringify.js';

/** Fassung des DSV-Standards. */
export type Version = 7 | 8;
/** Sprache der Meldungen. */
export type Language = 'de' | 'en';

/** Die Modelle nach ihrem Namen. */
export interface Modelle {
  /** Die Ausschreibung. */
  Wettkampfdefinitionsliste: Wettkampfdefinitionsliste;
  /** Die Meldung eines Vereins. */
  Vereinsmeldeliste: Vereinsmeldeliste;
  /** Das Protokoll des Wettkampfs oder die Ergebnisse eines Vereins. */
  Ergebnisliste: Ergebnisliste;
}
/** Eine Liste beliebiger Art, unterscheidbar über `listenart`. */
export type Liste = Modelle[keyof Modelle];

/** Einstellungen zum Entpacken und für `DsvDocument.parse`. */
export interface UnpackOptions {
  /** Sprache von `message`; Vorgabe `en`. */
  language?: Language;
  /**
   * Wie viele Bytes eine Datei höchstens haben darf, bei einer gepackten ihr Inhalt; Vorgabe
   * 16 MiB. Das Modell braucht ein Vielfaches davon an Speicher.
   */
  maxBytes?: number;
}

/** Einstellungen zum Lesen. */
export type ReadOptions = UnpackOptions;

/** Eine gelesene Datei: das Modell und was beim Lesen auffiel. */
export interface Reading<L extends Liste = Liste> {
  /** Name der Datei, die in einer gepackten steckt; fehlt bei einer ungepackten. Siehe `unpack`. */
  name?: string;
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
  /** Unterscheidet im Dateinamen mehrere Dateien vom selben Tag und Ort, ab 1: `Haren2`. */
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
  /**
   * Packt die Datei als `.DSV8z`, die auf dem Weg kein Programm mehr verändert.
   *
   * Wirft einen `DsvError` bei DSV7: Gepackte Dateien gibt es erst seit DSV8.
   */
  pack(): PackedFile;
}

/** Eine gepackte DSV8-Datei. `read` liest sie wie jede andere. */
export interface PackedFile {
  /** Der Dateiname, etwa `2027-01-10-Haren-SVHaren-Me.DSV8z`. */
  name: string;
  /** Der Inhalt. */
  bytes: Uint8Array<ArrayBuffer>;
}

/** `pack` steht am Prototyp, damit sich die Datei klonen und verschicken lässt. */
class WrittenFile implements DsvFile {
  readonly name: string;
  readonly text: string;
  readonly diagnostics: Diagnostic[];

  constructor({ name, text, diagnostics }: Omit<DsvFile, 'pack'>) {
    this.name = name;
    this.text = text;
    this.diagnostics = diagnostics;
  }

  pack(): PackedFile {
    const { name, base64 } = call<{ name: string; base64: string }>((bridge) =>
      bridge.pack(this.name, this.text),
    );
    return { name, bytes: Uint8Array.from(atob(base64), (char) => char.charCodeAt(0)) };
  }
}

/**
 * Liest eine DSV-Datei, auch eine gepackte (`.DSV8z`).
 *
 * Mängel stehen als Befunde neben dem Ergebnis. Geworfen wird ein `DsvError` nur, wenn es
 * nichts Verwertbares gibt oder die Datei eine andere Liste enthält als mit `expect` verlangt.
 */
export function read<M extends keyof Modelle>(
  data: Uint8Array | ArrayBuffer | string,
  options: ReadOptions & { expect: M },
): Reading<Modelle[M]>;
export function read(data: Uint8Array | ArrayBuffer | string, options?: ReadOptions): Reading;
export function read(
  data: Uint8Array | ArrayBuffer | string,
  options: ReadOptions & { expect?: keyof Modelle } = {},
): Reading {
  return call((bridge) => bridge.read(toBytes(data), stringify(options)));
}

/** Eine Datei, wie `unpack` sie liefert. */
export interface UnpackedFile {
  /**
   * Der Name der Datei im Archiv, ohne Pfad; fehlt, wenn sie nicht gepackt war.
   *
   * Er kommt von außen. Nie ungeprüft als HTML ausgeben oder als Dateiname verwenden.
   */
  name?: string;
  /** Der Inhalt. */
  text: string;
}

/**
 * Holt die Datei aus einer gepackten (`.DSV8z`), ohne sie zu deuten.
 *
 * Eine ungepackte Datei kommt unverändert zurück, nur ohne Namen. So braucht niemand vorher
 * nachzusehen, was er bekommen hat. `read` und `DsvDocument.parse` entpacken selbst.
 *
 * Wirft einen `DsvError`: `archive-damaged`, `archive-encrypted` (Kennwort),
 * `archive-file-count` (nicht genau eine Datei), `archive-file-name` (in einem Ordner oder mit
 * unzulässigem Namen), `archive-nested` (noch einmal gepackt), `archive-unsupported` (aufgeteilt
 * oder ungewöhnlich gepackt) oder `too-large`, auch bei einer ungepackten Datei.
 */
export function unpack(
  data: Uint8Array | ArrayBuffer | string,
  options: UnpackOptions = {},
): UnpackedFile {
  return call((bridge) => bridge.unpack(toBytes(data), stringify(options)));
}

/**
 * Prüft ein Modell, ohne es zu schreiben: dieselben Befunde wie bei `write`.
 *
 * Hat eine Angabe die falsche Form, folgt ein `DsvError` mit dem Code `invalid-input`. Seine
 * `diagnostics` nennen alle solchen Stellen, höchstens 50, und dazu Fehler an einzelnen anderen
 * Angaben. Verweise, doppelte Einträge und Regeln über mehrere Angaben prüft erst der nächste
 * Aufruf; darauf weist der Hinweis `checks-skipped` hin.
 */
export function check(liste: Input<Liste>, options: CheckOptions): Diagnostic[] {
  return submit(liste, options, (bridge, json, settings) => bridge.check(json, settings));
}

/**
 * Prüft ein Modell und schreibt es als neue Datei.
 *
 * Wirft einen `DsvError` mit allen Befunden, wenn mindestens einer ein Fehler ist: `invalid-list`
 * oder, wenn eine Angabe die falsche Form hat, `invalid-input` wie bei `check`.
 */
export function write(liste: Input<Liste>, options: WriteOptions): DsvFile {
  return new WrittenFile(
    submit(liste, options, (bridge, json, settings) => bridge.write(json, settings)),
  );
}

/** Ein umgewandeltes Modell und was sich dabei geändert hat. */
export interface Conversion<L extends Liste = Liste> {
  /** Das Modell für die andere Version. */
  liste: L;
  /** Alles, was sich geändert hat oder noch offen ist. */
  changes: Change[];
}

/** Das Modell zu einer Listenart. */
type ModellZu<Listenart> = {
  [M in keyof Modelle]: Listenart extends Modelle[M]['listenart'] ? Modelle[M] : never;
}[keyof Modelle];

/**
 * Bereitet ein Modell für eine andere Version vor und nennt jede Änderung.
 *
 * Geraten wird nichts: Was die Zielversion verlangt oder nicht ausdrücken kann, bleibt offen und
 * steht als `input-needed` unter `changes`. `write` lehnt das Modell ab, bis es behoben ist.
 */
export function convert<L extends Input<Liste>>(
  liste: L,
  options: { version: Version; language?: Language },
): Conversion<ModellZu<L['listenart']>> {
  return submit(liste, options, (bridge, json, settings) => bridge.convert(json, settings));
}

/** Eine Zeile einer Datei. */
export interface Line {
  /** Nummer, ab 1. */
  number: number;
  /** Inhalt ohne Zeilenende. */
  text: string;
  /** `\r\n`, `\n`, in mangelhaften Dateien `\r` oder `\r\r\n`; leer am Ende der Datei. */
  ending: string;
  /** Was in der Zeile steht. */
  kind: 'element' | 'comment' | 'malformed-comment' | 'blank';
}

/**
 * Ein Element der Norm mit seinen Feldern.
 *
 * Eine Kopie zum Lesen: Wer sie verändert, verändert nicht das Dokument. Als Nachricht an einen
 * Worker, mit `structuredClone` und mit `{ ...element }` kommen alle Angaben mit, nur die
 * Methode `field` nicht.
 */
export interface DsvElement {
  /** Nummer der Zeile, ab 1. */
  line: number;
  /** Name des Elements, wie er in der Datei steht. */
  name: string;
  /** Felder ohne umgebende Leerzeichen. */
  fields: string[];
  /** Ein Kommentar hinter dem letzten Feld, mit seinen Klammern. */
  comment?: string;
  /** Kommentare vor dem Element in derselben Zeile, mit ihren Klammern. */
  leadingComment?: string;
  /**
   * Die Namen der Felder nach der Norm, in der Reihenfolge von `fields`.
   *
   * Leer, wenn die Bibliothek das Element nicht kennt oder die Datei zu einer anderen
   * Listenart oder Version gehört, etwa zu DSV6. Eine mangelhafte Zeile kann mehr oder
   * weniger Felder haben als Namen.
   */
  fieldNames: readonly string[];
  /**
   * Ein Feld nach seinem Namen in der Norm, etwa `vereinDesKampfrichters`.
   *
   * `undefined`, wenn das Element kein solches Feld hat, die Zeile davor endet oder die
   * Namen unbekannt sind.
   */
  field(name: string): string | undefined;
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
  /** Name und Text nur bei einer gepackten Datei. */
  name?: string;
  text?: string;
  listenart?: string;
  version?: string;
  fieldNames: Record<string, string[]>;
  elements: Omit<DsvElement, 'fieldNames' | 'field'>[];
  /** Nummern der Kommentarzeilen, die eindeutig sind, und der übrigen. */
  comments: number[];
  malformedComments: number[];
}

const NO_NAMES: readonly string[] = Object.freeze([]);

/** `field` steht am Prototyp, damit sich ein Element klonen und verschicken lässt. */
class Element implements DsvElement {
  readonly line: number;
  readonly name: string;
  readonly fields: string[];
  readonly fieldNames: readonly string[];
  declare readonly comment?: string;
  declare readonly leadingComment?: string;

  constructor(data: DocumentData['elements'][number], fieldNames: readonly string[]) {
    this.line = data.line;
    this.name = data.name;
    this.fields = [...data.fields];
    this.fieldNames = fieldNames;
    if (data.comment !== undefined) this.comment = data.comment;
    if (data.leadingComment !== undefined) this.leadingComment = data.leadingComment;
  }

  field(name: string): string | undefined {
    const position = this.fieldNames.indexOf(name);
    return position === -1 ? undefined : this.fields[position];
  }
}

/**
 * Eine DSV-Datei, wie sie dasteht: Unverändert zurückgeschrieben ergibt sich derselbe Text.
 *
 * Anders als `read` nimmt die Klasse jede Version und jede Listenart an, auch DSV6, und jede
 * noch so kaputte Zeile. Befunde gibt es hier nicht.
 */
export class DsvDocument {
  #text: string;
  #data: DocumentData;
  readonly #name: string | undefined;

  private constructor(text: string, data: DocumentData) {
    this.#text = text;
    this.#data = data;
    this.#name = data.name;
  }

  /**
   * Nimmt eine Datei an, auch eine gepackte; dann geht es um die Datei darin. Wirft einen
   * `DsvError`, wenn sie leer oder nicht in UTF-8 ist oder sich nicht entpacken lässt.
   */
  static parse(data: Uint8Array | ArrayBuffer | string, options: UnpackOptions = {}): DsvDocument {
    const bytes = toBytes(data);
    const document = call<DocumentData>((bridge) => bridge.document(bytes, stringify(options)));
    return new DsvDocument(document.text ?? decoder.decode(bytes), document);
  }

  /** Name der Datei, die in einer gepackten steckt; `undefined` bei einer ungepackten. */
  get name(): string | undefined {
    return this.#name;
  }

  /** Der ganze Text. */
  get text(): string {
    return this.#text;
  }

  /** Die Listenart, wie sie im Element `FORMAT` steht. */
  get listenart(): string | undefined {
    return this.#data.listenart;
  }

  /** Die Version, wie sie im Element `FORMAT` steht. */
  get version(): string | undefined {
    return this.#data.version;
  }

  /**
   * Alle Zeilen; zusammen ergeben sie den Text.
   *
   * Je Zeile entsteht ein Objekt. Wer bei sehr großen Dateien nur die Elemente braucht, nimmt
   * `elements` und spart Speicher.
   */
  lines(): Line[] {
    const { elements, comments, malformedComments } = this.#data;
    const kinds = new Map<number, Line['kind']>();
    for (const { line } of elements) kinds.set(line, 'element');
    for (const line of comments) kinds.set(line, 'comment');
    for (const line of malformedComments) kinds.set(line, 'malformed-comment');
    const lines: Line[] = [];
    for (const [, text = '', ending = ''] of this.#text.matchAll(LINE)) {
      if (text === '' && ending === '') break;
      const number = lines.length + 1;
      lines.push({ number, text, ending, kind: kinds.get(number) ?? 'blank' });
    }
    return lines;
  }

  /** Alle Elemente in ihrer Reihenfolge. */
  elements(): DsvElement[] {
    // Als `Map`, weil ein Element auch `constructor` heißen könnte.
    // Eingefroren, weil sich alle gleichnamigen Elemente eine Liste teilen.
    const names = new Map(
      Object.entries(this.#data.fieldNames).map(([name, fields]) => [name, Object.freeze(fields)]),
    );
    return this.#data.elements.map(
      (element) => new Element(element, names.get(element.name) ?? NO_NAMES),
    );
  }

  /**
   * Ändert ein Feld. Alle anderen Zeichen bleiben, wie sie sind.
   *
   * Wer viele Felder ändert, nimmt `setFields`: Jeder Aufruf geht durch die ganze Datei.
   */
  setField(line: number, field: string, value: string): void {
    this.setFields([{ line, field, value }]);
  }

  /**
   * Ändert mehrere Felder: alle oder, bei einem Fehler, keins.
   *
   * Der neue Inhalt ersetzt das Feld mit seinen Leerzeichen. Endet die Zeile vor dem Feld,
   * entstehen dazwischen leere Felder. Fehlt ihr das Semikolon am Ende, kommt es hinzu, wenn
   * das Feld sonst nicht zu erkennen wäre. Wird ein Feld mehrmals genannt, gilt die letzte
   * Änderung.
   *
   * Welche Felder es gibt, richtet sich nach `FORMAT` **vor** dem Aufruf. Wer die Version
   * umstellt und dann ein Feld der neuen Version setzen will, braucht zwei Aufrufe.
   */
  setFields(edits: Iterable<FieldEdit>): void {
    if (typeof (edits as Iterable<FieldEdit> | undefined)?.[Symbol.iterator] !== 'function') {
      throw new DsvError('invalid-input', 'edits: expected a list');
    }
    const changes = stringify([...edits]);
    const { text, ...data } = call<DocumentData & { text: string }>((bridge) =>
      bridge.documentSetFields(toBytes(this.#text), changes),
    );
    this.#text = text;
    this.#data = data;
  }
}

/** Eine Zeile und ihr Ende. Am Schluss der Datei passt der Ausdruck auch auf nichts. */
const LINE = /([^\r\n]*)(\r?\r\n|\n|\r|$)/g;
const decoder = new TextDecoder('utf-8', { ignoreBOM: true });

export { DsvError };
