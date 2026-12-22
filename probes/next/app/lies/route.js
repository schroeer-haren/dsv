import { isDsvError, read } from '@schroeer-haren/dsv';
import { readFile } from 'node:fs/promises';

export const dynamic = 'force-dynamic';

export async function GET() {
  const { liste, diagnostics } = read(await readFile('/daten/test.dsv7'), {
    expect: 'Ergebnisliste',
  });
  let fehler;
  try {
    read('');
  } catch (error) {
    fehler = isDsvError(error) ? error.code : String(error);
  }
  return Response.json({
    personen: liste.personen.length,
    befunde: diagnostics.length,
    fehler,
    node: process.version,
  });
}
