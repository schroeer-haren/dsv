import { DsvError, type DsvErrorCode, type Ergebnisliste } from '@schroeer-haren/dsv-web';

export type Antwort =
  { id: number; liste: Ergebnisliste } | { id: number; fehler: { code: string; message: string } };

let worker: Worker | undefined;
let naechste = 0;

/** Wie `lies`, aber ohne die Oberfläche anzuhalten. Lohnt sich ab einigen Megabyte. */
export function liesImWorker(datei: File): Promise<Ergebnisliste> {
  // Erst beim ersten Gebrauch, damit die Seite auch auf dem Server entstehen kann.
  const ziel = (worker ??= new Worker(new URL('./dsv.worker.ts', import.meta.url), {
    type: 'module',
  }));
  const id = naechste++;
  return new Promise((resolve, reject) => {
    const empfange = ({ data }: MessageEvent<Antwort>) => {
      if (data.id !== id) return;
      ziel.removeEventListener('message', empfange);
      if ('liste' in data) resolve(data.liste);
      else reject(new DsvError(data.fehler.code as DsvErrorCode, data.fehler.message));
    };
    ziel.addEventListener('message', empfange);
    ziel.postMessage({ id, datei });
  });
}
