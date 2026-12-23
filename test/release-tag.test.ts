import { spawnSync } from 'node:child_process';
import { describe, expect, it } from 'vitest';

/** Die Prüfung, mit der `release.yml` beginnt. Sie veröffentlicht nichts. */
const check = (tag: string) =>
  spawnSync('bash', ['scripts/release-tag.sh', tag], { encoding: 'utf8' });

describe('release-tag.sh', () => {
  it.each(['v1.2.1', '1.3.0', 'v1.10.0'])('lässt %s durch', (tag) => {
    expect(check(tag).status).toBe(0);
  });

  it.each(['v2.0.0-beta.1', 'v2.0.0', '2.0.0', 'v10.0.0', 'v1', ''])('hält "%s" an', (tag) => {
    const { status, stderr } = check(tag);
    expect(status).toBe(1);
    expect(stderr).toContain(`"${tag}" gehört nicht zu 1.x`);
    expect(stderr).toContain('--target v2 vergessen');
  });
});
