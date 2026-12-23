import { call } from './bridge.js';
import type { Bridge } from './bridge.js';
import { DsvError, isDsvError } from './errors.js';
import type { Diagnostic } from './errors.js';

/** Ein Satz je Sprache. */
interface Text {
  de: string;
  en: string;
}

/** So viele Stellen nennt ein Fehler höchstens, wie in `dsv-bridge/src/repair.rs`. */
const LIMIT = 50;

/**
 * Macht aus einer Eingabe JSON-Text und weist vorher ab, was `JSON.stringify` still
 * verfälschen würde: `NaN` würde zu „keine Angabe“, eine `Map` zu einem leeren Objekt.
 */
export function stringify(value: unknown, language: keyof Text = 'en'): string {
  const { json, problems } = inspectInput(value, language);
  if (problems.length > 0) throw invalidInput(problems, language);
  return json;
}

/**
 * Gibt ein Modell an die Hülle. Fehler in der Form nennt der `DsvError` alle auf einmal: die, die
 * nur hier zu sehen sind, und die aus Rust.
 */
export function submit<T>(
  liste: unknown,
  options: { language?: keyof Text },
  use: (bridge: Bridge, liste: string, options: string) => string,
): T {
  const { language = 'en' } = options;
  const { json, problems } = inspectInput(liste, language);
  if (problems.length > LIMIT) {
    const skipped = note('checks-skipped', 'info', SKIPPED[language]);
    throw invalidInput([...problems, skipped], language);
  }
  // Dort steht jetzt `null`. Rust prüft alles Übrige und übergeht, was daraus folgt.
  const broken = problems.map(({ path = '' }) => path);
  try {
    return call((bridge) => use(bridge, json, stringify({ ...options, broken })));
  } catch (error) {
    if (!isDsvError(error) || error.code !== 'invalid-input') throw error;
    const all = [...problems, ...error.diagnostics];
    throw all.length === 0 ? error : invalidInput(all, language);
  }
}

/** Nennt den ersten Fehler und die Zahl der übrigen. */
function invalidInput(diagnostics: Diagnostic[], language: keyof Text): DsvError {
  const [first] = diagnostics;
  const errors = diagnostics.filter(({ severity }) => severity === 'error').length;
  let message = `${first?.path ?? 'input'}: ${first?.message ?? ''}`;
  if (errors > 1) {
    const more = String(errors - 1);
    const others =
      language === 'de'
        ? errors === 2
          ? 'Dazu ein weiterer Fehler.'
          : `Dazu ${more} weitere Fehler.`
        : errors === 2
          ? 'And one more error.'
          : `And ${more} more errors.`;
    message += `. ${others}`;
  }
  return new DsvError('invalid-input', message, diagnostics);
}

function inspectInput(
  value: unknown,
  language: keyof Text,
): { json: string; problems: Diagnostic[] } {
  if (value === undefined || value === null) {
    throw new DsvError('invalid-input', `input: ${String(value)} is not allowed here`);
  }
  const inspection: Inspection = { problems: [], path: [], parents: [], hasNull: false, language };
  inspect(value, inspection);
  const { problems, hasNull } = inspection;
  // Ist schon das Ganze falsch, bleibt nichts zu prüfen.
  const [first] = problems;
  if (first !== undefined && first.path === undefined) throw invalidInput(problems, language);
  if (problems.length > 0) return { json: JSON.stringify(clean(value, [])), problems };
  // Eine freiwillige Angabe darf `null` sein und heißt dann dasselbe wie eine fehlende. Nur
  // dann braucht es die Umwandlung; sie macht `JSON.stringify` mehrfach langsamer.
  const json = hasNull
    ? JSON.stringify(value, (_key, item: unknown) => (item === null ? undefined : item))
    : JSON.stringify(value);
  return { json, problems };
}

/** Eine Kopie, in der `null` steht, wo `inspect` etwas beanstandet. */
function clean(value: unknown, parents: readonly object[]): unknown {
  if (value === undefined || reject(value, parents) !== undefined) return null;
  if (typeof value !== 'object' || value === null) return value;
  const inside = [...parents, value];
  if (Array.isArray(value)) return Array.from(value, (item) => clean(item, inside));
  return Object.fromEntries(
    Object.entries(value)
      .filter(([, item]) => item !== null && item !== undefined)
      .map(([key, item]) => [key, clean(item, inside)]),
  );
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
  const { path, parents, problems, language } = inspection;
  if (problems.length > LIMIT) return;
  const problem = reject(value, parents);
  if (problem !== undefined) {
    if (problems.length === LIMIT) {
      problems.push(note('too-many-diagnostics', 'warning', MORE[language]));
      return;
    }
    problems.push({
      code: 'invalid-input',
      severity: 'error',
      dataLost: false,
      message: problem[language],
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

function note(
  code: Diagnostic['code'],
  severity: Diagnostic['severity'],
  message: string,
): Diagnostic {
  return { code, severity, dataLost: false, message };
}

const SKIPPED: Text = {
  de: 'Alles Übrige wird erst danach geprüft',
  en: 'everything else is only checked after that',
};
const MORE: Text = {
  de: 'Weitere Fehler sind nicht aufgeführt',
  en: 'more errors are not listed',
};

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
