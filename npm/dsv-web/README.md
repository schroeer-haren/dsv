# @schroeer-haren/dsv-web

Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands (DSV7 und DSV8) im Browser.
Die Datei verlässt dabei das Gerät nicht. Gleiche Schnittstelle, gleiche Typen und gleiche
Ergebnisse wie `@schroeer-haren/dsv` für Node.js; dazu kommt allein `init()`.

Stand: Vorversion. Gelesen und geschrieben werden bisher die beiden Ergebnislisten.

## Datei auswählen, Ergebnisse anzeigen

```bash
npm install @schroeer-haren/dsv-web
```

```tsx
'use client'; // nur für Next.js

import { init, isDsvError, read, Zeit, type Ergebnisliste } from '@schroeer-haren/dsv-web';
import { useState } from 'react';

export function Ergebnisse() {
  const [liste, setListe] = useState<Ergebnisliste>();
  const [fehler, setFehler] = useState<string>();

  async function oeffne(datei: File) {
    try {
      await init(); // lädt beim ersten Mal, danach sofort fertig
      const inhalt = await datei.arrayBuffer();
      setListe(read(inhalt, { expect: 'Ergebnisliste', language: 'de' }).liste);
    } catch (error) {
      if (!isDsvError(error)) throw error;
      setFehler(error.message);
    }
  }

  return (
    <>
      <input type="file" onChange={(e) => e.target.files?.[0] && void oeffne(e.target.files[0])} />
      {fehler && <p role="alert">{fehler}</p>}
      <ul>
        {liste?.personen.map(({ id, name, starts }) => (
          <li key={id}>
            {name}: {starts.map((s) => (s.endzeit ? Zeit.format(s.endzeit) : '–')).join(', ')}
          </li>
        ))}
      </ul>
    </>
  );
}
```

Weder Vite noch Next.js brauchen dafür eine Einstellung, und der Server keine besonderen
Kopfzeilen (COOP, COEP). Vollständige Beispiele für beide stehen in
[`examples/`](https://github.com/schroeer-haren/dsv/tree/main/examples).

## Laden

`init()` lädt etwa 250 KB (gzip) nach, einmal je Seite. Ein Aufruf davor wirft `not-initialized`;
nur Werttypen, Klartexte und Helfer wie `Zeit.format` brauchen es nicht. Jeder Aufruf gibt dasselbe
Promise zurück. Wer es früh anstößt, etwa beim Öffnen des Dialogs, lässt niemanden warten; in React
geht auch `use(init())` innerhalb von `<Suspense>`.

**Selbst ausliefern.** `dsv.wasm` liegt dem Paket bei. So lässt sie sich getrennt zwischenspeichern
und mit Brotli übertragen, das kleiner ist:

```ts
import wasm from '@schroeer-haren/dsv-web/dsv.wasm?url'; // Vite

await init(wasm);
```

`init` nimmt eine Adresse, eine Antwort von `fetch` oder den Inhalt. Die Datei muss zur Version des
Pakets gehören; sonst scheitert `init()` und nennt beide Versionen.

**Content-Security-Policy.** Der Browser verlangt für jedes WebAssembly `'wasm-unsafe-eval'` in
`script-src`. Mehr ist nicht nötig, `'unsafe-eval'` auch nicht:

```
script-src 'self' 'wasm-unsafe-eval'
```

**Fehler** sind immer ein `DsvError`:

| `code`            | Bedeutung                                                                                     |
| ----------------- | --------------------------------------------------------------------------------------------- |
| `not-initialized` | `init()` fehlt oder ist noch nicht fertig                                                     |
| `wasm-blocked`    | die Content-Security-Policy oder der Browser verbietet WebAssembly                            |
| `load-failed`     | eine Datei fehlt, passt nicht oder das Netz ist weg; ein neuer Aufruf versucht es noch einmal |
| `internal`        | der Aufruf ist abgebrochen, etwa weil der Speicher nicht reicht; weitere gehen wieder         |

Manche Browser merken sich ein Skript, dessen Laden gescheitert ist. Bleibt `load-failed` bestehen,
hilft Neuladen der Seite.

## In einem Web Worker

`read` und `write` rechnen im selben Thread. Bei üblichen Dateien sind das Millisekunden; bei
sehr großen oder vielen auf einmal hält ein Worker die Seite flüssig. Das Paket läuft dort
unverändert, und Modelle sind einfache Objekte, die `postMessage` verschickt:

```ts
// dsv.worker.ts
import { init, isDsvError, read } from '@schroeer-haren/dsv-web';

self.onmessage = async ({ data }: MessageEvent<File>) => {
  try {
    await init();
    self.postMessage({ liste: read(await data.arrayBuffer(), { language: 'de' }).liste });
  } catch (error) {
    // Beim Verschicken verliert ein Fehler seinen `code`.
    self.postMessage({ code: isDsvError(error) ? error.code : 'internal' });
  }
};
```

```ts
const worker = new Worker(new URL('./dsv.worker.ts', import.meta.url), { type: 'module' });
worker.onmessage = ({ data }) => console.log(data);
worker.postMessage(datei);
```

Vite braucht dafür `worker: { format: 'es' }` in seiner Konfiguration.

## Voraussetzungen

Aktuelle Fassungen von Chrome, Edge, Firefox und Safari. Geprüft wird in Chromium, Firefox und
WebKit. Der Import ist beim Rendern auf dem Server unschädlich; `init()` gehört in den Browser.
