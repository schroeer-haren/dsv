// Die Regeln für ein Release: welche Tags gelten und welche Marke sie bei npm bekommen.
import assert from 'node:assert/strict';
import { test } from 'node:test';

// @ts-expect-error Skripte haben keine Typen.
import * as regeln from '../scripts/regeln.mjs';

interface Release {
  tag: string;
  version: string;
  vorversion: boolean;
  zweige: string[];
}
const { marke, pruefeRelease, vorwaerts } = regeln as {
  marke(version: string): string;
  pruefeRelease(release: Release): string;
  vorwaerts(bisher: string, version: string): boolean;
};

const release = (version: string, more: Partial<Release> = {}): Release => ({
  tag: `v${version}`,
  version,
  vorversion: version.includes('-'),
  zweige: ['main', 'v2'],
  ...more,
});

await test('Vorversionen gehen auf next, fertige auf latest', () => {
  assert.equal(pruefeRelease(release('2.0.0-beta.4')), 'next');
  assert.equal(pruefeRelease(release('2.0.0-rc.1', { zweige: ['v2'] })), 'next');
  assert.equal(pruefeRelease(release('2.0.0')), 'latest');
  assert.equal(pruefeRelease(release('2.10.3', { zweige: ['main'] })), 'latest');
});

await test('Was nicht zusammenpasst, hält den Release an', () => {
  const cases: [Release, RegExp][] = [
    [release('2.0.0', { tag: 'v2.0.0-beta.4' }), /passt nicht zur Version 2\.0\.0/],
    [release('2.0.0-beta.4', { tag: 'v2.0.0' }), /passt nicht zur Version/],
    [release('2.0.0', { tag: '2.0.0' }), /passt nicht zur Version/],
    [release('2.0.0', { tag: 'v1.2.1' }), /passt nicht zur Version/],
    [release('2.0.0', { vorversion: true }), /fertige Version.*als Vorversion markiert/],
    [release('2.0.0-beta.4', { vorversion: false }), /--prerelease/],
    [release('2.0.0', { zweige: ['v2'] }), /liegt nicht auf main$/],
    [release('2.0.0-beta.4', { zweige: ['1.x'] }), /liegt nicht auf main oder v2/],
    [release('1.2.1'), /keine Version von 2\.x/],
    [release('3.0.0'), /keine Version von 2\.x/],
  ];
  for (const [input, message] of cases) assert.throws(() => pruefeRelease(input), { message });
});

await test('latest und next gehen nur vorwärts', () => {
  assert.equal(marke('2.0.1'), 'latest');
  for (const [bisher, version, expected] of [
    ['1.2.0', '2.0.0', true],
    ['2.0.0', '2.0.0', true],
    ['2.9.0', '2.10.0', true],
    ['2.1.0', '2.0.1', false],
    ['3.0.0', '2.5.0', false],
    // `next` nach einer fertigen Version
    ['2.0.0-beta.4', '2.0.0', true],
    ['2.0.0-beta.4', '2.0.1', true],
    ['2.1.0-beta.1', '2.0.1', false],
    ['2.1.0-beta.1', '2.1.0', true],
  ] as const) {
    assert.equal(vorwaerts(bisher, version), expected, `${bisher} → ${version}`);
  }
});
