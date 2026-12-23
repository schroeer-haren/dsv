import type { DiagnosticCode as RustDiagnosticCode } from '../generated/types.js';

/** Stabile Kennung eines Befunds. */
export type DiagnosticCode = RustDiagnosticCode | 'invalid-input';

/** Ein Befund beim Lesen, Prüfen oder Schreiben. */
export interface Diagnostic {
  /** Stabile Kennung, etwa `missing-required-field`. */
  code: DiagnosticCode;
  /** Schwere. Ein `error` verhindert beim Schreiben die Datei. */
  severity: 'error' | 'warning' | 'info';
  /** Ob die Angabe im Modell fehlt und deshalb unter `losses` steht. */
  dataLost: boolean;
  /** Der Befund als Satz. Der Wortlaut darf sich jederzeit ändern. */
  message: string;
  /** Zeile der gelesenen Datei, ab 1. */
  line?: number;
  /** Stelle im Modell, etwa `personen[3].starts[0].endzeit`. */
  path?: string;
  /** Element der Norm, etwa `PNERGEBNIS`. */
  element?: string;
  /** Feld des Elements, etwa `endzeit`. */
  field?: string;
  /** Der beanstandete Wert. */
  value?: string;
  /** Was erwartet war. */
  expected?: string;
}

/** Stabile Kennung eines Fehlers. */
export type DsvErrorCode =
  | 'empty'
  | 'not-dsv'
  | 'invalid-encoding'
  | 'unsupported-version'
  | 'unknown-listenart'
  | 'not-yet-supported'
  | 'wrong-listenart'
  | 'too-large'
  | 'archive-damaged'
  | 'archive-encrypted'
  | 'archive-unsupported'
  | 'archive-file-count'
  | 'archive-file-name'
  | 'not-packable'
  | 'invalid-list'
  | 'invalid-input'
  | 'no-element'
  | 'unknown-field'
  | 'forbidden-character'
  | 'not-representable'
  | 'not-initialized'
  | 'wasm-blocked'
  | 'load-failed'
  | 'internal';

// Über Paketgrenzen hinweg gleich, damit ein Fehler aus dem einen Paket im anderen zählt.
const MARK = Symbol.for('@schroeer-haren/dsv/error');

/** Einzelheiten eines Fehlers. */
interface ErrorDetails extends ErrorOptions {
  line?: number | undefined;
  value?: string | undefined;
  expected?: string | undefined;
}

/** Der einzige Fehler, den die Bibliothek wirft. */
export class DsvError extends Error {
  override readonly name = 'DsvError';
  /** Stabile Kennung. */
  readonly code: DsvErrorCode;
  /** Alle Befunde; beim Schreiben und bei falscher Eingabe gefüllt. */
  readonly diagnostics: Diagnostic[];
  /** Zeile der Datei, ab 1, etwa bei `invalid-encoding`. */
  readonly line: number | undefined;
  /** Was in der Datei steht, etwa die Version bei `unsupported-version`. */
  readonly value: string | undefined;
  /** Was erwartet war. */
  readonly expected: string | undefined;
  /** @internal */
  readonly [MARK] = true;

  constructor(
    code: DsvErrorCode,
    message: string,
    diagnostics: Diagnostic[] = [],
    { cause, line, value, expected }: ErrorDetails = {},
  ) {
    super(message, cause === undefined ? undefined : { cause });
    this.code = code;
    this.diagnostics = diagnostics;
    // Immer setzen: Safari legt an jedem Fehler selbst `line` an, die Zeile im Skript.
    this.line = line;
    this.value = value;
    this.expected = expected;
  }
}

/** Ob ein gefangener Wert ein Fehler dieser Bibliothek ist. */
export function isDsvError(error: unknown): error is DsvError {
  return typeof error === 'object' && error !== null && MARK in error;
}
