import type {
  Diagnostic as RustDiagnostic,
  DiagnosticCode as RustDiagnosticCode,
  DsvErrorCode as RustErrorCode,
} from '../generated/types.js';

// `Diagnostic` und die Kennungen entstehen aus Rust. Hier steht nur, was es dort nicht gibt.

/** Stabile Kennung eines Befunds. `invalid-input`: Die Eingabe hat nicht die Form des Modells. */
export type DiagnosticCode = RustDiagnosticCode | 'invalid-input';

/** Ein Befund beim Lesen, Prüfen oder Schreiben. */
export interface Diagnostic extends Omit<RustDiagnostic, 'code'> {
  /** Stabile Kennung, etwa `missing-required-field`. */
  code: DiagnosticCode;
  /** Der Befund als Satz. Der Wortlaut darf sich jederzeit ändern. */
  message: string;
}

/** Stabile Kennung eines Fehlers. */
export type DsvErrorCode =
  | RustErrorCode
  | 'invalid-input'
  | 'not-initialized'
  | 'wasm-blocked'
  | 'unsupported-platform'
  | 'load-failed'
  | 'internal';

// Über Paketgrenzen hinweg gleich, damit ein Fehler aus dem einen Paket im anderen zählt.
const MARK = Symbol.for('@schroeer-haren/dsv/error');

/** Der einzige Fehler, den die Bibliothek wirft. */
export class DsvError extends Error {
  /** Immer `DsvError`. */
  override readonly name = 'DsvError';
  /** Stabile Kennung. */
  readonly code: DsvErrorCode;
  /** Alle Befunde; beim Schreiben und bei falscher Eingabe gefüllt. */
  readonly diagnostics: Diagnostic[];
  /** @internal */
  readonly [MARK] = true;

  constructor(
    code: DsvErrorCode,
    message: string,
    diagnostics: Diagnostic[] = [],
    options?: ErrorOptions,
  ) {
    super(message, options);
    this.code = code;
    this.diagnostics = diagnostics;
  }
}

/** Ob ein gefangener Wert ein Fehler dieser Bibliothek ist. */
export function isDsvError(error: unknown): error is DsvError {
  return typeof error === 'object' && error !== null && MARK in error;
}
