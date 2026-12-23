import { init, read } from '/paket/web/index.mjs';

self.onmessage = async ({ data }) => {
  try {
    await init();
    self.postMessage(`${read(data).liste.personen.length} Personen`);
  } catch (error) {
    self.postMessage(`${error.code}: ${error.message}`);
  }
};
