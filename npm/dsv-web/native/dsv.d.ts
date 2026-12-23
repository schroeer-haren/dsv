// Die Hülle aus `crates/dsv-wasm`. `dsv.js` und `dsv_bg.wasm` entstehen mit `wasm-bindgen`.
export function initSync(options: { module: WebAssembly.Module }): unknown;
/** Ersetzt die Instanz durch eine neue aus demselben Modul. */
export function __wbg_reset_state(): void;
/** Version des Pakets, aus dem diese Datei stammt. */
export const VERSION: string;
export function read(data: Uint8Array, options: string): string;
export function check(liste: string, options: string): string;
export function write(liste: string, options: string): string;
export function convert(liste: string, options: string): string;
export function pack(name: string, text: string): string;
export function unpack(data: Uint8Array, options: string): string;
export function document(data: Uint8Array, options: string): string;
export function document_set_fields(data: Uint8Array, edits: string): string;
