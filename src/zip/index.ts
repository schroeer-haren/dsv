/**
 * @schroeer-haren/dsv/zip
 *
 * Packt und entpackt die gepackte Dateivariante `.DSV8z` (dsv8.md:165-170).
 *
 * Ein eigener Einstiegspunkt, weil er `node:zlib` braucht: Der Haupteinstieg
 * bleibt damit frei von Node-Modulen und läuft weiter im Browser.
 */

export { DsvZipError, packDsv8z, unpackDsv8z } from './dsv8z.js';
export type { DsvZipErrorCode, UnpackedDsv8z, UnpackOptions } from './dsv8z.js';
