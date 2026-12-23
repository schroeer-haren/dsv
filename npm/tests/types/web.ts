// Beide Pakete haben dieselbe Schnittstelle; im Browser kommt allein `init` dazu.
import type * as node from '@schroeer-haren/dsv';
import type * as web from '@schroeer-haren/dsv-web';

type Gleich<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;

export const funktionen: Gleich<typeof node, Omit<typeof web, 'init'>> = true;
export const modell: Gleich<node.Ergebnisliste, web.Ergebnisliste> = true;
export const befund: Gleich<node.Diagnostic, web.Diagnostic> = true;

// Ein Modell vom Server lässt sich im Browser weiterverarbeiten.
export const weiter = (liste: node.Liste): web.Liste => liste;
