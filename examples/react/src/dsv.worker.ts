import { isDsvError } from '@schroeer-haren/dsv-web';

import { lies } from './lesen';
import type { Antwort } from './lesenImWorker';

const antworte = (antwort: Antwort) => self.postMessage(antwort);

self.onmessage = async ({ data }: MessageEvent<{ id: number; datei: File }>) => {
  const { id, datei } = data;
  try {
    antworte({ id, liste: await lies(datei) });
  } catch (error) {
    // Ein Fehler verliert beim Verschicken seinen Typ und seinen Code; deshalb einzeln.
    const { code, message } = isDsvError(error)
      ? error
      : { code: 'internal', message: String(error) };
    antworte({ id, fehler: { code, message } });
  }
};
