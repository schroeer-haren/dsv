/** Eine Antwort von `fetch`. */
export interface FetchedFile {
  /** Ob der Server die Datei geliefert hat. */
  readonly ok: boolean;
  /** Der Status, etwa 404. */
  readonly status: number;
  /** Die Adresse. */
  readonly url: string;
  /** Ob der Inhalt schon gelesen ist. */
  readonly bodyUsed: boolean;
  /** Der Inhalt. */
  arrayBuffer(): Promise<ArrayBuffer>;
}

/**
 * Ein fertig übersetztes `WebAssembly.Module`, wie es Edge-Umgebungen beim Import von `dsv.wasm`
 * liefern. Der Typ kommt ohne `lib: ["DOM"]` aus und lehnt trotzdem fremde Objekte ab.
 */
export interface CompiledWasm {
  /** Gibt es nie; nur zur Unterscheidung für TypeScript. */
  readonly '~wasm'?: never;
}

/** Woher `dsv.wasm` kommt: Adresse, Antwort von `fetch`, Inhalt oder fertiges Modul. */
export type InitSource =
  | string
  | { readonly href: string }
  | FetchedFile
  | ArrayBuffer
  | ArrayBufferView<ArrayBuffer>
  | CompiledWasm;

/** Einstellungen zum Laden. */
export interface InitOptions {
  /** Versucht es nach einem Fehler noch einmal. Ohne Fehler ändert es nichts. */
  retry?: boolean;
}
