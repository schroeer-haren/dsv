import { connect, isConnected } from '../../shared/src/bridge.js';

export * from '../../shared/src/index.js';

let loading: Promise<void> | undefined;

/**
 * Lädt das WebAssembly. Danach ist alles synchron und gleich wie in Node.js.
 *
 * Weitere Aufrufe warten auf denselben Ladevorgang.
 *
 * @param source Eine selbst ausgelieferte `dsv.wasm`. Ohne Angabe wird die mitgelieferte
 * Fassung nachgeladen, ohne Einstellungen am Bundler.
 */
export function init(source?: string | URL | Response | BufferSource): Promise<void> {
  if (isConnected()) return Promise.resolve();
  loading ??= load(source).catch((error: unknown) => {
    // Ein neuer Versuch soll möglich sein, etwa nach einem Netzausfall.
    loading = undefined;
    throw error;
  });
  return loading;
}

async function load(source: string | URL | Response | BufferSource | undefined): Promise<void> {
  const wasm = await import('../native/dsv.js');
  await wasm.default({ module_or_path: source ?? (await bundled()) });
  connect({
    read: wasm.read,
    check: wasm.check,
    write: wasm.write,
    convert: wasm.convert,
    pack: wasm.pack,
    document: wasm.document,
    documentSetFields: wasm.document_set_fields,
  });
}

/**
 * Die mitgelieferte Fassung. Sie ist gepackt und dann erst als Base64 abgelegt: So überträgt
 * ein Server nicht mehr als bei einer eigenen `.wasm`-Datei; Base64 allein wüchse um ein Drittel.
 */
async function bundled(): Promise<ArrayBuffer> {
  const { default: base64 } = await import('../native/dsv-base64.js');
  const packed = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}
