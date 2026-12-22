// Nennt, was die Größe des WebAssembly treibt: Abschnitte und Code je Herkunft.
//
// Aufruf: node wasm-groesse.mjs <datei mit Namen> [Zahl der Funktionen]. Die Namen fehlen in der
// ausgelieferten Datei; `CARGO_PROFILE_WASM_STRIP=false npm run wasm` lässt sie stehen.
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';

const [file, count = '40'] = process.argv.slice(2);
const bytes = readFileSync(file);
let at = 8;
const number = () => {
  let value = 0;
  for (let shift = 0; ; shift += 7) {
    const byte = bytes[at++];
    value += (byte & 127) * 2 ** shift;
    if (byte < 128) return value;
  }
};
const string = () => {
  const length = number();
  at += length;
  return bytes.toString('utf8', at - length, at);
};

const SECTIONS = 'custom type import function table memory global export start element code data';
const sections = [];
const sizes = [];
const names = new Map();
let imported = 0;
while (at < bytes.length) {
  const id = bytes[at++];
  const size = number();
  const end = at + size;
  sections.push([
    SECTIONS.split(' ')[id] ?? `Abschnitt ${id}`,
    size,
    gzipSync(bytes.subarray(at, end)).length,
  ]);
  if (id === 2) {
    // Nur Funktionen zählen für die Nummern; wasm-bindgen führt fast nichts anderes ein.
    for (let n = number(); n > 0; n--) {
      string();
      string();
      const kind = bytes[at++];
      if (kind === 0) imported++;
      if (kind === 0) number();
      else if (kind === 3) at += 2;
      else throw new Error('unerwarteter Import');
    }
  } else if (id === 10) {
    for (let n = number(); n > 0; n--) {
      const length = number();
      sizes.push(length);
      at += length;
    }
  } else if (id === 0 && string() === 'name') {
    while (at < end) {
      const kind = bytes[at++];
      const next = number() + at;
      if (kind === 1)
        for (let n = number(); n > 0; n--)
          names.set(number(), string().replaceAll(/\[[0-9a-f]{8,}\]/g, ''));
      at = next;
    }
  }
  at = end;
}

const kb = (n) => (n / 1024).toFixed(1);
console.log('| Abschnitt | KB | gzip einzeln |\n|---|---|---|');
for (const [name, size, gz] of sections)
  if (size > 200) console.log(`| ${name} | ${kb(size)} | ${kb(gz)} |`);

const functions = sizes.map((size, index) => ({ size, name: names.get(index + imported) ?? '?' }));
const group = (rule) => {
  const sums = new Map();
  for (const { size, name } of functions) {
    const key = rule(name);
    const [sum, n] = sums.get(key) ?? [0, 0];
    sums.set(key, [sum + size, n + 1]);
  }
  return [...sums].sort((a, b) => b[1][0] - a[1][0]);
};
const table = (title, rows) => {
  console.log(`\n| ${title} | KB | Funktionen |\n|---|---|---|`);
  for (const [key, [size, n]] of rows) console.log(`| \`${key}\` | ${kb(size)} | ${n} |`);
};
// `<dsv::model::X as serde::Deserialize>::…` gehört zum JSON-Lesen, nicht zum Modell.
const purpose = (name) => {
  if (/deserialize|::de::|Visitor|json_path/i.test(name)) return 'JSON lesen (serde)';
  if (/serialize|::ser::/i.test(name)) return 'JSON schreiben (serde)';
  if (/dsv::diagnostic::(message|label)/.test(name)) return 'Meldungstexte';
  const path = /dsv(?:_bridge|_wasm)?::(\w+)/.exec(name);
  if (path !== null) return path[0];
  if (/unicode_normalization/.test(name)) return 'unicode_normalization';
  if (/dlmalloc/.test(name)) return 'dlmalloc';
  if (/^<?&?(core|alloc|std)::/.test(name))
    return `Standardbibliothek: ${/(core|alloc|std)::\w+/.exec(name)[0]}`;
  return 'Übriges';
};
table('Herkunft', group(purpose).slice(0, 30));
table(
  'Größte Funktionen',
  group((name) => name.replace(/::h[0-9a-f]{16}$/, '')).slice(0, Number(count)),
);
