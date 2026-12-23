# @schroeer-haren/dsv

_[Deutsch](https://github.com/schroeer-haren/dsv/blob/v2/npm/dsv/README.md)_

Reads, checks and writes the meet files of the German Swimming Federation (Deutscher
Schwimm-Verband): **DSV7** and **DSV8**, all four list types, also packed as `.DSV8z`. One package for Node.js and the browser.

> **Pre-release of 2.0.** The API may still change before 2.0.0. The stable version is
> [1.x](https://github.com/schroeer-haren/dsv/tree/main), which `npm install @schroeer-haren/dsv`
> still installs. The [migration guide](https://github.com/schroeer-haren/dsv/blob/v2/docs/migration-2.md)
> (in German) lists every change.

```bash
npm install @schroeer-haren/dsv@next
```

The models use the German terms of the standard, so that you can find each field there. Findings
come in English unless you ask for `{ language: 'de' }`.

| Term                        | Meaning                                   |
| --------------------------- | ----------------------------------------- |
| `Wettkampfdefinitionsliste` | meet invitation: sessions, events, fees   |
| `Vereinsmeldeliste`         | entries of one club                       |
| `Ergebnisliste`             | results, of the whole meet or of one club |
| `wettkampf`, `abschnitt`    | event, session                            |
| `wertung`, `klasse`         | ranking within an event, its age group    |
| `meldezeit`, `endzeit`      | entry time, final time                    |
| `kennzahl`                  | four-digit club number, as text           |

## Read results

```ts
import { readFile } from 'node:fs/promises';
import { gueltigeZeit, index, read, Zeit } from '@schroeer-haren/dsv';

const { liste } = read(await readFile('protokoll.dsv8'), { expect: 'Ergebnisliste' });
const lookup = index(liste);

const lines: string[] = [];
for (const person of liste.personen) {
  for (const start of person.starts) {
    const event = lookup.wettkampf(start.wettkampf);
    const time = gueltigeZeit(start); // skips disqualified and unfinished swims
    if (!event || time === undefined) continue;
    lines.push(`${person.name}: ${event.strecke.meter} m ${event.technik} ${Zeit.format(time)}`);
  }
}
lines; // → ['Muster, Alex: 100 m lagen 1:04,00']
```

`expect` names the list type, and TypeScript then knows every field. The results of a meet and
those of a single club share one model. Without `expect`, `liste.listenart` tells the types apart.

## Enter a club

`neueMeldung` takes the meet, its sessions and events from the invitation. `write` checks the
entries before it creates the file:

```ts
import { readFile } from 'node:fs/promises';
import { neueMeldung, read, write, Zeit } from '@schroeer-haren/dsv';

const { liste: invitation } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

const entries = {
  ...neueMeldung(invitation, {
    erzeuger: { software: 'Club manager', version: '3.2', kontakt: 'info@example.org' },
    verein: { name: 'SV Haren', kennzahl: '1234', landesverband: 9, nation: 'GER' },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  }),
  personen: [
    {
      id: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'weiblich',
      jahrgang: 2012,
      starts: [{ wettkampf: 1, meldezeit: Zeit.parse('1:12,10') }],
    },
  ],
} as const;

const file = write(entries, { version: 8 });
file.name; // → '2027-01-10-Haren-SVHaren-Me.DSV8'
file.pack().name; // → '2027-01-10-Haren-SVHaren-Me.DSV8z'
```

Leave out what is empty; `null` and `undefined` both mean “not given”.

## Findings

Real files often deviate from the standard. `read` therefore returns the model **and** everything
it noticed:

```ts
import { readFile } from 'node:fs/promises';
import { read } from '@schroeer-haren/dsv';

const text = await readFile('protokoll.dsv8', 'utf8');
const { diagnostics, complete } = read(text.replace('00:01:04,00', '00:01:O4,00'));

const [finding] = diagnostics.filter(({ severity }) => severity === 'error');
finding?.code; // → 'invalid-value'
finding?.line; // → 16
finding?.path; // → 'personen[0].starts[0].endzeit'
complete; // → false
```

- **`diagnostics`**: findings with a stable `code`, severity, line, path in the model and a
  sentence.
- **`complete`**: whether the model holds everything from the file. What is missing is listed in
  `liste.losses`, and `write` refuses such a model instead of losing data silently.
- **`DsvError`** is thrown by `read` only if there is nothing to read or the list type differs.
  `isDsvError(error)` recognizes it.

Later versions may add codes, for findings and for errors. Always give a `switch` over `code` a
`default`.

`check(liste, { version })` returns the findings of `write` without writing.

When there is nothing to read, `read` throws a `DsvError`. Its `code` gives the reason: `not-dsv`,
`unsupported-version`, `too-large`, and for packed files `archive-damaged`, `archive-encrypted`
(password), `archive-file-count`, `archive-file-name`, `archive-nested` or `archive-unsupported`.

**Only `code`, `path` and `line` are safe to log.** `message`, `value` and `losses` can contain text
from the file, including names and DSV IDs of children.

## In the browser

Same import, same functions, plus one `await init()`, which loads about 270 KB:

```ts
import { init, read } from '@schroeer-haren/dsv';

export async function readFile(file: File) {
  await init(); // loads once, then returns immediately
  return read(await file.arrayBuffer());
}
```

A bundler only includes the WebAssembly, no native file. In Node.js `init()` does nothing, so code
for both sides can always call it. A Content-Security-Policy needs `'wasm-unsafe-eval'` in
`script-src`.

On edge runtimes such as Cloudflare Workers, pass the compiled module:
`import wasm from '@schroeer-haren/dsv/dsv.wasm'`, then `await init(wasm)`. The
[browser guide](https://github.com/schroeer-haren/dsv/blob/v2/docs/browser.md) (in German) covers
React, web workers, tests with jsdom and Electron.

## More

| Task                                             | Function                           |
| ------------------------------------------------ | ---------------------------------- |
| From DSV7 to DSV8, with every place that changes | `convert(liste, { version: 8 })`   |
| The results of one club                          | `fuerVerein(liste, '1234')?.liste` |
| Name and text from a `.DSV8z`                    | `unpack(file)`                     |
| Whether a year of birth belongs to an age group  | `umfasst(klasse, 2012)`            |
| Translate a code from the file                   | `Technik.fromCode('F', 8)`         |
| Change one field and keep every other character  | `DsvDocument.parse(file).setField` |

## Requirements

- Node.js 22.12 or later, as ESM or CommonJS, also in workers; or a current browser.
- For Node.js: Windows, macOS or Linux (glibc 2.28 or later, or musl as in Alpine), x64 or ARM64. The package
  contains all eight files; installing downloads and compiles nothing.
- On other systems the import throws `unsupported-platform` in Node.js. There, use
  `@schroeer-haren/dsv/web`: the same API after one `await init()`.

On the server, **Next.js** needs one line in `next.config.ts`:

```ts no-run
export default { serverExternalPackages: ['@schroeer-haren/dsv'] };
```

## Limits

Files over 16 MiB are refused, for a packed file its content counts; `maxBytes` changes that. The
name from a packed file (`name`) comes from outside: never use it unchecked as HTML or a file name.

Only `DsvDocument` reads DSV6. Entry fees are read and written, not calculated. No real files
exist yet for DSV8 and for the results of a single club; there the package relies on the standard
alone.

## License

MIT. `THIRD-PARTY-LICENSES` holds the licenses of the libraries built in.
