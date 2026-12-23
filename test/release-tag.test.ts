import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';

/** Ein eigenes Repository mit dem Zweig `1.x` und einem Commit, der nur auf `main` liegt. */
let folder: string;
const git = (...args: string[]) =>
  execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.org', ...args], {
    cwd: folder,
  });

beforeAll(() => {
  folder = mkdtempSync(join(tmpdir(), 'dsv-release-'));
  git('init', '--quiet', '--initial-branch=1.x');
  git('commit', '--quiet', '--allow-empty', '-m', 'eins');
  git('switch', '--quiet', '-c', 'main');
  git('commit', '--quiet', '--allow-empty', '-m', 'zwei');
});
afterAll(() => rmSync(folder, { recursive: true, force: true }));

/** Die Prüfung, mit der `release.yml` beginnt. Sie veröffentlicht nichts. */
function check(tag: string, auf: '1.x' | 'main' = '1.x') {
  git('switch', '--quiet', '--detach', auf);
  return spawnSync('bash', [resolve('scripts/release-tag.sh'), tag], {
    cwd: folder,
    encoding: 'utf8',
    env: { ...process.env, ZWEIG: '1.x' },
  });
}

describe('release-tag.sh', () => {
  it.each(['v1.2.1', '1.3.0', 'v1.10.0'])('lässt %s durch', (tag) => {
    expect(check(tag).status).toBe(0);
  });

  it.each(['v2.0.0-beta.1', 'v2.0.0', '2.0.0', 'v10.0.0', 'v1', ''])('hält "%s" an', (tag) => {
    const { status, stderr } = check(tag);
    expect(status).toBe(1);
    expect(stderr).toContain(`"${tag}" gehört nicht zu 1.x`);
    expect(stderr).toContain('ohne --target 1.x');
  });

  it.each(['v1.3.0-beta.1', '1.2.1-rc.1'])('hält die Vorversion %s an', (tag) => {
    const { status, stderr } = check(tag);
    expect(status).toBe(1);
    expect(stderr).toContain('ist eine Vorversion');
  });

  it('hält einen Commit an, der nicht auf 1.x liegt', () => {
    const { status, stderr } = check('v1.2.1', 'main');
    expect(status).toBe(1);
    expect(stderr).toContain('liegt nicht auf dem Zweig 1.x');
    expect(stderr).toContain('--target 1.x --latest=false');
  });
});
