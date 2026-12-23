# Von 1.x zu 2.0

Version 2 liest und schreibt dieselben Dateien, hat aber eine neue Schnittstelle. Aus zwölf
Funktionen je Schritt und Listenart werden drei für alle: `read`, `check` und `write`. Die
Beispiele unten laufen in der Prüfung mit, die alten gegen 1.2.0.

```bash
npm install @schroeer-haren/dsv
```

Wer noch bei 1.x bleibt, installiert `@schroeer-haren/dsv@1`. Diese Reihe bekommt nur noch Fehler- und
Sicherheitskorrekturen, sechs Monate lang nach 2.0.0.

## In Kürze

| 1.x                                                       | 2.0                                                                             |
| --------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `parse…` und `project…` je Listenart                      | `read(datei, { expect })`                                                       |
| `document`, `graph`                                       | ein Modell: `liste`                                                             |
| `ok`                                                      | `hasErrors` (umgekehrt), dazu `complete`                                        |
| Stufe `fatal`                                             | `DsvError`                                                                      |
| `write…(records)`                                         | `write(liste, { version }).text`                                                |
| `buildVereinsmeldeliste`                                  | `neueMeldung` und `write`                                                       |
| `buildDsvFileName`                                        | `write(…).name`                                                                 |
| `checkVereinsmeldeliste`                                  | `check(liste, { version })`, für jede Listenart                                 |
| `packDsv8z`, `unpackDsv8z`                                | `write(…).pack()`, `unpack(datei)`; `read` entpackt selbst                      |
| `parseDsv`, `writeDsv`                                    | `DsvDocument.parse(datei)`, `document.text`                                     |
| `write…PreservingDefects`                                 | `DsvDocument` mit `setFields`                                                   |
| `parseDsvOrThrow`                                         | entfällt: `read` und `DsvDocument.parse` werfen bei Unbrauchbarem               |
| `DsvParseError`, `DsvWriteError`, `DsvZipError`           | `DsvError`, zu erkennen mit `isDsvError(error)`                                 |
| `wettkampfByKey`, `personById` und weitere Verzeichnisse  | `index(liste)`                                                                  |
| `decodeZeit`, `encodeZeit`                                | `Zeit.parse`, `Zeit.format`                                                     |
| `decodeDatum`, `encodeDatum`, `decodeUhrzeit`, …          | entfallen: Datum und Uhrzeit sind Text, `'2027-01-10'` und `'09:00'`            |
| `maximalJgAk` leer: „wie das Minimum“                     | **`bis` fehlt: „und jünger“**, siehe [Achtung](#achtung-klasse-ohne-obergrenze) |
| `isZeroZeit`                                              | entfällt: Eine fehlende Zeit ist `undefined`                                    |
| `VeranstaltungV7`, `WettkampfV8` und weitere Elementtypen | entfallen; Felder einer Zeile liest `element.field('…')`                        |

## Voraussetzungen

- **Node.js ab 22.12** statt 18.
- Das Paket enthält je eine fertige Datei für Windows, macOS und Linux (glibc ab 2.28 und musl),
  jeweils x64 und ARM64. Auf anderen Systemen wirft in Node.js schon der Import
  `unsupported-platform`; dort läuft `@schroeer-haren/dsv/web`.
- **Im Browser** bleibt der Import gleich, dazu kommt einmal `await init()`. Edge-Umgebungen, Tests
  mit jsdom und Electron beschreibt [Im Browser](browser.md).
- **Next.js** braucht `serverExternalPackages: ['@schroeer-haren/dsv']`.
- Der Einstieg `@schroeer-haren/dsv/zip` entfällt.

## Ausschreibung lesen

**Vorher (1.x)**

```ts
import { readFile } from 'node:fs/promises';
import {
  parseWettkampfdefinitionsliste,
  projectWettkampfdefinitionsliste,
} from '@schroeer-haren/dsv';

const text = await readFile('ausschreibung.dsv8', 'utf8');
const { document } = parseWettkampfdefinitionsliste(text);
const { graph } = projectWettkampfdefinitionsliste(document);

graph.meldeschluss?.datum; // → { day: 3, month: 1, year: 2027 }

const wettkampf = graph.wettkampfByKey.get('1:V');
wettkampf?.einzelstrecke; // → 100
wettkampf?.technik; // → 'F'
wettkampf?.wertungen[0]?.mindestJgAk; // → '2012'
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { index, read, Technik, umfasst } from '@schroeer-haren/dsv';

const datei = await readFile('ausschreibung.dsv8');
const { liste } = read(datei, { expect: 'Wettkampfdefinitionsliste' });

liste.meldeschluss?.datum; // → '2027-01-03'

const wettkampf = index(liste).wettkampf({ nummer: 1, art: 'vorlauf' });
wettkampf?.strecke.meter; // → 100
wettkampf?.technik; // → 'freistil'
wettkampf && Technik.label(wettkampf.technik); // → 'Freistil'
wettkampf?.wertungen[0]?.klasse; // → { typ: 'jahrgang', von: 2012, bis: 2013 }
wettkampf?.wertungen.map(({ klasse }) => umfasst(klasse, 2012)); // → [true, true, undefined]
```

## Protokoll lesen

1.x ordnete die Starts nach Wettkämpfen. In 2.0 stehen sie bei ihrer Person, und `index` findet
sie nach Wettkampf.

**Vorher (1.x)**

```ts
import { readFile } from 'node:fs/promises';
import {
  encodeZeit,
  parseWettkampfergebnisliste,
  projectWettkampfergebnisliste,
} from '@schroeer-haren/dsv';

const text = await readFile('protokoll.dsv8', 'utf8');
const { document } = parseWettkampfergebnisliste(text);
const { graph } = projectWettkampfergebnisliste(document);

const start = graph.wettkampfByKey.get('1:E')?.starts[0];
start?.name; // → 'Muster, Alex'
start && encodeZeit(start.endzeit ?? 0); // → '00:01:04,00'
start?.platzierungen[0]?.platz; // → 1
start?.zwischenzeiten[0]?.distanz; // → 50
graph.staffelByKey.get('9020:1:E')?.verein; // → 'Auslandsverein'
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { index, read, Zeit } from '@schroeer-haren/dsv';

const datei = await readFile('protokoll.dsv8');
const { liste } = read(datei, { expect: 'Ergebnisliste' });

const nachschlag = index(liste);
const wettkampf = { nummer: 1, art: 'entscheidung' } as const;
const [eintrag] = nachschlag.starts(wettkampf);
eintrag?.person.name; // → 'Muster, Alex'
eintrag?.start.endzeit && Zeit.format(eintrag.start.endzeit); // → '1:04,00'
eintrag?.start.platzierungen; // → [{ wertung: 1, platz: 1 }]
eintrag?.start.zwischenzeiten[0]?.meter; // → 50
nachschlag.staffeln(wettkampf)[0]?.staffel.verein.name; // → 'Auslandsverein'
```

Wer Bestzeiten sammelt, fragt `gueltigeZeit(start)`: Die Funktion gibt nur Zeiten zurück, die
zählen. In 1.x musste man dafür den Grund der Nichtwertung selbst prüfen.

## Vereinsergebnisliste lesen

Beide Ergebnislisten haben dasselbe Modell. `liste.listenart` sagt, welche es ist; der Code
darunter ist derselbe.

**Vorher (1.x)**

```ts
import { readFile } from 'node:fs/promises';
import { parseVereinsergebnisliste, projectVereinsergebnisliste } from '@schroeer-haren/dsv';

const text = await readFile('vereinsergebnis.dsv8', 'utf8');
const { document } = parseVereinsergebnisliste(text);
const { graph } = projectVereinsergebnisliste(document);

graph.verein?.bezeichnung; // → 'SV Musterstadt'
const start = graph.personById.get(1)?.starts[1];
start?.platzierungen[0]?.platz; // → 0
start?.platzierungen[0]?.grundDerNichtwertung; // → 'DS'
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { gueltigeZeit, index, read } from '@schroeer-haren/dsv';

const datei = await readFile('vereinsergebnis.dsv8');
const { liste } = read(datei, { expect: 'Ergebnisliste' });

liste.listenart; // → 'Vereinsergebnisliste'
liste.vereine[0]?.name; // → 'SV Musterstadt'
const start = index(liste).person(1)?.starts[1];
start?.platzierungen; // → [{ wertung: 2 }]
start?.nichtwertung; // → 'disqualifikation'
start && gueltigeZeit(start); // → undefined
```

## Meldung schreiben

Mit `neueMeldung` kommen Veranstaltung, Abschnitte und Wettkämpfe aus der Ausschreibung; von Hand
abzuschreiben ist nichts mehr.

**Vorher (1.x)**

```ts
import { buildDsvFileName, buildVereinsmeldeliste } from '@schroeer-haren/dsv';

const text = buildVereinsmeldeliste(
  {
    erzeuger: { software: 'Beispiel', version: '1.0', kontakt: 'info@example.org' },
    veranstaltung: {
      bezeichnung: 'Synthetischer Wettkampf',
      ort: 'Haren',
      bahnlaenge: '25',
      zeitmessung: 'HANDZEIT',
    },
    abschnitte: [{ nummer: 1, datum: { day: 10, month: 1, year: 2027 }, anfangszeit: 540 }],
    wettkaempfe: [
      {
        nummer: 1,
        art: 'V',
        abschnittsnr: 1,
        anzahlStarter: 1,
        einzelstrecke: 100,
        technik: 'F',
        ausuebung: 'GL',
        geschlecht: 'W',
      },
    ],
    verein: {
      bezeichnung: 'SV Haren',
      kennzahl: 1234,
      landesschwimmverband: 9,
      nationenkuerzel: 'GER',
    },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
    personen: [
      {
        veranstaltungsId: 1,
        name: 'Schmidt, Lea',
        dsvId: 123456,
        geschlecht: 'W',
        jahrgang: 2012,
        starts: [{ wettkampfnr: 1, meldezeit: 7210 }],
      },
    ],
  },
  { version: 8 },
);
text.includes('STARTPN:1;1;00:01:12,10;'); // → true

const name = buildDsvFileName({
  listenart: 'Vereinsmeldeliste',
  version: 8,
  letzterAbschnitt: { day: 10, month: 1, year: 2027 },
  ort: 'Haren',
  verein: 'SV Haren',
});
name; // → '2027-01-10-Haren-SVHaren-Me.DSV8'
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { neueMeldung, read, write, Zeit } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

const datei = write(
  {
    ...neueMeldung(ausschreibung, {
      erzeuger: { software: 'Beispiel', version: '1.0', kontakt: 'info@example.org' },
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
  },
  { version: 8 },
);

datei.text.includes('STARTPN:1;1;00:01:12,10;'); // → true
datei.name; // → '2027-01-10-Haren-SVHaren-Me.DSV8'
datei.pack().name; // → '2027-01-10-Haren-SVHaren-Me.DSV8z'
```

### Achtung: Klasse ohne Obergrenze

**Fehlt bei einer Klasse `bis`, heißt das jetzt „und jünger“.** In 1.x hieß ein leeres oder fehlendes
`maximalJgAk` „wie das Minimum“. Wer nur den Namen des Felds ändert, meldet eine Staffel still in der
falschen Klasse. Für einen einzelnen Jahrgang oder eine einzelne Altersklasse stehen in 2.0 beide
Grenzen da:

| Gemeint                  | 1.x                                         | 2.0                                                 |
| ------------------------ | ------------------------------------------- | --------------------------------------------------- |
| nur Jahrgang 2012        | `{ mindestJgAk: '2012' }`                   | `{ typ: 'jahrgang', von: 2012, bis: 2012 }`         |
| Jahrgang 2012 und jünger | `{ mindestJgAk: '2012', maximalJgAk: '0' }` | `{ typ: 'jahrgang', von: 2012 }`                    |
| nur Masters 100+         | `{ mindestJgAk: '100+' }`                   | `{ typ: 'altersklasse', von: '100+', bis: '100+' }` |

**Vorher (1.x)**

```ts
import { buildVereinsmeldeliste } from '@schroeer-haren/dsv';

const text = buildVereinsmeldeliste(
  {
    erzeuger: { software: 'Beispiel', version: '1.0', kontakt: 'info@example.org' },
    veranstaltung: {
      bezeichnung: 'Synthetischer Wettkampf',
      ort: 'Haren',
      bahnlaenge: '25',
      zeitmessung: 'HANDZEIT',
    },
    abschnitte: [{ nummer: 1, datum: { day: 10, month: 1, year: 2027 }, anfangszeit: 540 }],
    wettkaempfe: [
      {
        nummer: 12,
        art: 'E',
        abschnittsnr: 1,
        anzahlStarter: 4,
        einzelstrecke: 50,
        technik: 'L',
        ausuebung: 'GL',
        geschlecht: 'W',
      },
    ],
    verein: {
      bezeichnung: 'SV Haren',
      kennzahl: 1234,
      landesschwimmverband: 9,
      nationenkuerzel: 'GER',
    },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
    staffeln: [
      {
        veranstaltungsId: 1,
        nummerDerMannschaft: 1,
        wertungsklasseTyp: 'JG',
        mindestJgAk: '2012', // ohne maximalJgAk: nur dieser Jahrgang
        starts: [{ wettkampfnr: 12 }],
      },
    ],
  },
  { version: 8 },
);
text.includes('STMELDUNG:1;1;JG;2012;;'); // → true
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { neueMeldung, read, write } from '@schroeer-haren/dsv';
import type { Wertungsklasse } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

const melden = (klasse: Wertungsklasse): string =>
  write(
    {
      ...neueMeldung(ausschreibung, {
        erzeuger: { software: 'Beispiel', version: '1.0', kontakt: 'info@example.org' },
        verein: { name: 'SV Haren', kennzahl: '1234', landesverband: 9, nation: 'GER' },
        ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
      }),
      staffeln: [{ id: 1, mannschaft: 1, klasse, starts: [{ wettkampf: 12 }] }],
    },
    { version: 8 },
  ).text;

// Richtig: nur Jahrgang 2012
melden({ typ: 'jahrgang', von: 2012, bis: 2012 }).includes('STMELDUNG:1;1;JG;2012;2012;'); // → true

// Falsch übertragen: Die Staffel startet in „2012 und jünger“
melden({ typ: 'jahrgang', von: 2012 }).includes('STMELDUNG:1;1;JG;2012;0;'); // → true
```

Aus den drei Feldern einer Datei baut `Wertungsklasse.fromFields('JG', '2012', '')` die richtige
Klasse, denn es kennt die Regel für das leere Feld.

## Befunde und Fehler

**Vorher (1.x)**

```ts
import { parseWettkampfergebnisliste } from '@schroeer-haren/dsv';

const { ok, diagnostics } = parseWettkampfergebnisliste('FORMAT:Wettkampfergebnisliste;6;');
ok; // → false
diagnostics.some(({ severity }) => severity === 'fatal'); // → true
```

**Nachher (2.0)**

```ts
import { isDsvError, read } from '@schroeer-haren/dsv';

let code = '';
try {
  read('FORMAT:Wettkampfergebnisliste;6;');
} catch (error) {
  if (!isDsvError(error)) throw error;
  code = error.code;
}
code; // → 'unsupported-version'
```

Spätere Fassungen können weitere Kennungen bringen, bei Fehlern wie bei Befunden. Ein `switch` über
`code` braucht deshalb immer ein `default`.

Eine Datei mit einzelnen Mängeln wirft weiterhin nicht. Was sich nicht lesen ließ, fehlt im Modell
und steht in `liste.losses`; `complete` ist dann `false`. `write` lehnt ein solches Modell ab,
damit eine Angabe nicht unbemerkt verschwindet.

## Gepackte Dateien

`read` und `DsvDocument.parse` nehmen eine `.DSV8z` wie jede andere Datei. Wer nur den Inhalt
braucht, nimmt `unpack`; eine ungepackte Datei kommt unverändert zurück, nur ohne Namen.

**Vorher (1.x)**

```ts
import { readFile } from 'node:fs/promises';
import { packDsv8z, unpackDsv8z } from '@schroeer-haren/dsv/zip';

const inhalt = await readFile('protokoll.dsv8', 'utf8');
const bytes = packDsv8z({ name: '2027-01-10-Haren-Pr.DSV8', text: inhalt });
const { name, text } = unpackDsv8z(bytes, { maxBytes: 1_000_000 });
name; // → '2027-01-10-Haren-Pr.DSV8'
text === inhalt; // → true
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { isDsvError, read, unpack, write } from '@schroeer-haren/dsv';

const { liste, version } = read(await readFile('protokoll.dsv8'));
const datei = write(liste, { version });
const { bytes } = datei.pack();

const { name, text } = unpack(bytes, { maxBytes: 1_000_000 });
name === datei.name; // → true
text === datei.text; // → true
read(bytes).name === datei.name; // → true

let code = '';
try {
  unpack(bytes.subarray(0, 100));
} catch (error) {
  if (!isDsvError(error)) throw error;
  code = error.code;
}
code; // → 'archive-damaged'
```

| `DsvZipError` in 1.x  | `DsvError` in 2.0                                         |
| --------------------- | --------------------------------------------------------- |
| `invalid-archive`     | `archive-damaged`                                         |
| `unsupported-archive` | `archive-encrypted` (Kennwort) oder `archive-unsupported` |
| `wrong-entry-count`   | `archive-file-count`                                      |
| `invalid-name`        | `archive-file-name`; beim Packen `not-packable`           |
| `too-large`           | `too-large`                                               |
| `invalid-content`     | `invalid-encoding`; beim Packen `not-packable`            |
| `invalid-option`      | `invalid-input`                                           |
| –                     | `archive-nested`: Im Archiv steckt noch ein Archiv.       |

`maxBytes` gilt jetzt auch für ungepackte Dateien; Vorgabe sind in beiden Fällen 16 MiB.

## Eine fremde Datei berichtigen

**Vorher (1.x)**

```ts
import { readFile } from 'node:fs/promises';
import { parseDsv, writeDsv } from '@schroeer-haren/dsv';

const text = await readFile('protokoll.dsv8', 'utf8');
const { document } = parseDsv(text);
document.listenart; // → 'Wettkampfergebnisliste'
writeDsv(document) === text; // → true
```

**Nachher (2.0)**

```ts
import { readFile } from 'node:fs/promises';
import { DsvDocument } from '@schroeer-haren/dsv';

const text = await readFile('protokoll.dsv8', 'utf8');
const document = DsvDocument.parse(text);
document.listenart; // → 'Wettkampfergebnisliste'
document.text === text; // → true

const line = document.elements().find(({ name }) => name === 'VERANSTALTUNG')?.line ?? 0;
document.setField(line, 'veranstaltungsort', 'Haren');
document
  .elements()
  .find((element) => element.line === line)
  ?.field('veranstaltungsort'); // → 'Haren'
```

## Andere Namen

Codes heißen wie ihre Bedeutung. Der Code der Datei bleibt über die Tabelle erreichbar:
`Technik.code('freistil')` ist `'F'`, `Technik.fromCode('F', 8)` ist `'freistil'`. Einen Code, den
die Norm nicht kennt, liest 2.0 als `'unbekannt:…'` und schreibt ihn unverändert zurück.

| 1.x                                               | 2.0                                                         |
| ------------------------------------------------- | ----------------------------------------------------------- |
| `bezeichnung` (Verein, Wertung)                   | `name`                                                      |
| `kennzahl: 1234`                                  | `kennzahl: '1234'`, als Text: `'0012'` behält seine Nullen  |
| `landesschwimmverband`                            | `landesverband`                                             |
| `nationenkuerzel`                                 | `nation`                                                    |
| `nationalitaeten`                                 | `nationen`                                                  |
| `veranstaltungsId`                                | `id`                                                        |
| `wettkampfnr`, `wettkampfart`                     | `wettkampf: { nummer, art }`; in der Meldung nur die Nummer |
| `abschnittsnr`                                    | `abschnitt`                                                 |
| `anzahlStarter`, `einzelstrecke`                  | `strecke: { starter, meter }`                               |
| `wertungsklasseTyp`, `mindestJgAk`, `maximalJgAk` | `klasse: { typ, von, bis }`                                 |
| `zuordnungBestenliste`                            | `bestenliste`                                               |
| `qualifikationAus`                                | `qualifikation`                                             |
| `relativeAngabe: 'J'`                             | `relativ: true`                                             |
| `grundDerNichtwertung`, je Platz                  | `nichtwertung`, einmal am Start                             |
| `disqualifikationsbemerkung`                      | `bemerkung`                                                 |
| `erhoehtesNachtraeglichesMeldegeld`               | `enm`                                                       |
| `startnummerDisqualifiziert`                      | `disqualifiziert`: Stelle in der Staffel oder `'staffel'`   |
| `reaktionen: [{ art: '-', zeit }]`                | `reaktion: { zeit, vorSignal: true }`                       |
| `distanz`                                         | `meter`                                                     |
| `startnummer` (Staffel)                           | `position`                                                  |
| `personen` (am Staffelstart)                      | `besetzung`                                                 |
| `nummerDerMannschaft: '1'`                        | `mannschaft: 1`                                             |

Leere Angaben sind `undefined`, nicht `''`, `null`, `0` oder `NaN`. Jahrgang, DSV-ID und
Altersklasse sind Zahlen statt Text.

## Gewollte Abweichungen

Ein Vergleich über alle echten und synthetischen Testdateien hält fest, dass 2.0 sonst dieselben
Werte und Befunde liefert wie 1.2.0.

### Lesen

- Bezüge zwischen Zeilen prüft schon `read`, nicht erst `project…`.
- DSV6, eine fehlende oder unbekannte Listenart und eine leere Datei sind ein `DsvError`, kein
  Befund `fatal`.
- Jahrgang, Altersklasse und Uhrzeit werden geprüft und umgewandelt. Was sich nicht umwandeln
  lässt, steht in `losses`.
- Nennt eine Datei unter einer Kennung zwei verschiedene Personen, bleiben es zwei. 1.x nahm die
  Angaben der ersten.
- Die Personen stehen wie in `personById` von 1.x in der Reihenfolge ihrer ersten Ergebniszeile, ihre
  Starts ebenso. Anders ist die Folge innerhalb eines Wettkampfs: `index(liste).starts(…)` und
  `staffeln(…)` gehen nach Personen und Staffeln, `wettkampf.starts` in 1.x nach den Zeilen der Datei.
  Das zeigt sich in fast jedem Protokoll. Wer nach Platz oder Zeit anzeigt, sortiert deshalb selbst.
- Wiederholt eine Datei eine Zwischenzeit wörtlich, steht sie einmal da. 1.x nannte jede
  Wiederholung; viele Programme schreiben sie je Wertung.
- Nennt eine Wertung kein Geschlecht, gilt das ihres Wettkampfs. 1.x gab `''` zurück.
- Vertauschte Jahrgänge einer Klasse stehen im Modell, wie die Datei sie nennt; `umfasst`,
  `Wertungsklasse.format` und `write` ordnen sie. `0` und `9999` heißen „offen“ und fehlen im Modell.
- Die offene Klasse heißt `{ typ: 'offen' }`, ob sie als `0;0` oder `0;9999` dasteht. `write` schreibt
  immer `JG;0;0`; 1.x behielt die Felder der Datei. Aus `AK;0;0` wird dabei `JG;0;0`, die Bedeutung
  bleibt gleich, und `read` weist mit `open-age-class` darauf hin.
- Eine Zeile, die auf nichts verweist, hat keinen Platz im Modell und steht in `losses`.

### Befunde

| 1.x                                      | 2.0                          |
| ---------------------------------------- | ---------------------------- |
| `invalid-enum-value`                     | `unknown-code`               |
| `invalid-enum-value` mit `data.specGap`  | `unlisted-code`              |
| `unknown-encoding-replacement-character` | `replacement-character`      |
| `missing-dateiende-element`              | `missing-element`            |
| `format-not-first-element`               | `element-order-violation`    |
| `unsupported-format-version`             | Fehler `unsupported-version` |
| `empty-input`                            | Fehler `empty`               |

`data` entfällt: `path`, `element`, `field`, `value` und `expected` stehen direkt am Befund; am
`DsvError` gibt es `line`, `value` und `expected`, etwa die gefundene Version.
`message` gibt es auf Deutsch mit `{ language: 'de' }`. Dazu kommen Befunde, die 1.x nicht kannte,
etwa `repeated-row` für wörtlich wiederholte Zeilen und `duplicate-entry` für eine doppelte
DSV-ID.

### Schreiben

- Das Zeilenende ist immer CRLF. Von den Kommentaren einer gelesenen Datei schreibt `write` nur den
  hinter einem Wettkampf (`kommentar`) mit, Leerzeilen gar nicht; wer alles behalten will, nimmt
  `DsvDocument`.
- Eine Angabe, die es in der gewünschten Version nicht gibt, ist ein Fehler. 1.x ließ sie bei
  Meldungen still weg.
- Hat eine Angabe die falsche Form, nennt der Fehler `invalid-input` alle solchen Stellen auf einmal.
  Verweise und doppelte Einträge prüft erst der nächste Aufruf; darauf weist `checks-skipped` hin.
- Alle vier Listen werden vor dem Schreiben auf Bezüge geprüft, nicht nur die Meldung.
- Von DSV7 zu DSV8 führt `convert`. Es nennt jede Stelle, an der sich die Bedeutung ändert oder
  etwas fehlt, und rät nichts.
