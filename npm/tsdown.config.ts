import { defineConfig } from 'tsdown';

// Beide Pakete enthalten den gemeinsamen Code aus `shared/`. Das native Modul und das
// WebAssembly entstehen aus Rust und bleiben eigene Dateien.
export default defineConfig([
  {
    entry: 'dsv/src/index.ts',
    outDir: 'dsv/dist',
    format: 'cjs',
    platform: 'node',
    target: 'node22.12',
    dts: true,
    deps: { neverBundle: [/native\/index\.js$/] },
  },
  {
    entry: 'dsv-web/src/index.ts',
    outDir: 'dsv-web/dist',
    format: 'esm',
    platform: 'browser',
    target: 'es2022',
    dts: true,
    deps: { neverBundle: [/native\/dsv(-base64)?\.js$/] },
  },
]);
