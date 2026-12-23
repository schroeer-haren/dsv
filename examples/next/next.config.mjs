// Für das Paket selbst ist hier nichts nötig. Nur wer eine Content-Security-Policy setzt,
// ergänzt `'wasm-unsafe-eval'`. Next.js schreibt eigene Skripte in die Seite; strenger als
// `'unsafe-inline'` geht es mit einem Nonce, siehe dessen Dokumentation.
const policy = "default-src 'self'; style-src 'self' 'unsafe-inline'; ";

export default {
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
