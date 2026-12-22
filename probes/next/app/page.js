import { read } from '@schroeer-haren/dsv';
import { readFile } from 'node:fs/promises';

export const dynamic = 'force-dynamic';

export default async function Page() {
  const { liste } = read(await readFile('/daten/test.dsv7'), { expect: 'Ergebnisliste' });
  return <p>{liste.personen.length} Personen</p>;
}
