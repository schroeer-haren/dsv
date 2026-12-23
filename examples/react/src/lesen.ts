import { init, read, type Ergebnisliste } from '@schroeer-haren/dsv-web';

/** Liest ein Protokoll oder eine Vereinsergebnisliste. */
export async function lies(datei: File): Promise<Ergebnisliste> {
  await init(); // lädt beim ersten Mal, danach sofort fertig
  const inhalt = await datei.arrayBuffer();
  return read(inhalt, { expect: 'Ergebnisliste', language: 'de' }).liste;
}
