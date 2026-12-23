# Messungen und Proben

Was sich nur im fertigen Paket oder in fremder Umgebung zeigt. `messen.yml` führt alles aus,
von Hand oder vor einem Release; lokal braucht das niemand.

| Datei         | Frage                                                                               |
| ------------- | ----------------------------------------------------------------------------------- |
| `bench.mjs`   | Wie lange dauern Lesen und Schreiben gegenüber 1.2.0?                               |
| `browser.mjs` | Liest das WebAssembly in Chromium dasselbe wie die native Fassung?                  |
| `laden/`      | Lädt das gepackte Paket auf jedem der acht Systeme und liefert es überall dasselbe? |
| `next/`       | Lädt das Paket in Next.js 16 mit Node.js 26 im Container `node:26-slim`?            |

`laden/` und `next/` führt `pakete.yml` aus, auch vor jedem Release und wöchentlich. Die Größe
beider Pakete misst der Workflow selbst.
