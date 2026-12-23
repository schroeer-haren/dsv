# @schroeer-haren/dsv-web

Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands (DSV7 und DSV8) im Browser.
Die Datei verlässt dabei das Gerät nicht. Gleiche Schnittstelle, gleiche Typen und gleiche
Ergebnisse wie `@schroeer-haren/dsv` für Node.js; dazu kommt allein `init()`.

Stand: Vorversion. Gelesen und geschrieben werden alle vier Listenarten.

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
    setFehler(undefined);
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

`init()` lädt etwa 267 KB (gzip) nach, einmal je Seite. Ein Aufruf davor wirft `not-initialized`;
nur Werttypen, Klartexte und Helfer wie `Zeit.format` brauchen es nicht. Jeder Aufruf gibt dasselbe
Promise zurück. Wer es früh anstößt, etwa beim Öffnen des Dialogs, lässt niemanden warten; in React
geht auch `use(init())` innerhalb von `<Suspense>`, mit einer Error Boundary für den Fehlerfall.

**Nach einem Fehler** bleibt es bei demselben gescheiterten Promise, damit nichts in einer Schleife
lädt. Einen neuen Versuch, etwa über einen Knopf „Noch einmal“, verlangt man ausdrücklich:

```ts
await init(undefined, { retry: true });
```

**Selbst ausliefern.** `dsv.wasm` liegt dem Paket bei. So lässt sie sich getrennt zwischenspeichern
und mit Brotli übertragen, das kleiner ist:

```ts
import wasm from '@schroeer-haren/dsv-web/dsv.wasm?url'; // Vite

await init(wasm);
```

In Next.js gehört eine Kopie nach `public/`, am besten bei jedem Bau, damit sie zur Version passt:

```json
"prebuild": "cp node_modules/@schroeer-haren/dsv-web/native/dsv_bg.wasm public/dsv.wasm"
```

```ts
await init('/dsv.wasm');
```

Die Quelle nennt nur der erste Aufruf; danach genügt überall `init()`. Eine zweite, andere Quelle
ist ein Fehler.

`init` nimmt eine Adresse, eine Antwort von `fetch` oder den Inhalt. Die Datei muss zur Version des
Pakets gehören; sonst scheitert `init()` und nennt beide Versionen.

**Content-Security-Policy.** Der Browser verlangt für jedes WebAssembly `'wasm-unsafe-eval'` in
`script-src`. Mehr ist nicht nötig, `'unsafe-eval'` auch nicht:

```
script-src 'self' 'wasm-unsafe-eval'
```

**Fehler** sind immer ein `DsvError`:

| `code`            | Bedeutung                                                                                      |
| ----------------- | ---------------------------------------------------------------------------------------------- |
| `not-initialized` | `init()` fehlt oder ist noch nicht fertig                                                      |
| `wasm-blocked`    | die Content-Security-Policy oder der Browser verbietet WebAssembly                             |
| `load-failed`     | eine Datei fehlt, passt nicht oder das Netz ist weg; `{ retry: true }` versucht es noch einmal |
| `internal`        | der Aufruf ist abgebrochen, etwa weil der Speicher nicht reicht; weitere gehen wieder          |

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
worker.onerror = () => console.error('Der Worker konnte nicht starten.');
worker.postMessage(datei);
```

Vite braucht dafür `worker: { format: 'es' }` in seiner Konfiguration.

## Voraussetzungen

Aktuelle Fassungen von Chrome, Edge, Firefox und Safari. Geprüft wird in Chromium, Firefox und
WebKit. Der Import ist beim Rendern auf dem Server unschädlich. `init()` lehnt dort ab, statt bei
jedem Rendern zu laden; mit dem Inhalt von `dsv.wasm` läuft das Paket auch in Node.js.

## Was ins Protokoll darf

`message`, `value` und `losses` können Text aus der Datei enthalten, auch Namen und DSV-IDs von
Kindern. Unbedenklich sind nur `code`, `path` und `line`:

```ts
catch (error) {
  if (!isDsvError(error)) throw error;
  console.error(error.code, error.line, error.diagnostics.map(({ code, path }) => [code, path]));
}
```

Der Name aus einer gepackten Datei (`name`) kommt von außen: nie ungeprüft als HTML ausgeben oder als
Dateiname verwenden. Dateien über 16 MiB lehnt das Paket ab; `maxBytes` ändert die Grenze.
