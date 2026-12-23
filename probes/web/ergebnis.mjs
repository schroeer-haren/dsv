// Alles, was ein Paket zu einer Datei sagt, als Text. Neue Funktionen kommen hier dazu. Läuft unverändert in Node.js und im
// Browser; gleicher Text heißt gleiches Verhalten.

const versuch = (tun) => {
  try {
    return tun();
  } catch ({ name, code, message, diagnostics }) {
    return { name, code, message, diagnostics };
  }
};

export function ergebnis(dsv, bytes) {
  const lesen = versuch(() => dsv.read(bytes, { language: 'de' }));
  const { liste, version } = lesen;
  const schreiben =
    liste &&
    versuch(() => {
      const datei = dsv.write(liste, { version });
      const { name, text, diagnostics } = datei;
      const packen = versuch(() => {
        const { name, bytes } = datei.pack();
        const { liste, diagnostics } = dsv.read(bytes);
        return { name, bytes: Array.from(bytes), liste, diagnostics };
      });
      return { name, text, diagnostics, packen };
    });
  const pruefen = liste && versuch(() => dsv.check(liste, { version, language: 'de' }));
  const umwandeln = liste && versuch(() => [7, 8].map((version) => dsv.convert(liste, { version })));
  const melden =
    liste?.listenart === 'Wettkampfdefinitionsliste' &&
    versuch(() => {
      const meldung = dsv.neueMeldung(liste, {
        erzeuger: { software: 'Probe', version: '1', kontakt: 'info@example.org' },
        verein: { name: 'SV Musterstadt', kennzahl: '1234', landesverband: 9, nation: 'GER' },
        ansprechpartner: { name: 'Muster, Mia', email: 'mia@example.org' },
      });
      return { meldung, text: versuch(() => dsv.write(meldung, { version }).text) };
    });
  const dokument = versuch(() => {
    const document = dsv.DsvDocument.parse(bytes);
    const { text, listenart } = document;
    return { text, listenart, zeilen: document.lines(), elemente: document.elements() };
  });
  return JSON.stringify({ lesen, schreiben, pruefen, umwandeln, melden, dokument });
}

export async function summe(text) {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}
