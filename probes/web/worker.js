import { init, read } from '/paket/dist/index.js';

self.onmessage = async ({ data }) => {
  try {
    await init();
    self.postMessage(`${read(data).liste.personen.length} Personen`);
  } catch (error) {
    self.postMessage(`${error.code}: ${error.message}`);
  }
};
