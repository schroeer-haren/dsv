'use client';

import { init, isDsvError, read, Zeit, type Ergebnisliste } from '@schroeer-haren/dsv-web';
import { useState } from 'react';

export function Ergebnisse() {
  const [liste, setListe] = useState<Ergebnisliste>();
  const [fehler, setFehler] = useState<string>();

  async function oeffne(datei: File) {
    setListe(undefined);
    setFehler(undefined);
    try {
      await init(); // lädt beim ersten Mal, danach sofort fertig
      const inhalt = await datei.arrayBuffer();
      setListe(read(inhalt, { expect: 'Ergebnisliste', language: 'de' }).liste);
    } catch (error) {
      if (!isDsvError(error)) throw error;
      setFehler(error.message);
    }
  }

  return (
    <>
      <input
        type="file"
        aria-label="Ergebnisdatei"
        onChange={({ target }) => target.files?.[0] && void oeffne(target.files[0])}
      />
      {fehler && <p role="alert">{fehler}</p>}
      {liste && (
        <>
          <p>{liste.personen.length} Personen</p>
          <ul>
            {liste.personen.slice(0, 20).map(({ id, name, starts }) => (
              <li key={id}>
                {name}:{' '}
                {starts
                  .map(({ endzeit }) => (endzeit === undefined ? '–' : Zeit.format(endzeit)))
                  .join(', ')}
              </li>
            ))}
          </ul>
        </>
      )}
    </>
  );
}
