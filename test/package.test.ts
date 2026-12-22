import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

/**
 * Hält die Paketkonfiguration fest. Sie ist bei einem Dual-Publish aus ESM und
 * CJS die häufigste Fehlerquelle — und sie trifft erst die Nutzerinnen und
 * Nutzer, nicht die Entwicklung. `publint` und `attw` prüfen das gebaute Paket
 * im `check`-Skript; diese Tests halten zusätzlich die Absicht fest, damit ein
 * Rückschritt schon ohne Build auffällt.
 */

interface Manifest {
  readonly main: string;
  readonly module: string;
  readonly types: string;
  readonly exports: Record<string, unknown>;
  readonly typesVersions?: unknown;
  readonly dependencies?: unknown;
  readonly files: readonly string[];
}

const manifest = JSON.parse(
  readFileSync(fileURLToPath(new URL('../package.json', import.meta.url)), 'utf8'),
) as Manifest;

describe('Paketkonfiguration', () => {
  it('gibt je Modulsystem eine eigene Typdeklaration an', () => {
    // Eine einzige `types`-Bedingung wird beim Auflösen über `require` als ESM
    // gelesen, obwohl das Paket dort CJS ausliefert ("Masquerading as ESM").
    expect(manifest.exports['.']).toEqual({
      import: { types: './dist/index.d.ts', default: './dist/index.js' },
      require: { types: './dist/index.d.cts', default: './dist/index.cjs' },
    });
  });

  it('gibt die ZIP-Variante als eigenen Einstiegspunkt aus', () => {
    // Getrennt, weil sie `node:zlib` braucht und der Haupteinstieg im Browser
    // laufen soll.
    expect(manifest.exports['./zip']).toEqual({
      import: { types: './dist/zip.d.ts', default: './dist/zip.js' },
      require: { types: './dist/zip.d.cts', default: './dist/zip.cjs' },
    });
    // Für Werkzeuge, die `exports` nicht auswerten.
    expect(manifest.typesVersions).toEqual({ '*': { zip: ['./dist/zip.d.ts'] } });
  });

  it('hält den Haupteinstieg frei von Node-Modulen', () => {
    const src = fileURLToPath(new URL('../src/', import.meta.url));
    const files = readdirSync(src, { recursive: true, encoding: 'utf8' }).filter((f) =>
      f.endsWith('.ts'),
    );
    const withNode = files.filter((f) => readFileSync(join(src, f), 'utf8').includes("'node:"));
    const withZip = files.filter((f) => /from '.*\/zip\//.test(readFileSync(join(src, f), 'utf8')));

    expect(withNode).toEqual([join('zip', 'dsv8z.ts')]);
    expect(withZip).toEqual([]);
  });

  it('kommt ohne Laufzeitabhängigkeit aus', () => {
    expect(manifest.dependencies).toBeUndefined();
  });

  it('stellt die package.json selbst bereit', () => {
    // Viele Werkzeuge lesen die package.json des Pakets zur Laufzeit; ohne
    // diesen Eintrag scheitert das an der `exports`-Map.
    expect(manifest.exports['./package.json']).toBe('./package.json');
  });

  it('nennt die Einstiegspunkte für Werkzeuge ohne exports-Unterstützung', () => {
    expect(manifest.main).toBe('./dist/index.cjs');
    expect(manifest.module).toBe('./dist/index.js');
    expect(manifest.types).toBe('./dist/index.d.ts');
  });

  it('liefert nur dist aus', () => {
    expect(manifest.files).toEqual(['dist']);
  });
});
