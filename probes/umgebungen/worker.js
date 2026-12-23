import { init, read } from '@schroeer-haren/dsv';
import wasm from '@schroeer-haren/dsv/dsv.wasm';

export default {
  async fetch(request) {
    try {
      const { pathname } = new URL(request.url);
      await init(pathname === '/ohne' ? undefined : wasm, { retry: true });
      const { liste } = read(await request.arrayBuffer());
      return new Response(`${liste.personen.length} Personen`);
    } catch (error) {
      return new Response(`${error.code}: ${error.message}`, { status: 500 });
    }
  },
};
