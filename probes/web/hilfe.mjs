// Gemeinsames der Browser-Prüfungen: Browser, Webserver und Testdateien.
//
// Der Server setzt nie COOP oder COEP. Unter `/streng/` und `/gesperrt/` liegt dieselbe Seite mit
// einer Content-Security-Policy, die WebAssembly erlaubt und die es verbietet.
import { readdirSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join } from 'node:path';
import * as playwright from 'playwright';

const root = new URL('..', import.meta.url).pathname;
export const fixtures = new URL('../../test/fixtures/', import.meta.url).pathname;
export const paket = join(root, 'node_modules/@schroeer-haren/dsv-web/');
export const browserName = process.env.BROWSER ?? 'chromium';
export const launch = () => playwright[browserName].launch();

/** Alle Testdateien. Eine Listenart, die das Paket noch nicht liest, vergleicht ihren Fehler. */
export const files = ['real', 'synth'].flatMap((folder) =>
  readdirSync(join(fixtures, folder))
    .filter((name) => /\.(dsv\w*|txt)$/i.test(name))
    .map((name) => `${folder}/${name}`),
);

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.css': 'text/css',
  '.wasm': 'application/wasm',
};
const POLICY = "default-src 'none'; connect-src 'self'; worker-src 'self'; style-src 'self'; ";
export const STRICT = `${POLICY}script-src 'self' 'wasm-unsafe-eval'`;
export const BLOCKED = `${POLICY}script-src 'self'`;

/**
 * Startet einen Webserver. `routes` ordnet einem Pfadanfang einen Ordner oder
 * fertigen Inhalt zu, dazu auf Wunsch Dateityp, Kopfzeilen und Status.
 */
export async function serve(routes) {
  const requests = [];
  const server = createServer((request, response) => {
    const path = decodeURIComponent(new URL(request.url, 'http://x').pathname);
    requests.push(path);
    const prefix = Object.keys(routes)
      .filter((key) => path.startsWith(key))
      .sort((a, b) => b.length - a.length)[0];
    const { from, type, headers = {}, status = 200 } = routes[prefix] ?? {};
    try {
      if (from === undefined) throw new Error('unbekannter Pfad');
      const rest = path.slice(prefix.length) || 'index.html';
      const body = from instanceof Uint8Array ? from : readFileSync(join(from, rest));
      const known = type ?? TYPES[extname(from instanceof Uint8Array ? path : rest)];
      const base = { 'content-type': known ?? 'application/octet-stream' };
      response.writeHead(status, { ...base, ...headers }).end(body);
    } catch {
      response.writeHead(404, { 'content-type': 'text/plain' }).end('nicht da');
    }
  });
  await new Promise((resolve) => server.listen(0, resolve));
  const url = `http://localhost:${server.address().port}`;
  return { url, requests, close: () => server.close() };
}

export const html = (body) => ({
  from: Buffer.from(`<!doctype html><meta charset="utf-8">${body}`),
  type: TYPES['.html'],
});
