# Messungen und Proben

Was sich nur im fertigen Paket oder in fremder Umgebung zeigt. `messen.yml` führt alles aus,
von Hand oder vor einem Release; lokal braucht das niemand.

| Datei         | Frage                                                                                 |
| ------------- | ------------------------------------------------------------------------------------- |
| `bench.mjs`   | Wie lange dauern Lesen und Schreiben gegenüber 1.2.0?                                 |
| `browser.mjs` | Liest das WebAssembly in Chromium dasselbe wie die native Fassung?                    |
| `laden/`      | Lädt das gepackte Paket auf jedem der acht Systeme und liefert es überall dasselbe?   |
| `next/`       | Lädt das Paket in Next.js 16 mit Node.js 26 im Container `node:26-slim`?              |
| `umgebungen/` | Welche Fassung bekommen Jest, Vitest, Electron und Cloudflare Workers, und läuft sie? |

`laden/`, `next/` und `umgebungen/` führt `pakete.yml` aus, auch vor jedem Release und wöchentlich. Die Größe
des Pakets misst der Workflow selbst.
