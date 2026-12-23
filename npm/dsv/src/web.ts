import { connect } from '../../shared/src/bridge.js';
import type { Bridge } from '../../shared/src/bridge.js';
import { DsvError, isDsvError } from '../../shared/src/errors.js';
import { decoder } from '../../shared/src/text.js';
import type { FetchedFile, InitOptions, InitSource } from '../../shared/src/init.js';

export * from '../../shared/src/index.js';

type Glue = typeof import('../web/glue.mjs');

interface Attempt {
  /** Woran zwei Quellen als gleich gelten. */
  key: unknown;
  promise: Promise<void>;
  failed: boolean;
}
let attempt: Attempt | undefined;

/** Abgelehnte Aufrufe; auch sie bekommen beim nächsten Mal dasselbe Promise. */
const refused = new Map<unknown, Promise<void>>();

/** Lädt das WebAssembly. Beschrieben ist `init` in `index.ts`, dessen Typen für beide gelten. */
export function init(source?: InitSource, options: InitOptions = {}): Promise<void> {
  const key = typeof source === 'string' || isUrl(source) ? address(source) : source;
  if (attempt !== undefined && !(attempt.failed && options.retry === true)) {
    if (attempt.failed || source === undefined || key === attempt.key) return attempt.promise;
    return refuse(key);
  }
  attempt = start(source, key);
  return attempt.promise;
}

const isUrl = (source: unknown): source is { readonly href: string } =>
  typeof source === 'object' && source !== null && 'href' in source;

function start(source: InitSource | undefined, key: unknown): Attempt {
  const promise = load(source).catch((error: unknown) => {
    next.failed = true;
    throw isDsvError(error) ? error : failed('it could not be started', error);
  });
  const next: Attempt = { key, promise, failed: false };
  return next;
}

/** Geladen bleibt, was zuerst kam; ein neuer Versuch änderte daran nichts. */
function refuse(key: unknown): Promise<void> {
  const known = refused.get(key);
  if (known !== undefined) return known;
  const promise = Promise.reject<void>(
    failed('it is already loaded from another source', undefined, 'Call init() without a source.'),
  );
  refused.set(key, promise);
  return promise;
}

/** `/dsv.wasm` und die volle Adresse meinen dieselbe Datei. */
function address(source: string | { readonly href: string }): string {
  const text = typeof source === 'string' ? source : source.href;
  const base = (globalThis as { location?: { href?: string } }).location?.href;
  return URL.canParse(text, base) ? new URL(text, base).href : text;
}

async function load(source: InitSource | undefined): Promise<void> {
  const compiled = isModule(source);
  if (!compiled) await requireWebAssembly();
  const [glue, module] = await Promise.all([
    import('../web/glue.mjs').catch(missingChunk),
    compiled ? source : compile(source),
  ]);
  const [section] = WebAssembly.Module.customSections(module, 'dsv-version');
  const version = section === undefined ? 'unknown' : decoder.decode(section);
  if (version !== glue.VERSION) {
    throw failed(`the file has version ${version}, but this package needs ${glue.VERSION}`);
  }
  glue.initSync({ module });
  connect(restarting(glue));
}

/** Über den Namen, weil ein Modul aus einem anderen Fenster eine eigene Klasse hat. */
const isModule = (source: unknown): source is WebAssembly.Module =>
  Object.prototype.toString.call(source) === '[object WebAssembly.Module]';

/** Die kleinste gültige Datei. Scheitert schon sie, liegt es nicht an unserer. */
const EMPTY = Uint8Array.of(0, 0x61, 0x73, 0x6d, 1, 0, 0, 0);

async function requireWebAssembly(): Promise<void> {
  try {
    await WebAssembly.compile(EMPTY);
  } catch (cause) {
    throw new DsvError(
      'wasm-blocked',
      "WebAssembly is not allowed here. In a browser, a Content-Security-Policy needs 'wasm-unsafe-" +
        "eval' in script-src; some browsers also have a setting or a lockdown mode that turns it " +
        'off. An edge runtime needs the compiled dsv.wasm passed to init(); how to import it there: ' +
        'https://github.com/schroeer-haren/dsv/blob/main/docs/browser.md#edge-umgebungen',
      [],
      { cause },
    );
  }
}

async function compile(source: InitSource | undefined): Promise<WebAssembly.Module> {
  const bytes = source === undefined ? await bundled() : await content(source);
  try {
    return await WebAssembly.compile(bytes);
  } catch (cause) {
    throw failed('the content is not WebAssembly', cause);
  }
}

const isResponse = (source: InitSource): source is FetchedFile =>
  typeof source === 'object' && 'bodyUsed' in source;

async function content(source: InitSource): Promise<BufferSource> {
  if (ArrayBuffer.isView(source)) return source;
  if (Object.prototype.toString.call(source) === '[object ArrayBuffer]') {
    return source as ArrayBuffer;
  }
  if (isResponse(source)) return download('the response', () => source);
  if (typeof source === 'string' || isUrl(source)) {
    const target = typeof source === 'string' ? source : source.href;
    return download(target, () => fetch(target));
  }
  throw failed('the source must be an address, a response, or the content of dsv.wasm');
}

async function download(
  name: string,
  get: () => FetchedFile | Promise<FetchedFile>,
): Promise<ArrayBuffer> {
  try {
    const response = await get();
    if (response.bodyUsed) throw failed('the given response has already been read');
    if (response.ok) return await response.arrayBuffer();
    throw failed(`${response.url || 'the server'} answered with status ${String(response.status)}`);
  } catch (cause) {
    throw isDsvError(cause) ? cause : failed(`${name} could not be fetched`, cause);
  }
}

/**
 * Die mitgelieferte Fassung. Sie ist gepackt und dann erst als Base64 abgelegt: So überträgt
 * ein Server nicht mehr als bei einer eigenen `.wasm`-Datei; Base64 allein wüchse um ein Drittel.
 */
async function bundled(): Promise<ArrayBuffer> {
  const { default: base64 } = await import('../web/base64.mjs').catch(missingChunk);
  const packed = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
  // Nicht über `Blob`: jsdom ersetzt ihn durch einen ohne `stream()`.
  const { readable, writable } = new DecompressionStream('gzip');
  const writer = writable.getWriter();
  const written = writer.write(packed).then(() => writer.close());
  const [bytes] = await Promise.all([new Response(readable).arrayBuffer(), written]);
  return bytes;
}

function missingChunk(cause: unknown): never {
  throw failed('a part of the package could not be fetched', cause);
}

const RETRY = 'After fixing the cause, init(source, { retry: true }) tries again.';

function failed(reason: string, cause?: unknown, hint = RETRY): DsvError {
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
