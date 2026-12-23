// Die nativen Dateien nach System. Jeder Pfad steht wörtlich da, damit Next.js und Bundler die
// Dateien finden und mitnehmen; geladen wird nur die eine, die gebraucht wird.
/* oxlint-disable typescript/no-require-imports -- CommonJS, damit nur eine Datei geladen wird */
module.exports = {
  // Zeigt ein Bundler auf diese Zeilen? Er kann native Dateien nicht einbündeln.
  // Next.js: `serverExternalPackages: ['@schroeer-haren/dsv']` in next.config, oder den Import auf
  // '@schroeer-haren/dsv/web' ändern, wenn das Paket nur im Browser läuft.
  // Does a bundler point here? It cannot bundle native files. Next.js: add the package to
  // `serverExternalPackages`, or import '@schroeer-haren/dsv/web' if you only need the browser.
  'darwin-arm64': () => require('./native/dsv.darwin-arm64.node'),
  'darwin-x64': () => require('./native/dsv.darwin-x64.node'),
  'linux-arm64-gnu': () => require('./native/dsv.linux-arm64-gnu.node'),
  'linux-arm64-musl': () => require('./native/dsv.linux-arm64-musl.node'),
  'linux-x64-gnu': () => require('./native/dsv.linux-x64-gnu.node'),
  'linux-x64-musl': () => require('./native/dsv.linux-x64-musl.node'),
  'win32-arm64-msvc': () => require('./native/dsv.win32-arm64-msvc.node'),
  'win32-x64-msvc': () => require('./native/dsv.win32-x64-msvc.node'),
};
