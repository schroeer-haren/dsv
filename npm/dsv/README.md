# @schroeer-haren/dsv

_[English](https://github.com/schroeer-haren/dsv/blob/v2/npm/dsv/README.en.md)_

Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands: **DSV7** und **DSV8**, alle
vier Listenarten, auch gepackt als `.DSV8z`. Ein Paket für Node.js und den Browser.

> **Vorversion von 2.0.** Die Schnittstelle kann sich bis 2.0.0 noch ändern. Stabil ist
> [1.x](https://github.com/schroeer-haren/dsv/tree/main), das `npm install @schroeer-haren/dsv`
> weiterhin holt. Was sich ändert, steht in der
> [Anleitung zum Umstieg](https://github.com/schroeer-haren/dsv/blob/v2/docs/migration-2.md).

```bash
npm install @schroeer-haren/dsv@next
```

## Ergebnisse lesen

```ts
import { readFile } from 'node:fs/promises';
import { gueltigeZeit, index, read, Technik, Zeit } from '@schroeer-haren/dsv';

const { liste } = read(await readFile('protokoll.dsv8'), { expect: 'Ergebnisliste' });
const nachschlag = index(liste);

const zeilen: string[] = [];
for (const person of liste.personen) {
  for (const start of person.starts) {
    const wettkampf = nachschlag.wettkampf(start.wettkampf);
    const zeit = gueltigeZeit(start); // ohne disqualifizierte und abgebrochene
    if (!wettkampf || zeit === undefined) continue;

    const strecke = `${wettkampf.strecke.meter} m ${Technik.label(wettkampf.technik)}`;
    zeilen.push(`${person.name}: ${strecke} in ${Zeit.format(zeit)}`);
  }
}
zeilen; // → ['Muster, Alex: 100 m Lagen in 1:04,00']
```

`expect` legt die Listenart fest, und TypeScript kennt danach jedes Feld. Beide Ergebnislisten, die
des Wettkampfs und die eines Vereins, haben dasselbe Modell. Ohne `expect` unterscheidet
`liste.listenart` die vier Arten.

## Einen Verein melden

`neueMeldung` übernimmt Veranstaltung, Abschnitte und Wettkämpfe aus der Ausschreibung. `write`
prüft die Meldung, bevor sie entsteht:

```ts
import { readFile } from 'node:fs/promises';
import { neueMeldung, read, write, Zeit } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

const meldung = {
  ...neueMeldung(ausschreibung, {
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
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

const datei = write(meldung, { version: 8 });
datei.name; // → '2027-01-10-Haren-SVHaren-Me.DSV8'
datei.text.split('\r\n').length; // → 14

const { name, bytes } = datei.pack(); // als .DSV8z, die kein Programm mehr verändert
name; // → '2027-01-10-Haren-SVHaren-Me.DSV8z'
bytes.length > 0; // → true
```

Felder, die leer sind, darf man weglassen; `null` und `undefined` gelten als „keine Angabe“.

## Befunde

Echte Dateien weichen oft von der Norm ab. `read` liefert deshalb das Modell **und** alles, was
auffiel:

```ts
import { readFile } from 'node:fs/promises';
import { isDsvError, read, write } from '@schroeer-haren/dsv';

const text = await readFile('protokoll.dsv8', 'utf8');
const mitTippfehler = text.replace('00:01:04,00', '00:01:O4,00');
const { liste, diagnostics, complete } = read(mitTippfehler, { language: 'de' });

const [befund] = diagnostics.filter(({ severity }) => severity === 'error');
befund?.code; // → 'invalid-value'
befund?.line; // → 16
befund?.path; // → 'personen[0].starts[0].endzeit'

complete; // → false
liste.losses.length; // → 1

let code = '';
try {
  write(liste, { version: 8 });
} catch (error) {
  if (!isDsvError(error)) throw error;
  code = error.diagnostics[0]?.code ?? '';
}
code; // → 'data-lost'
```

- **`diagnostics`**: Befunde mit stabilem `code`, Schwere, Zeile, Stelle im Modell und einem Satz
  auf Deutsch oder Englisch.
- **`complete`**: ob alles aus der Datei im Modell steht. Was fehlt, steht in `liste.losses`, und
  `write` lehnt ein solches Modell ab, statt die Angabe still zu verlieren.
- **`DsvError`** wirft `read` nur, wenn es nichts zu lesen gibt oder die Listenart nicht passt. Sein
  `code` nennt den Grund: `not-dsv`, `unsupported-version`, `too-large`, bei gepackten Dateien
  `archive-damaged`, `archive-encrypted` (Kennwort), `archive-file-count`, `archive-file-name`,
  `archive-nested` oder `archive-unsupported`. `line`, `value` und `expected` nennen Einzelheiten.

**Für Protokolle** unbedenklich sind nur `code`, `path` und `line`. `message`, `value` und `losses`
können Text aus der Datei enthalten, auch Namen und DSV-IDs von Kindern.

Neue Fassungen können weitere Kennungen bringen, bei Befunden wie bei Fehlern. Ein `switch` über
`code` braucht deshalb immer ein `default`.

`check(liste, { version })` nennt dieselben Befunde wie `write`, ohne zu schreiben.

## Im Browser

Derselbe Import, dieselben Funktionen; dazu kommt einmal `await init()`, das etwa 270 KB nachlädt:

```ts
import { init, read } from '@schroeer-haren/dsv';

export async function lies(datei: File) {
  await init(); // lädt beim ersten Mal, danach sofort fertig
  return read(await datei.arrayBuffer(), { language: 'de' });
}
```

Ein Bundler nimmt nur das WebAssembly mit, keine native Datei. In Node.js bewirkt `init()` nichts;
Code für beide Seiten ruft es einfach immer auf. Eine Content-Security-Policy braucht
`'wasm-unsafe-eval'` in `script-src`.

[Im Browser](https://github.com/schroeer-haren/dsv/blob/v2/docs/browser.md) beschreibt React, Web
Worker, das eigene Ausliefern von `dsv.wasm`, Edge-Umgebungen, Tests mit jsdom und Electron.

## Weitere Aufgaben

| Aufgabe                                                      | Funktion                            |
| ------------------------------------------------------------ | ----------------------------------- |
| Von DSV7 zu DSV8, mit jeder Stelle, an der sich etwas ändert | `convert(liste, { version: 8 })`    |
| Die Ergebnisse eines Vereins aus dem Protokoll               | `fuerVerein(liste, '1234')?.liste`  |
| Ob ein Jahrgang in eine Wertung fällt                        | `umfasst(klasse, 2012)`             |
| Name und Text aus einer `.DSV8z` holen                       | `unpack(datei)`                     |
| Einen Code der Datei übersetzen                              | `Technik.fromCode('F', 8)`          |
| Ein Feld ändern, ohne den Rest der Datei anzufassen          | `DsvDocument.parse(datei).setField` |

`DsvDocument` liest jede Zeile, auch die einer kaputten Datei oder von DSV6, und gibt sie Zeichen
für Zeichen zurück.

Jedes Feld ist im Editor beschrieben. Die Elemente der Norm stehen in der
[Referenz](https://github.com/schroeer-haren/dsv/tree/v2/docs/format).

## Voraussetzungen

- Node.js ab 22.12, als ESM oder CommonJS, auch in Workern; oder ein aktueller Browser.
- Für Node.js: Windows, macOS oder Linux (glibc ab 2.28, dazu musl wie in Alpine), x64 oder ARM64. Alle acht
  Dateien liegen im Paket; bei der Installation wird nichts geladen und nichts übersetzt.
- Auf anderen Systemen wirft der Import in Node.js `unsupported-platform`. Dort läuft
  `@schroeer-haren/dsv/web` mit derselben Schnittstelle, nach einmal `await init()`.

**Next.js** lässt das Paket auf dem Server mit einer Zeile in `next.config.ts` ungebündelt:

```ts no-run
export default { serverExternalPackages: ['@schroeer-haren/dsv'] };
```

## Grenzen

Dateien über 16 MiB lehnt das Paket ab, bei einer gepackten zählt der Inhalt; `maxBytes` ändert das.
Der Name aus einer gepackten Datei (`name`) kommt von außen: nie ungeprüft als HTML ausgeben oder als
Dateiname verwenden.

DSV6 liest nur `DsvDocument`. Meldegelder werden gelesen und geschrieben, aber nicht ausgerechnet.
Für DSV8 und für Vereinsergebnislisten gibt es bisher keine echten Dateien zum Prüfen; dort stützt
sich das Paket allein auf die Norm.

## Lizenz

MIT. Die Lizenzen der eingebauten Bibliotheken stehen in `THIRD-PARTY-LICENSES`.
