import { isDsvError, Zeit, type Ergebnisliste } from '@schroeer-haren/dsv-web';
import { useState } from 'react';

interface Props {
  titel: string;
  lies: (datei: File) => Promise<Ergebnisliste>;
}

export function DateiAuswahl({ titel, lies }: Props) {
  const [liste, setListe] = useState<Ergebnisliste>();
  const [fehler, setFehler] = useState<string>();

  async function oeffne(datei: File) {
    setListe(undefined);
    setFehler(undefined);
    try {
      setListe(await lies(datei));
    } catch (error) {
      if (!isDsvError(error)) throw error;
      setFehler(error.message);
    }
  }

  return (
    <section aria-label={titel}>
      <h2>{titel}</h2>
      <input
        type="file"
        aria-label={`Ergebnisdatei: ${titel}`}
        onChange={({ target }) => target.files?.[0] && void oeffne(target.files[0])}
      />
      {fehler && <p role="alert">{fehler}</p>}
      {liste && <Ergebnisse liste={liste} />}
    </section>
  );
}

function Ergebnisse({ liste }: { liste: Ergebnisliste }) {
  return (
    <>
      <h3>{liste.veranstaltung.bezeichnung}</h3>
      <p>{liste.personen.length} Personen</p>
      <ul>
        {liste.personen.slice(0, 20).map((person) => (
          <li key={person.id}>
            {person.name}, {person.verein.name}:{' '}
            {person.starts
              .map(({ endzeit }) => (endzeit === undefined ? '–' : Zeit.format(endzeit)))
              .join(', ')}
          </li>
        ))}
      </ul>
    </>
  );
}
