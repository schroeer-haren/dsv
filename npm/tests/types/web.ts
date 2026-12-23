// Beide Fassungen haben dieselbe Schnittstelle, auch `init`.
import * as node from '@schroeer-haren/dsv';
import type * as web from '@schroeer-haren/dsv/web';

type Gleich<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;

export const funktionen: Gleich<typeof node, typeof web> = true;
export const modell: Gleich<node.Ergebnisliste, web.Ergebnisliste> = true;
export const befund: Gleich<node.Diagnostic, web.Diagnostic> = true;

// Ein Modell vom Server lässt sich im Browser weiterverarbeiten.
export const weiter = (liste: node.Liste): web.Liste => liste;

export const quellen = (response: Response, module: WebAssembly.Module, data: Uint8Array) => [
  node.init(),
  node.init('/dsv.wasm', { retry: true }),
  node.init(new URL('https://example.org/dsv.wasm')),
  node.init(response),
  node.init(module),
  node.init(new Uint8Array(data)),
  // @ts-expect-error Einstellungen stehen an zweiter Stelle.
  node.init({ retry: true }),
];
