import dateien from '../lader.cjs';
import type { Bridge } from '../../shared/src/bridge.js';
import { DsvError } from '../../shared/src/errors.js';

/** Lädt die Hülle für dieses System. Wirft einen `DsvError`, der sagt, was zu tun ist. */
export function loadNative(): Bridge {
  const targets = systemTargets().filter((target) => Object.hasOwn(dateien, target));
  const [target] = targets;
  if (target === undefined) {
    throw new DsvError(
      'unsupported-platform',
      `@schroeer-haren/dsv has no native file for ${process.platform}-${process.arch}, only for ` +
        `${Object.keys(dateien).join(', ')}. Import @schroeer-haren/dsv/web instead ` +
        'and run `await init()` once; it uses WebAssembly and works everywhere.',
    );
  }
  const causes: unknown[] = [];
  for (const name of targets) {
    try {
      const bridge = dateien[name]?.();
      if (bridge !== undefined) return bridge;
    } catch (cause) {
      causes.push(cause);
    }
  }
  // Der erste Grund zählt: Er gehört zur Datei, die passen sollte.
  const [cause] = causes;
  const [reason = ''] = (cause instanceof Error ? cause.message : String(cause)).split('\n');
  throw new DsvError(
    'load-failed',
    `The native file of @schroeer-haren/dsv for ${target} could not be loaded: ${reason} ` +
      '(If a bundler is involved, it must leave the package out; in Next.js, list it in ' +
      'serverExternalPackages.)',
    [],
    { cause },
  );
}

/** Namen wie in `lader.cjs`, der wahrscheinlichste zuerst. */
function systemTargets(): string[] {
  const { platform, arch } = process;
  if (platform === 'win32') return [`win32-${arch}-msvc`];
  if (platform !== 'linux') return [`${platform}-${arch}`];
  // Die Erkennung kann irren oder ausfallen. Eine falsche Datei lehnt das System beim Laden ab.
  const libcs = usesMusl() ? ['musl', 'gnu'] : ['gnu', 'musl'];
  return libcs.map((libc) => `linux-${arch}-${libc}`);
}

/** Alpine und andere bringen musl statt glibc mit; nur mit glibc nennt der Bericht deren Version. */
function usesMusl(): boolean {
  try {
    // `excludeNetwork` gibt es erst seit Node.js 22.13; davor bleibt die Einstellung wirkungslos.
    const report = process.report as NodeJS.ProcessReport & { excludeNetwork?: boolean };
    // Ohne diese Einstellung fragte der Bericht zu jeder offenen Verbindung den Namen ab.
    const { excludeNetwork = false } = report;
    report.excludeNetwork = true;
    try {
      const { header } = report.getReport() as { header?: { glibcVersionRuntime?: string } };
      return header !== undefined && header.glibcVersionRuntime === undefined;
    } finally {
      report.excludeNetwork = excludeNetwork;
    }
  } catch {
    // Der Bericht kann fehlen oder verboten sein, etwa in einer Umgebung, die Node.js nachbildet.
    return false;
  }
}
