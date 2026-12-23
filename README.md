# @schroeer-haren/dsv

[![npm](https://img.shields.io/npm/v/@schroeer-haren/dsv.svg)](https://www.npmjs.com/package/@schroeer-haren/dsv)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

_[English](npm/dsv/README.en.md)_

Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands: **DSV7** und **DSV8**, alle
vier Listenarten. Für Node.js, den Browser und Rust.

> **Von 1.x auf 2.0?** Die [Anleitung zum Umstieg](docs/migration-2.md) zeigt für jede Liste vorher und
> nachher. 1.x steht auf dem Zweig [`1.x`](https://github.com/schroeer-haren/dsv/tree/1.x).

```bash
npm install @schroeer-haren/dsv
```

```ts
import { readFile } from 'node:fs/promises';
import { read, Zeit } from '@schroeer-haren/dsv';

const { liste, diagnostics } = read(await readFile('protokoll.dsv8'), { expect: 'Ergebnisliste' });

for (const { name, starts } of liste.personen) {
  console.log(
    name,
    starts.map(({ endzeit }) => endzeit && Zeit.format(endzeit)),
  );
}
```

| Thema                                               | Wo                                   |
| --------------------------------------------------- | ------------------------------------ |
| Lesen, melden, schreiben, Befunde                   | [Anleitung](npm/dsv/README.md)       |
| React, Next.js, Web Worker, Edge-Umgebungen, Tests  | [Im Browser](docs/browser.md)        |
| Vollständige Beispiele                              | [`examples/`](examples)              |
| Jedes Element, Feld und jeder Code in DSV7 und DSV8 | [Referenz](docs/format/README.md)    |
| Rust-Crate `dsv-schwimmen`                          | [`crates/dsv`](crates/dsv/README.md) |
| Aufbau und Entscheidungen                           | [Entwurf](docs/design/version-2.md)  |
| Was sich wann geändert hat                          | [Changelog](CHANGELOG.md)            |

## Entwicklung

Der Kern ist in Rust geschrieben (`crates/`), die TypeScript-Schnittstelle liegt in `npm/`. Übersetzt
und getestet wird in GitHub Actions; `npm/package.json` nennt die einzelnen Befehle. Die Ordner `src/`
und `test/` enthalten noch 1.x, gegen das Version 2 verglichen wird.

Ein Release beschreibt Abschnitt 11.5 im [Entwurf](docs/design/version-2.md).

## Lizenz

MIT
