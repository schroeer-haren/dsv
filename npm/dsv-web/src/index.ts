import { connect } from '../../shared/src/bridge.js';
import type { Bridge } from '../../shared/src/bridge.js';
import { DsvError, isDsvError } from '../../shared/src/errors.js';

export * from '../../shared/src/index.js';

/** Woher das WebAssembly kommt: Adresse, Antwort von `fetch` oder der Inhalt selbst. */
type Source = string | URL | Response | BufferSource;
type Glue = typeof import('../native/dsv.js');

/** Einstellungen zum Laden. */
export interface InitOptions {
  /** Versucht es nach einem Fehler noch einmal. Ohne Fehler ändert es nichts. */
  retry?: boolean;
}

interface Attempt {
  /** Woran zwei Quellen als gleich gelten. */
  key: unknown;
  promise: Promise<void>;
  failed: boolean;
}
let attempt: Attempt | undefined;

/** Abgelehnte Aufrufe; auch sie bekommen beim nächsten Mal dasselbe Promise. */
const refused = new Map<unknown, Promise<void>>();

/**
 * Lädt das WebAssembly. Danach ist alles synchron und gleich wie in Node.js.
 *
 * Jeder Aufruf bekommt dasselbe Promise, auch nach einem Fehler. `init()` darf deshalb vor jedem
 * Lesen stehen und in React auch in `use(init())`. Einen neuen Versuch verlangt man ausdrücklich:
 * `init(source, { retry: true })`.
 *
 * Scheitert mit einem `DsvError`: `wasm-blocked`, wenn die Content-Security-Policy oder der
 * Browser WebAssembly verbietet, und `load-failed`, wenn die Datei fehlt oder nicht passt, wenn
 * schon eine andere Quelle geladen ist oder wenn der Aufruf ohne Quelle auf dem Server geschieht.
 *
 * @param source Eine selbst ausgelieferte `dsv.wasm` derselben Version. Ohne Angabe wird die
 * mitgelieferte Fassung nachgeladen, ohne Einstellungen am Bundler. Ist schon etwas geladen,
 * genügt danach überall `init()`.
 */
export function init(source?: Source, options: InitOptions = {}): Promise<void> {
  const key = source instanceof URL || typeof source === 'string' ? address(source) : source;
  if (attempt === undefined) {
    if (source === undefined && isServer()) {
      return refuse(
        key,
        'on the server, init() needs the content of dsv.wasm; call it in the browser',
      );
    }
  } else if (!(attempt.failed && options.retry === true)) {
    if (attempt.failed || source === undefined || key === attempt.key) return attempt.promise;
    return refuse(key, 'it is already loaded from another source; call init() without one');
  }
  attempt = start(source, key);
  return attempt.promise;
}

function start(source: Source | undefined, key: unknown): Attempt {
  const promise = load(source).catch((error: unknown) => {
    next.failed = true;
    throw isDsvError(error) ? error : failed('it could not be started', error);
  });
  const next: Attempt = { key, promise, failed: false };
  return next;
}

function refuse(key: unknown, reason: string): Promise<void> {
  const known = refused.get(key);
  if (known !== undefined) return known;
  const promise = Promise.reject<void>(failed(reason));
  refused.set(key, promise);
  return promise;
}

/** `/dsv.wasm` und die volle Adresse meinen dieselbe Datei. */
function address(source: string | URL): string {
  const base = (globalThis as { location?: { href?: string } }).location?.href;
  return URL.canParse(source, base) ? new URL(source, base).href : String(source);
}

/** Weder Seite noch Worker, etwa beim Rendern in Next.js. */
function isServer(): boolean {
  return !('window' in globalThis) && !('WorkerGlobalScope' in globalThis);
}

async function load(source: Source | undefined): Promise<void> {
  await requireWebAssembly();
  const [glue, module] = await Promise.all([
    import('../native/dsv.js').catch(missingChunk),
    compile(source),
  ]);
  const [section] = WebAssembly.Module.customSections(module, 'dsv-version');
  const version = section === undefined ? 'unknown' : new TextDecoder().decode(section);
  if (version !== glue.VERSION) {
    throw failed(`the file has version ${version}, but this package needs ${glue.VERSION}`);
  }
  glue.initSync({ module });
  connect(restarting(glue));
}

/** Die kleinste gültige Datei. Scheitert schon sie, liegt es nicht an unserer. */
const EMPTY = Uint8Array.of(0, 0x61, 0x73, 0x6d, 1, 0, 0, 0);

async function requireWebAssembly(): Promise<void> {
  try {
    await WebAssembly.compile(EMPTY);
  } catch (cause) {
    throw new DsvError(
      'wasm-blocked',
      "WebAssembly is not allowed here. A Content-Security-Policy needs 'wasm-unsafe-eval' in " +
        'script-src; some browsers also have a setting or a lockdown mode that turns it off.',
      [],
      { cause },
    );
  }
}

async function compile(source: Source | undefined): Promise<WebAssembly.Module> {
  const bytes = source === undefined ? await bundled() : await download(source);
  try {
    return await WebAssembly.compile(bytes);
  } catch (cause) {
    throw failed('the content is not WebAssembly', cause);
  }
}

async function download(source: Source): Promise<BufferSource> {
  if (typeof source !== 'string' && !(source instanceof URL) && !(source instanceof Response)) {
    return source;
  }
  try {
    if (source instanceof Response && source.bodyUsed) {
      throw failed('the given response has already been read');
    }
    const response = source instanceof Response ? source : await fetch(source);
    if (response.ok) return await response.arrayBuffer();
    throw failed(`${response.url || 'the server'} answered with status ${String(response.status)}`);
  } catch (cause) {
    throw isDsvError(cause)
      ? cause
      : failed(
          `${source instanceof Response ? 'the response' : String(source)} could not be fetched`,
          cause,
        );
  }
}

/**
 * Die mitgelieferte Fassung. Sie ist gepackt und dann erst als Base64 abgelegt: So überträgt
 * ein Server nicht mehr als bei einer eigenen `.wasm`-Datei; Base64 allein wüchse um ein Drittel.
 */
async function bundled(): Promise<ArrayBuffer> {
  const { default: base64 } = await import('../native/dsv-base64.js').catch(missingChunk);
  const packed = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}

function missingChunk(cause: unknown): never {
  throw failed('a part of the package could not be fetched', cause);
}

function failed(reason: string, cause?: unknown): DsvError {
  const hint = 'After fixing the cause, init(source, { retry: true }) tries again.';
  return new DsvError('load-failed', `Loading the DSV library failed: ${reason}. ${hint}`, [], {
    cause,
  });
}

/**
 * Reicht die Aufrufe durch. Bricht einer ab, etwa weil der Speicher nicht reicht, ist die Instanz
 * danach unbrauchbar; vor dem nächsten Aufruf entsteht aus demselben Modul eine neue.
 */
function restarting(glue: Glue): Bridge {
  let broken = false;
  const run = (call: () => string): string => {
    if (broken) glue.__wbg_reset_state();
    broken = true;
    const answer = call();
    broken = false;
    return answer;
  };
  return {
    read: (data, options) => run(() => glue.read(data, options)),
    check: (liste, options) => run(() => glue.check(liste, options)),
    write: (liste, options) => run(() => glue.write(liste, options)),
    convert: (liste, options) => run(() => glue.convert(liste, options)),
    pack: (name, text) => run(() => glue.pack(name, text)),
    unpack: (data, options) => run(() => glue.unpack(data, options)),
    document: (data, options) => run(() => glue.document(data, options)),
    documentSetFields: (data, edits) => run(() => glue.document_set_fields(data, edits)),
  };
}
