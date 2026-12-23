// Alles, was ein Paket zu einer Datei sagt, als Text. Neue Funktionen kommen hier dazu. Läuft unverändert in Node.js und im
// Browser; gleicher Text heißt gleiches Verhalten.

const versuch = (tun) => {
  try {
    return tun();
  } catch ({ name, code, message, diagnostics, line, value, expected }) {
    return { name, code, message, diagnostics, line, value, expected };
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
        const gelesen = dsv.read(bytes);
        const dokument = dsv.DsvDocument.parse(bytes);
        const entpackt = [dsv.unpack(bytes), dokument.name, dokument.text];
        return { name, bytes: Array.from(bytes), gelesen, entpackt };
      });
      return { name, text, diagnostics, packen };
    });
  const pruefen = liste && versuch(() => dsv.check(liste, { version, language: 'de' }));
  const formfehler =
    liste &&
    versuch(() => {
      const { wettkaempfe } = liste;
      const kaputt = { ...liste, veranstaltung: { ort: 5 }, erzeuger: Number.NaN };
      dsv.check({ ...kaputt, wettkaempfe: [{}, ...wettkaempfe] }, { version, language: 'de' });
    });
  const entpacken = versuch(() => dsv.unpack(bytes));
  const dokument = versuch(() => {
    const document = dsv.DsvDocument.parse(bytes);
    const { text, listenart } = document;
    return { text, listenart, zeilen: document.lines(), elemente: document.elements() };
  });
  return JSON.stringify({ lesen, schreiben, pruefen, formfehler, entpacken, dokument });
}

export async function summe(text) {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}
