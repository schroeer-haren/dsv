import { defineConfig } from 'tsdown';

// Zwei Fassungen desselben Codes aus `shared/`: für Node.js mit den nativen Dateien, für alles
// andere mit WebAssembly. Was aus Rust entsteht, bleibt in eigenen Dateien. Die Typen gelten für
// beide und entstehen deshalb nur einmal.
export default defineConfig([
  {
    entry: 'dsv/src/index.ts',
    outDir: 'dsv/dist',
    format: 'cjs',
    platform: 'node',
    target: 'node22.12',
    dts: true,
    deps: { neverBundle: [/lader\.cjs$/] },
  },
  {
    entry: { index: 'dsv/src/web.ts' },
    outDir: 'dsv/web',
    clean: false, // hier liegt schon, was `npm run wasm` erzeugt
    format: 'esm',
    platform: 'browser',
    target: 'es2022',
    dts: false,
    outExtensions: () => ({ js: '.mjs' }),
    deps: { neverBundle: [/web\/(glue|base64)\.mjs$/] },
  },
]);
