import type { CompiledWasm } from '../dist/index.cjs';

/** Das fertig übersetzte Modul, wie es Edge-Umgebungen beim Import liefern; `init` nimmt es an. */
declare const wasm: CompiledWasm;
export default wasm;
