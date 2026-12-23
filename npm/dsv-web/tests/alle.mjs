// Fährt alle Tests aus `npm/tests` gegen das Browser-Paket; neue sind von selbst dabei.
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** Was nur für Node.js gilt oder das Paket gar nicht benutzt. */
const OHNE = {
  'befunde.ts': 'fragt den Adapter von cargo xtask',
  'doku.ts': 'führt die Anleitungen des Node-Pakets aus',
  'native.ts': 'prüft das Laden der nativen Datei',
  'paket.ts': 'prüft ESM und CommonJS des Node-Pakets',
  'typen.ts': 'prüft Typen, die beide teilen',
};

const root = fileURLToPath(new URL('../..', import.meta.url));
const tests = readdirSync(`${root}tests`).filter((name) => name.endsWith('.ts') && !(name in OHNE));
console.log(`${String(tests.length)} Dateien: ${tests.join(', ')}`);
const { status } = spawnSync(
  process.execPath,
  ['--import', './dsv-web/tests/ersatz.mjs', '--test', ...tests.map((name) => `tests/${name}`)],
  { cwd: root, stdio: 'inherit' },
);
process.exitCode = status ?? 1;
