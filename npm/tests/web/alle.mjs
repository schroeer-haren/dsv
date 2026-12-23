// Fährt alle Tests aus `npm/tests` gegen die Fassung mit WebAssembly; neue sind von selbst dabei.
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** Was nur für Node.js gilt oder das Paket gar nicht benutzt. */
const OHNE = {
  'befunde.ts': 'fragt den Adapter von cargo xtask',
  'doku.ts': 'führt die Anleitungen in eigenen Prozessen aus',
  'native.ts': 'prüft das Laden der nativen Datei',
  'paket.ts': 'prüft beide Fassungen und ihre Einstiege',
  'release.ts': 'prüft die Regeln für Releases',
  'typen.ts': 'prüft Typen, die beide teilen',
};

const root = fileURLToPath(new URL('../..', import.meta.url));
const tests = readdirSync(`${root}tests`).filter((name) => name.endsWith('.ts') && !(name in OHNE));
console.log(`${String(tests.length)} Dateien: ${tests.join(', ')}`);
const { status } = spawnSync(
  process.execPath,
  ['--import', './tests/web/ersatz.mjs', '--test', ...tests.map((name) => `tests/${name}`)],
  { cwd: root, stdio: 'inherit' },
);
process.exitCode = status ?? 1;
