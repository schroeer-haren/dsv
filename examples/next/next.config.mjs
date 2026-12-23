// Auf dem Server rechnet das Paket mit einer nativen Datei, die Next.js nicht einbündeln kann.
// Wer es nur im Browser braucht, importiert `@schroeer-haren/dsv/web` und lässt die Zeile weg.
//
// Eine Content-Security-Policy braucht `'wasm-unsafe-eval'`. Next.js schreibt eigene Skripte in die Seite; strenger als
// `'unsafe-inline'` geht es mit einem Nonce, siehe dessen Dokumentation.
const policy = "default-src 'self'; style-src 'self' 'unsafe-inline'; ";

export default {
  serverExternalPackages: ['@schroeer-haren/dsv'],
  headers: async () =>
    process.env.NODE_ENV === 'production'
      ? [
          {
            source: '/(.*)',
            headers: [
              {
                key: 'Content-Security-Policy',
                value: `${policy}script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'`,
              },
            ],
          },
        ]
      : [],
};
