import { DsvError } from './errors.js';
import type { Diagnostic } from './errors.js';

/** Ein Satz je Sprache. */
interface Text {
  de: string;
  en: string;
}

/**
 * Macht aus einer Eingabe JSON-Text und weist vorher ab, was `JSON.stringify` still
 * verfälschen würde: `NaN` würde zu „keine Angabe“, eine `Map` zu einem leeren Objekt.
 *
 * Alle Fundstellen stehen auf einmal in `diagnostics`.
 */
export function stringify(value: unknown, language: keyof Text = 'en'): string {
  if (value === undefined || value === null) {
    throw new DsvError('invalid-input', `input: ${String(value)} is not allowed here`);
  }
  const inspection: Inspection = { problems: [], path: [], parents: [], hasNull: false, language };
  inspect(value, inspection);
  const { problems, hasNull } = inspection;
  const [first] = problems;
  if (first !== undefined) {
    throw new DsvError('invalid-input', `${first.path ?? 'input'}: ${first.message}`, problems);
  }
  // Eine freiwillige Angabe darf `null` sein und heißt dann dasselbe wie eine fehlende. Nur
  // dann braucht es die Umwandlung; sie macht `JSON.stringify` mehrfach langsamer.
  if (!hasNull) return JSON.stringify(value);
  return JSON.stringify(value, (_key, item: unknown) => (item === null ? undefined : item));
}

interface Inspection {
  problems: Diagnostic[];
  /** Schlüssel und Indizes bis zur aktuellen Stelle; ein Text entsteht erst beim Befund. */
  path: (string | number)[];
  parents: object[];
  hasNull: boolean;
  language: keyof Text;
}

function inspect(value: unknown, inspection: Inspection): void {
  const { path, parents } = inspection;
  const problem = reject(value, parents);
  if (problem !== undefined) {
    inspection.problems.push({
      code: 'invalid-input',
      severity: 'error',
      dataLost: false,
      message: problem[inspection.language],
      ...(path.length === 0 ? {} : { path: pathOf(path) }),
    });
    return;
  }
  if (value === null) inspection.hasNull = true;
  if (typeof value !== 'object' || value === null) return;

  parents.push(value);
  if (Array.isArray(value)) {
    // Mit Zähler statt `forEach`, das Lücken überspringt.
    for (let i = 0; i < value.length; i++) {
      path.push(i);
      inspect((value[i] as unknown) ?? MISSING, inspection);
      path.pop();
    }
  } else {
    for (const key of Object.keys(value)) {
      path.push(key);
      inspect((value as Record<string, unknown>)[key], inspection);
      path.pop();
    }
  }
  parents.pop();
}

function pathOf(path: Inspection['path']): string {
  return path
    .map((step) => (typeof step === 'number' ? `[${String(step)}]` : `.${step}`))
    .join('')
    .replace(/^\./, '');
}

/** Steht für eine Lücke, `undefined` oder `null` in einer Liste. */
const MISSING = Symbol('missing');

function reject(value: unknown, parents: readonly object[]): Text | undefined {
  switch (typeof value) {
    case 'number':
      return Number.isFinite(value)
        ? undefined
        : {
            de: `${String(value)} ist keine endliche Zahl`,
            en: `${String(value)} is not a finite number`,
          };
    case 'string':
      return value.isWellFormed()
        ? undefined
        : {
            de: 'Der Text enthält ein halbes Zeichen (Surrogat)',
            en: 'the text contains half of a surrogate pair',
          };
    case 'bigint':
    case 'function':
      return {
        de: `Ein Wert der Art ${typeof value} ist nicht zulässig`,
        en: `a ${typeof value} is not allowed`,
      };
    case 'symbol':
      return value === MISSING
        ? { de: 'Die Liste hat eine Lücke', en: 'the list has a gap' }
        : { de: 'Ein Symbol ist nicht zulässig', en: 'a symbol is not allowed' };
    case 'object': {
      if (value === null) return undefined;
      if (parents.includes(value)) {
        return { de: 'Der Wert enthält sich selbst', en: 'the value contains itself' };
      }
      if (Array.isArray(value)) return undefined;
      const prototype: unknown = Object.getPrototypeOf(value);
      if (prototype === null || prototype === Object.prototype) return undefined;
      // Einfache Objekte aus einem anderen Kontext haben ein eigenes `Object.prototype`.
      if (Object.getPrototypeOf(prototype) === null) return undefined;
      const { name } = value.constructor;
      return {
        de: `${name} ist nicht zulässig, nur einfache Objekte und Listen`,
        en: `a ${name} is not allowed, only plain objects and lists are`,
      };
    }
    default:
      return undefined;
  }
}
