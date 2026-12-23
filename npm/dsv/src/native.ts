import dateien from '../lader.cjs';
import type { Bridge } from '../../shared/src/bridge.js';
import { DsvError } from '../../shared/src/errors.js';

/** Lädt die Hülle für dieses System. Wirft einen `DsvError`, der sagt, was zu tun ist. */
export function loadNative(): Bridge {
  const target = systemTarget();
  const load = Object.hasOwn(dateien, target) ? dateien[target] : undefined;
  if (load === undefined) {
    throw new DsvError(
      'unsupported-platform',
      `@schroeer-haren/dsv has no native file for ${target}, only for ` +
        `${Object.keys(dateien).join(', ')}. @schroeer-haren/dsv-web runs everywhere, also in Node.js.`,
    );
  }
  try {
    return load();
  } catch (cause) {
    throw new DsvError(
      'load-failed',
      `The native file of @schroeer-haren/dsv for ${target} could not be loaded. A bundler must ` +
        'leave the package out; Next.js needs it in serverExternalPackages.',
      [],
      { cause },
    );
  }
}

/** Name wie in `lader.cjs`: System, Prozessor und wovon die Datei sonst abhängt. */
function systemTarget(): string {
  const { platform, arch } = process;
  if (platform === 'win32') return `win32-${arch}-msvc`;
  if (platform === 'linux') return `linux-${arch}-${usesMusl() ? 'musl' : 'gnu'}`;
  return `${platform}-${arch}`;
}

/** Alpine und andere bringen musl statt glibc mit; nur mit glibc nennt der Bericht deren Version. */
function usesMusl(): boolean {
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
}
