// Was ein Release darf. Ohne Zugriff auf npm oder GitHub, damit `npm/tests/release.ts` jeden Fall
// durchspielen kann.

const FORM = /^2\.(\d+)\.(\d+)(?:-(?:alpha|beta|rc)\.(\d+))?$/;

/** Die Marke bei npm: `next` für eine Vorversion, `latest` für eine fertige. */
export function marke(version) {
  const found = FORM.exec(version);
  if (found === null) throw new Error(`${version} ist keine Version von 2.x`);
  return found[3] === undefined ? 'latest' : 'next';
}

/**
 * Prüft ein Release und nennt seine Marke. `zweige` sind die, auf denen der Commit liegt.
 *
 * Eine fertige Version kommt nur aus `main`, eine Vorversion auch aus `v2`.
 */
export function pruefeRelease({ tag, version, vorversion, zweige }) {
  const ziel = marke(version);
  if (tag !== `v${version}`) {
    throw new Error(`Der Tag ${tag} passt nicht zur Version ${version} in Cargo.toml`);
  }
  if (vorversion !== (ziel === 'next')) {
    throw new Error(
      ziel === 'next'
        ? `${version} ist eine Vorversion, das Release aber nicht so markiert (--prerelease)`
        : `${version} ist eine fertige Version, das Release aber als Vorversion markiert`,
    );
  }
  const erlaubt = ziel === 'next' ? ['main', 'v2'] : ['main'];
  if (!erlaubt.some((zweig) => zweige.includes(zweig))) {
    throw new Error(`Der Commit von ${tag} liegt nicht auf ${erlaubt.join(' oder ')}`);
  }
  return ziel;
}

const teile = (version) => version.split('-')[0].split('.').map(Number);

/**
 * Ob `latest` oder `next` von `bisher` auf die fertige `version` gehen darf: nur vorwärts. Eine
 * Korrektur an einer älteren Reihe, etwa 2.0.1 nach 2.1.0, braucht eine eigene Marke. Eine fertige
 * Version ist neuer als jede Vorversion derselben Nummer.
 */
export function vorwaerts(bisher, version) {
  const [a, b] = [teile(bisher), teile(version)];
  const i = a.findIndex((zahl, stelle) => zahl !== b[stelle]);
  return i === -1 || a[i] < b[i];
}
