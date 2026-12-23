# Im Browser

`@schroeer-haren/dsv` liest, prüft und schreibt DSV-Dateien auch im Browser; die Datei verlässt dabei
das Gerät nicht. Der Import ist derselbe wie in Node.js, Typen und Ergebnisse auch. Welche Fassung
ein Programm bekommt, entscheidet der Bundler von selbst: im Browser WebAssembly, auf dem Server eine
native Datei. Zu beachten ist allein `await init()` vor dem ersten Aufruf.

## Datei auswählen, Ergebnisse anzeigen

```tsx
'use client'; // nur für Next.js

import { init, isDsvError, read, Zeit, type Ergebnisliste } from '@schroeer-haren/dsv';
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

Vite und webpack brauchen dafür keine Einstellung, Next.js [eine Zeile](#nextjs), und kein Server
besondere Kopfzeilen (COOP, COEP). Vollständige Beispiele stehen in [`examples/`](../examples).

## Laden

`init()` lädt etwa 267 KB (gzip) nach, einmal je Seite. Ein Aufruf davor wirft `not-initialized`
und sagt, was fehlt;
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
import wasm from '@schroeer-haren/dsv/dsv.wasm?url'; // Vite

await init(wasm);
```

In Next.js gehört eine Kopie nach `public/`, am besten bei jedem Bau, damit sie zur Version passt:

```json
"prebuild": "cp node_modules/@schroeer-haren/dsv/web/dsv.wasm public/dsv.wasm"
```

```ts
await init('/dsv.wasm');
```

Die Quelle nennt nur der erste Aufruf; danach genügt überall `init()`. Eine zweite, andere Quelle
ist ein Fehler.

`init` nimmt eine Adresse, eine Antwort von `fetch`, den Inhalt oder ein `WebAssembly.Module`. Die Datei muss zur Version des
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
import { init, isDsvError, read } from '@schroeer-haren/dsv';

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

## Welche Umgebung welche Fassung bekommt

| Umgebung                                        | Fassung                     | Zu tun                                                                                 |
| ----------------------------------------------- | --------------------------- | -------------------------------------------------------------------------------------- |
| Browser, gebündelt mit Vite, webpack, Turbopack | WebAssembly                 | `await init()`                                                                         |
| Node.js, auch in Workern                        | nativ                       | nichts                                                                                 |
| Next.js                                         | je Seite eigene             | [eine Zeile](#nextjs), dazu `await init()`                                             |
| Cloudflare Workers                              | WebAssembly                 | [Modul übergeben](#edge-umgebungen)                                                    |
| Next.js, Route mit `runtime = 'edge'`           | WebAssembly                 | [Modul übergeben](#edge-umgebungen)                                                    |
| Jest mit jsdom                                  | nativ                       | nichts                                                                                 |
| Vitest                                          | siehe unten                 | `await init()`                                                                         |
| Electron, Hauptprozess                          | nativ                       | `.node`-Dateien außerhalb des `asar`-Archivs ablegen                                   |
| Electron, Fenster mit `nodeIntegration`         | nativ                       | nichts                                                                                 |
| Electron, gewöhnliches Fenster                  | WebAssembly                 | wie im Browser                                                                         |
| Node.js auf einem System ohne native Datei      | keine                       | [`/web` importieren](#überall-mit-webassembly)                                         |
| Rollup ohne `browser: true`                     | nativ, scheitert im Browser | [`/web` importieren](#überall-mit-webassembly)                                         |
| Metro (React Native)                            | ungeprüft                   | [`/web` importieren](#überall-mit-webassembly)                                         |
| Fastly, Netlify Edge, Deno Deploy               | ungeprüft                   | [`/web` importieren](#überall-mit-webassembly) und [Modul übergeben](#edge-umgebungen) |

`init()` gibt es überall. Wo die native Fassung läuft, ist es sofort fertig und bewirkt nichts. Wer
nicht weiß, wo sein Code läuft, ruft es deshalb immer auf. In Tests gilt das auch: Vitest nimmt je
nach Umgebung und Einstellung die eine oder die andere Fassung.

Geprüft wird in Chromium, Firefox und WebKit, mit Vite und Next.js, in Jest, Vitest mit jsdom und
happy-dom, Electron (Hauptprozess und Fenster mit `nodeIntegration`), Cloudflare Workers und Edge-Routen von
Next.js. Was in der Tabelle „ungeprüft“ heißt, sollte so gehen, ist aber nie gelaufen.

### Next.js

Auf dem Server rechnet das Paket nativ, auch wenn es dort eine Komponente mit `'use client'` vorab
darstellt. Diese Datei kann Next.js nicht einbündeln; ohne die Zeile scheitert `next build`:

```ts
// next.config.ts
export default { serverExternalPackages: ['@schroeer-haren/dsv'] };
```

Wer das Paket nur im Browser braucht, importiert stattdessen `@schroeer-haren/dsv/web` und lässt die
Einstellung weg. Den Aufruf von `init()` stellt man in einen Ereignis-Handler, in `useEffect` oder in
`use(init())`; sonst hält er das Darstellen auf dem Server auf.

### Edge-Umgebungen

Sie verbieten, WebAssembly erst zur Laufzeit zu übersetzen. Das fertige Modul liefert der Import, in
**Cloudflare Workers** unmittelbar aus dem Paket:

```ts
import { init, read } from '@schroeer-haren/dsv';
import wasm from '@schroeer-haren/dsv/dsv.wasm';

await init(wasm);
```

In **Next.js** muss die Datei im Projekt liegen und der Import auf `?module` enden. Am besten kopiert
man sie nach jeder Installation; dann passt sie zur Version und ist auch für `next dev` da:

```json
"postinstall": "cp node_modules/@schroeer-haren/dsv/web/dsv.wasm app/edge/dsv.wasm"
```

```ts
import { init, read } from '@schroeer-haren/dsv';
import wasm from './dsv.wasm?module';

export const runtime = 'edge';

export async function POST(request: Request) {
  await init(wasm);
  const { liste } = read(await request.arrayBuffer());
  return Response.json(liste);
}
```

Ohne das Modul scheitert `init()` mit `wasm-blocked` und verweist hierher.

### Überall mit WebAssembly

`@schroeer-haren/dsv/web` ist immer die Fassung mit WebAssembly, auch in Node.js, etwa auf FreeBSD.
Sie braucht einmal `await init()`; die Datei liegt bei, eine Quelle ist nicht nötig. Beide Fassungen
im selben Programm vertragen sich, laden aber getrennt.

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
