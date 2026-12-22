// 9.8; ausstehend bis Paket P8. Wird weder übersetzt noch ausgeführt.
import { useState } from 'react';
import { init, isDsvError, read, type Liste } from '@schroeer-haren/dsv-web';

export function DateiAuswahl({ onGelesen }: { onGelesen: (liste: Liste) => void }) {
  const [fehler, setFehler] = useState<string>();

  async function lies(datei: File) {
    try {
      await init(); // lädt beim ersten Mal, danach sofort fertig
      onGelesen(read(new Uint8Array(await datei.arrayBuffer()), { language: 'de' }).liste);
    } catch (error) {
      if (!isDsvError(error)) throw error;
      setFehler(error.message);
    }
  }

  return (
    <>
      <input type="file" onChange={(e) => e.target.files?.[0] && lies(e.target.files[0])} />
      {fehler && <p role="alert">{fehler}</p>}
    </>
  );
}
