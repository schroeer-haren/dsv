import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  parseVereinsergebnisliste,
  parseVereinsmeldeliste,
  parseWettkampfergebnisliste,
  projectVereinsergebnisliste,
  projectVereinsmeldeliste,
  projectWettkampfergebnisliste,
} from '../../src/index.js';

const synth = (name: string): string => readFileSync(`test/fixtures/synth/${name}`, 'utf8');

/** Leert die obere Grenze in allen Zeilen des Elements; `index` zählt ab 0. */
function ohneMaximum(text: string, element: string, index: number): string {
  return text
    .split('\r\n')
    .map((line) => {
      if (!line.startsWith(`${element}:`)) return line;
      const fields = line.slice(element.length + 1).split(';');
      fields[index] = '';
      return `${element}:${fields.join(';')}`;
    })
    .join('\r\n');
}

/**
 * dsv8.md:1214 — „Unterlassungswert = Mindest-Jahrgang/Altersklasse". Gilt in
 * jeder Listenart; die Wettkampfdefinitionsliste hat ihre eigenen Fälle.
 */
describe('leere obere Grenze einer Wertungsklasse', () => {
  it('ist bei der Staffelmeldung die untere', () => {
    const text = ohneMaximum(synth('vereinsmeldung.dsv8'), 'STMELDUNG', 4);
    const { graph } = projectVereinsmeldeliste(parseVereinsmeldeliste(text).document);

    expect(graph.staffeln.map((s) => [s.mindestJgAk, s.maximalJgAk])).toEqual([
      ['2008', '2008'],
      ['100+', '100+'],
    ]);
  });

  it('ist bei Wertung und Staffel der Vereinsergebnisliste die untere', () => {
    const text = ohneMaximum(
      ohneMaximum(synth('vereinsergebnis.dsv8'), 'WERTUNG', 5),
      'STAFFEL',
      4,
    );
    const { graph } = projectVereinsergebnisliste(parseVereinsergebnisliste(text).document);
    const klassen = [...graph.wertungById.values(), ...graph.staffeln];

    expect(graph.wertungById.size).toBeGreaterThan(0);
    expect(graph.staffeln.length).toBeGreaterThan(0);
    expect(klassen.map((k) => k.maximalJgAk)).toEqual(klassen.map((k) => k.mindestJgAk));
  });

  it('ist bei der Wertung der Wettkampfergebnisliste die untere', () => {
    const text = ohneMaximum(synth('ergebnis-dsv8.dsv8'), 'WERTUNG', 5);
    const { graph } = projectWettkampfergebnisliste(parseWettkampfergebnisliste(text).document);
    const wertungen = [...graph.wertungById.values()];

    expect(wertungen.length).toBeGreaterThan(0);
    expect(wertungen.map((w) => w.maximalJgAk)).toEqual(wertungen.map((w) => w.mindestJgAk));
  });
});
