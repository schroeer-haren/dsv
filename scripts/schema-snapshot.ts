/**
 * Hält das Schema von 1.x als JSON fest. `crates/xtask/tests/schema.rs` vergleicht damit Feld
 * für Feld das Schema der Rust-Fassung. Neu zu erzeugen nur, wenn sich `src/schema` ändert; die CI prüft
 * es mit `npm run schema-snapshot:check`:
 *
 *     npm run schema-snapshot
 */

import { writeFileSync } from 'node:fs';
import type { ListSchema } from '../src/schema/list-schema.js';
import { VEREINSERGEBNISLISTE } from '../src/schema/vereinsergebnisliste.js';
import { VEREINSMELDELISTE } from '../src/schema/vereinsmeldeliste.js';
import { WETTKAMPFDEFINITIONSLISTE } from '../src/schema/wettkampfdefinitionsliste.js';
import { WETTKAMPFERGEBNISLISTE } from '../src/schema/wettkampfergebnisliste.js';

/** Mit den Klartexten der Werte, sonst ohne Doku und Fundstellen; je Feld eine Zeile. */
function render({ listenart, elements }: ListSchema): string {
  const rendered = elements.map(({ def, min, max }) => {
    const fields = def.fields.map((field) => {
      const values = field.values?.map(({ value, doc, since, tolerated, specGap }) => ({
        value,
        doc,
        since,
        tolerated,
        specGap,
      }));
      const { name, type, required, since, range, caseInsensitive } = field;
      const kept = { name, type, required, since, range, caseInsensitive, values };
      return `\n      ${JSON.stringify({ ...kept, default: field.default })}`;
    });
    const head = JSON.stringify({ name: def.name, min, max, since: def.since }).slice(0, -1);
    return `\n    ${head},"fields":[${fields.join(',')}]}`;
  });
  return `\n  ${JSON.stringify(listenart)}: [${rendered.join(',')}]`;
}

const lists = [
  WETTKAMPFDEFINITIONSLISTE,
  VEREINSMELDELISTE,
  VEREINSERGEBNISLISTE,
  WETTKAMPFERGEBNISLISTE,
];
const target = new URL('../crates/xtask/tests/schema-1.2.0.json', import.meta.url);
writeFileSync(target, `{${lists.map(render).join(',')}\n}\n`);
