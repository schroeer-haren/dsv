// Die Hülle aus `crates/dsv-wasm`. `dsv.js` und `dsv_bg.wasm` entstehen mit `wasm-bindgen`.
export default function init(options: {
  module_or_path: string | URL | Response | BufferSource;
}): Promise<unknown>;
export function read(data: Uint8Array, options: string): string;
export function check(liste: string, options: string): string;
export function write(liste: string, options: string): string;
export function convert(liste: string, options: string): string;
export function pack(name: string, text: string): string;
export function document(data: Uint8Array): string;
export function document_set_fields(data: Uint8Array, edits: string): string;
