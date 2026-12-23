import { DsvError, isDsvError } from './errors.js';
import type { Diagnostic, DsvErrorCode } from './errors.js';
import { encoder } from './text.js';

/** Was beide Hüllen aus Rust bereitstellen: Bytes und JSON-Text hinein, JSON-Text heraus. */
export interface Bridge {
  read(data: Uint8Array, options: string): string;
  check(liste: string, options: string): string;
  write(liste: string, options: string): string;
  convert(liste: string, options: string): string;
  pack(name: string, text: string): string;
  unpack(data: Uint8Array, options: string): string;
  document(data: Uint8Array, options: string): string;
  documentSetFields(data: Uint8Array, edits: string): string;
}

let bridge: Bridge | undefined;

/** Verbindet das Paket mit seiner Hülle. */
export function connect(implementation: Bridge): void {
  bridge = implementation;
}

type Response = { ok: unknown } | { error: Failure };

interface Failure {
  code: DsvErrorCode;
  message: string;
  diagnostics: Diagnostic[];
  line?: number;
  value?: string;
  expected?: string;
}

/** Ruft die Hülle auf und macht aus einem Fehler einen `DsvError`. */
export function call<T>(use: (bridge: Bridge) => string): T {
  if (bridge === undefined) {
    throw new DsvError(
      'not-initialized',
      'The library is not loaded yet. Run `await init()` once before the first call; `init` comes ' +
        'from the same import. Only Node.js with a native file needs no init().',
    );
  }
  let response: Response;
  try {
    response = JSON.parse(use(bridge)) as Response;
  } catch (cause) {
    if (isDsvError(cause)) throw cause;
    throw new DsvError('internal', 'The DSV library failed unexpectedly.', [], { cause });
  }
  if ('error' in response) {
    const { code, message, diagnostics, ...details } = response.error;
    throw new DsvError(code, message, diagnostics, details);
  }
  return response.ok as T;
}

/** Nimmt eine Datei so, wie `fetch`, `File` und `readFile` sie liefern. */
export function toBytes(data: Uint8Array | ArrayBuffer | string): Uint8Array {
  // Über den Namen statt `instanceof`: Werte aus einem anderen Fenster haben eigene Klassen.
  switch (Object.prototype.toString.call(data)) {
    case '[object String]':
      return encoder.encode(String(data));
    case '[object Uint8Array]':
      return data as Uint8Array;
    case '[object ArrayBuffer]':
      return new Uint8Array(data as ArrayBuffer);
    default:
      throw new DsvError(
        'invalid-input',
        'data: expected a Uint8Array, an ArrayBuffer or a string',
      );
  }
}
