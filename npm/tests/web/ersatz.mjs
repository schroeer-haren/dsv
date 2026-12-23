// Lässt die gemeinsame Testreihe aus `npm/tests` unverändert gegen die Fassung mit WebAssembly
// laufen: `node --import` lädt sie, und jeder Import von `@schroeer-haren/dsv` bekommt sie.
import { registerHooks } from 'node:module';

import { init } from '@schroeer-haren/dsv/web';

await init();
registerHooks({
  resolve: (specifier, context, next) =>
    next(specifier === '@schroeer-haren/dsv' ? '@schroeer-haren/dsv/web' : specifier, context),
});
