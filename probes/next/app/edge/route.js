import { init, read } from '@schroeer-haren/dsv';
// Das Dockerfile kopiert die Datei aus dem Paket hierher; mit `?module` übersetzt Next.js sie vorab.
import wasm from './dsv.wasm?module';

export const runtime = 'edge';

export async function POST(request) {
  await init(wasm);
  const { liste } = read(await request.arrayBuffer(), { expect: 'Ergebnisliste' });
  return new Response(`${liste.personen.length} Personen, ${typeof EdgeRuntime}`);
}
