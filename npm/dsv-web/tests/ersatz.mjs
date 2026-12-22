// Lässt die gemeinsame Testreihe aus `npm/tests` unverändert gegen das Browser-Paket laufen:
// `node --import` lädt es, und jeder Import von `@schroeer-haren/dsv` bekommt es.
import { readFileSync } from 'node:fs';
import { registerHooks } from 'node:module';

import { init } from '@schroeer-haren/dsv-web';

await init(readFileSync(new URL('../native/dsv_bg.wasm', import.meta.url)));
registerHooks({
  resolve: (specifier, context, next) =>
    next(specifier === '@schroeer-haren/dsv' ? '@schroeer-haren/dsv-web' : specifier, context),
});
