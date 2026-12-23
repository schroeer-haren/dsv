// Lädt das Paket und liest eine Datei, unmittelbar und in einem Worker. Das Ergebnis steht im
// Dokument, weil eine strenge Content-Security-Policy fremde Skripte in der Seite verbietet.
import { init, read } from '/paket/web/index.mjs';

const zeige = (id, text) => {
  document.getElementById(id).textContent = text;
};
const bytes = await (await fetch('/daten/synth/vereinsergebnis.dsv8')).arrayBuffer();
try {
  await init();
  zeige('direkt', `${read(bytes).liste.personen.length} Personen`);
} catch (error) {
  zeige('direkt', `${error.code}: ${error.message}`);
}
const worker = new Worker('/worker.js', { type: 'module' });
worker.onmessage = ({ data }) => zeige('worker', data);
worker.onerror = (event) => zeige('worker', `Fehler: ${event.message}`);
worker.postMessage(bytes);
