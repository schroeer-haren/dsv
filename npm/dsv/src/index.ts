import { connect } from '../../shared/src/bridge.js';
import type { InitOptions, InitSource } from '../../shared/src/init.js';
import { loadNative } from './native.js';

connect(loadNative());

export * from '../../shared/src/index.js';

const ready = Promise.resolve();

/**
 * Macht die Bibliothek bereit. Danach ist alles synchron.
 *
 * In Node.js ist sie es schon beim Import, und der Aufruf bewirkt nichts. Im Browser, in
 * Edge-Umgebungen und unter `@schroeer-haren/dsv/web` lädt er das WebAssembly. Code für beide
 * Seiten ruft deshalb einfach immer `await init()` auf.
 *
 * Jeder Aufruf bekommt dasselbe Promise, auch nach einem Fehler. `init()` darf vor jedem Lesen
 * stehen und in React auch in `use(init())`. Einen neuen Versuch verlangt man ausdrücklich:
 * `init(source, { retry: true })`.
 *
 * Scheitert mit einem `DsvError`: `wasm-blocked`, wenn die Umgebung WebAssembly verbietet, und
 * `load-failed`, wenn die Datei fehlt oder nicht passt oder schon eine andere Quelle geladen ist.
 *
 * @param _source Eine selbst ausgelieferte `dsv.wasm` derselben Version oder ihr fertiges Modul.
 * Ohne Angabe lädt das Paket die mitgelieferte Fassung. Ist schon etwas geladen, genügt `init()`.
 * @param _options Einstellungen zum Laden.
 */
export function init(_source?: InitSource, _options?: InitOptions): Promise<void> {
  return ready;
}
