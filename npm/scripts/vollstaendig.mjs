// Bricht ab, wenn eine der acht nativen Dateien fehlt, eine überzählig ist oder eine aus einem
// anderen Commit stammt. Danach kann ein Paket nicht mehr unvollständig erscheinen.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';

const folder = new URL('../dsv/native/', import.meta.url);
const expected = Object.keys(createRequire(import.meta.url)('../dsv/lader.cjs'))
  .map((target) => `dsv.${target}.node`)
  .sort();
const found = readdirSync(folder)
  .filter((name) => name.endsWith('.node'))
  .sort();
const missing = expected.filter((name) => !found.includes(name));
const surplus = found.filter((name) => !expected.includes(name));
if (missing.length > 0 || surplus.length > 0) {
  throw new Error(
    `Es fehlen: ${missing.join(', ') || '–'}; überzählig: ${surplus.join(', ') || '–'}`,
  );
}
if (expected.length !== 8) throw new Error(`${expected.length} statt acht Ziele in lader.cjs`);

const head = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
for (const name of expected) {
  const note = new URL(`${name}.commit`, folder);
  const commit = readFileSync(note, 'utf8').trim();
  if (commit !== head) throw new Error(`${name} stammt aus ${commit}, nicht aus ${head}`);
  rmSync(note);
  console.log(`${name}: ${statSync(new URL(name, folder)).size} Bytes, ${commit.slice(0, 9)}`);
}
