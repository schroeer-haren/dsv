import type {
  Diagnostic as RustDiagnostic,
  DiagnosticCode as RustDiagnosticCode,
  DsvErrorCode as RustErrorCode,
} from '../generated/types.js';

// `Diagnostic` und die Kennungen entstehen aus Rust. Hier steht nur, was es dort nicht gibt.

/**
 * Stabile Kennung eines Befunds. `invalid-input`: Die Eingabe hat nicht die Form des Modells.
 * `checks-skipped`: Ein Teil der Prüfungen steht deshalb noch aus.
 */
export type DiagnosticCode = RustDiagnosticCode | 'invalid-input' | 'checks-skipped';

/** Ein Befund beim Lesen, Prüfen oder Schreiben. */
export interface Diagnostic extends Omit<RustDiagnostic, 'code'> {
  /** Stabile Kennung, etwa `missing-required-field`. */
  code: DiagnosticCode;
  /** Der Befund als Satz. Der Wortlaut darf sich jederzeit ändern. Kann Namen enthalten. */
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

/** Einzelheiten eines Fehlers. */
interface ErrorDetails extends ErrorOptions {
  line?: number | undefined;
  value?: string | undefined;
  expected?: string | undefined;
}

/**
 * Der einzige Fehler, den die Bibliothek wirft.
 *
 * `message`, `value` und `diagnostics` können Text aus der Datei enthalten, auch Namen und
 * DSV-IDs. Unbedenklich für Protokolle sind nur `code`, `line` und je Befund `code`, `path` und
 * `line`.
 */
export class DsvError extends Error {
  /** Immer `DsvError`. */
  override readonly name = 'DsvError';
  /** Stabile Kennung. */
  readonly code: DsvErrorCode;
  /** Alle Befunde; beim Schreiben und bei falscher Eingabe gefüllt. */
  readonly diagnostics: Diagnostic[];
  /** Zeile der Datei, ab 1, etwa bei `invalid-encoding`. */
  readonly line: number | undefined;
  /** Was in der Datei steht, etwa die Version bei `unsupported-version`; höchstens 200 Zeichen. */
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

/** Fremder Text in einem Satz: höchstens 40 Zeichen. Zerlegte Zeichenpaare bleiben ganz. */
export function shorten(text: string): string {
  if (text.length <= 40) return text;
  const characters = Array.from(text.slice(0, 82));
  return characters.length <= 40 ? characters.join('') : `${characters.slice(0, 39).join('')}…`;
}
