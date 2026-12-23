// Werte beider Ergebnislisten gegen die Fassung 1.2.0 aus npm, über alle echten Dateien und die
// gültigen synthetischen. Die Ausschreibung vergleicht `ausschreibung.ts`, die Meldeliste
// `meldung.ts`.
//
// 1.2.0 ordnet nach Wettkämpfen, Version 2 nach Personen. Verglichen werden deshalb einzelne
// Angaben ohne ihre Reihenfolge: jeder Start mit allem, was an ihm hängt.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import * as v1 from 'dsv-1';

import {
  Ausuebung,
  Bahnlaenge,
  Bestenliste,
  Enm,
  Geschlecht,
  Kampfrichterposition,
  Nichtwertung,
  read,
  Technik,
  Wettkampfart,
  Zeitmessung,
} from '@schroeer-haren/dsv';
import type { Ergebnisliste, Wertungsklasse } from '@schroeer-haren/dsv';

const fixtures = new URL('../../test/fixtures/', import.meta.url);
const files = ['real/', 'synth/'].flatMap((folder) =>
  readdirSync(new URL(folder, fixtures))
    .filter((name) => /\.(dsv\w*|txt)$/i.test(name) && !name.includes('verstoss'))
    .map((name) => folder + name),
);

type Protokoll = ReturnType<typeof v1.projectWettkampfergebnisliste>['graph'];
type Vereinsliste = ReturnType<typeof v1.projectVereinsergebnisliste>['graph'];

const counts = { Dateien: 0, Angaben: 0, Wiederholungen: 0 };

const pad = (value: number): string => String(value).padStart(2, '0');
/** Eine Zahl; 0 und leer heißen in der Datei „keine Angabe“. */
const zahl = (value: string | number | null | undefined): number | undefined =>
  Number(value) > 0 ? Number(value) : undefined;
const wort = (value: string): string | undefined => (value === '' ? undefined : value);

/** Eine Angabe als Text, ohne leere Felder und mit fester Reihenfolge der Schlüssel. */
const angabe = (art: string, value: object): string =>
  `${art} ${JSON.stringify(value, (_key, item: unknown) => {
    if (item === null) return undefined;
    if (typeof item !== 'object' || Array.isArray(item)) return item;
    return Object.fromEntries(Object.entries(item).toSorted(([a], [b]) => (a < b ? -1 : 1)));
  })}`;
const sortiert = <T>(items: readonly T[]): T[] =>
  items.toSorted((a, b) => (JSON.stringify(a) < JSON.stringify(b) ? -1 : 1));

/**
 * Zwischenzeiten von 1.2.0. Viele Programme schreiben sie je Wertung noch einmal; 1.2.0 behielt
 * jede Wiederholung, Version 2 nennt jede Zeit einmal. Das ist die einzige Abweichung.
 */
function einmal<T>(items: readonly T[]): T[] {
  const found = new Map(items.map((item) => [JSON.stringify(item), item]));
  counts.Wiederholungen += items.length - found.size;
  return sortiert([...found.values()]);
}

/** Die Klasse so, wie 1.2.0 sie nennt. */
function klasse(k: Wertungsklasse): string[] {
  if (k.typ === 'offen') return ['offen'];
  if (k.typ === 'unbekannt') return [k.code, k.von, k.bis];
  const typ = k.typ === 'jahrgang' ? 'JG' : 'AK';
  return [typ, String(k.von ?? 0), String(k.bis ?? 0)];
}
function klasse1(typ: string, von: string, bis: string): string[] {
  const oberste = bis === '9999' ? '0' : bis;
  return /^0+$/.test(von) && /^0+$/.test(oberste) ? ['offen'] : [typ, von, oberste];
}

interface Wettkampf1 {
  nummer: number;
  art: string;
  abschnittsnr: number;
  anzahlStarter: string;
  einzelstrecke: number;
  technik: string;
  ausuebung: string;
  geschlecht: string;
  zuordnungBestenliste: string;
  wertungen: readonly {
    id: number;
    wertungsklasseTyp: string;
    mindestJgAk: string;
    maximalJgAk: string;
    geschlecht: string;
    name: string;
  }[];
  qualifikationAus: { nummer: number; art: string } | null;
}
interface Platzierung1 {
  wertungsId: number;
  platz: number;
  grundDerNichtwertung: string;
  disqualifikationsbemerkung: string;
  erhoehtesNachtraeglichesMeldegeld: string;
}
interface Person1 {
  name: string;
  dsvId: string;
  geschlecht: string;
  jahrgang: string;
  altersklasse: string;
  nationalitaeten: readonly string[];
}

const gemeinsam1 = (graph: Protokoll | Vereinsliste): string[] => [
  angabe('Veranstaltung', graph.veranstaltung),
  ...graph.abschnitte.flatMap((a) => [
    angabe('Abschnitt', {
      nummer: a.nummer,
      datum: a.datum && `${String(a.datum.year)}-${pad(a.datum.month)}-${pad(a.datum.day)}`,
      zeit:
        a.anfangszeit === null
          ? null
          : `${pad(Math.floor(a.anfangszeit / 60))}:${pad(a.anfangszeit % 60)}`,
      relativ: a.relativeAngabe === 'J',
    }),
    ...a.kampfrichter.map(({ position, name, verein }) =>
      angabe('Kampfrichter', {
        abschnitt: a.nummer,
        position: Kampfrichterposition.fromCode(position, 8),
        name,
        verein,
      }),
    ),
  ]),
  ...[...(graph.wettkampfByKey as ReadonlyMap<string, Wettkampf1>).values()].map((w) =>
    angabe('Wettkampf', {
      nummer: w.nummer,
      art: w.art,
      abschnitt: w.abschnittsnr,
      starter: zahl(w.anzahlStarter),
      meter: w.einzelstrecke,
      codes: [w.technik, w.ausuebung, w.geschlecht, w.zuordnungBestenliste],
      aus: w.qualifikationAus && [w.qualifikationAus.nummer, w.qualifikationAus.art],
      wertungen: w.wertungen.map((x) => [
        x.id,
        klasse1(x.wertungsklasseTyp, x.mindestJgAk, x.maximalJgAk),
        // 1.2.0 lässt es leer; gemeint ist das des Wettkampfs.
        x.geschlecht === '' ? w.geschlecht : x.geschlecht,
        x.name,
      ]),
    }),
  ),
];

const gemeinsam2 = (liste: Ergebnisliste): string[] => [
  angabe('Veranstaltung', {
    ...liste.veranstaltung,
    bahnlaenge: Bahnlaenge.code(liste.veranstaltung.bahnlaenge),
    zeitmessung: Zeitmessung.code(liste.veranstaltung.zeitmessung),
  }),
  ...liste.abschnitte.map(({ nummer, datum, anfangszeit, relativ }) =>
    angabe('Abschnitt', { nummer, datum, zeit: anfangszeit, relativ }),
  ),
  ...liste.kampfgericht.map((k) => angabe('Kampfrichter', k)),
  ...liste.wettkaempfe.map((w) =>
    angabe('Wettkampf', {
      nummer: w.nummer,
      art: Wettkampfart.code(w.art),
      abschnitt: w.abschnitt,
      starter: w.strecke.starter,
      meter: w.strecke.meter,
      codes: [
        Technik.code(w.technik),
        Ausuebung.code(w.ausuebung),
        Geschlecht.code(w.geschlecht),
        Bestenliste.code(w.bestenliste),
      ],
      aus: w.qualifikation && [
        w.qualifikation.nummer,
        w.qualifikation.art === undefined ? '' : Wettkampfart.code(w.qualifikation.art),
      ],
      wertungen: w.wertungen.map((x) => [
        x.id,
        klasse(x.klasse),
        Geschlecht.code(x.geschlecht),
        x.name,
      ]),
    }),
  ),
];

/** Zeit, Grund und Bemerkung wiederholt die Datei je Wertung; hier stehen sie einmal am Start. */
const ergebnis1 = (endzeit: number | null, platzierungen: readonly Platzierung1[]): object => {
  const [erste] = platzierungen;
  return {
    endzeit: zahl(endzeit),
    grund: erste && wort(erste.grundDerNichtwertung),
    bemerkung: erste && wort(erste.disqualifikationsbemerkung),
    enm: erste && wort(erste.erhoehtesNachtraeglichesMeldegeld),
    plaetze: sortiert(platzierungen.map((p) => [p.wertungsId, zahl(p.platz)])),
  };
};
const ergebnis2 = (s: Ergebnisliste.Start | Ergebnisliste.Staffelstart): object => ({
  endzeit: zahl(s.endzeit),
  grund: s.nichtwertung && Nichtwertung.code(s.nichtwertung),
  bemerkung: s.bemerkung,
  enm: s.enm && Enm.code(s.enm),
  plaetze: sortiert(s.platzierungen.map((p) => [p.wertung, p.platz])),
});

const person1 = (p: Person1): object => ({
  name: p.name,
  dsvId: zahl(p.dsvId),
  geschlecht: p.geschlecht,
  jahrgang: zahl(p.jahrgang),
  altersklasse: zahl(p.altersklasse),
  nationen: p.nationalitaeten.filter((nation) => nation !== ''),
});
const person2 = (p: Ergebnisliste.Person | Ergebnisliste.Staffelschwimmer): object => ({
  name: p.name,
  dsvId: p.dsvId,
  geschlecht: Geschlecht.code(p.geschlecht),
  jahrgang: p.jahrgang,
  altersklasse: zahl(p.altersklasse),
  nationen: p.nationen,
});
const vereinsname = (name: string, kennzahl: string | number | undefined): object => ({
  name,
  kennzahl: zahl(kennzahl),
});

interface Start1 {
  veranstaltungsId: number;
  wettkampfnr: number;
  wettkampfart: string;
  endzeit: number | null;
  platzierungen: readonly Platzierung1[];
}

const einzel1 = (
  start: Start1 & {
    zwischenzeiten: readonly { distanz: number; zeit: number | null }[];
    reaktionen: readonly { art: string; zeit: number | null }[];
  },
  person: object,
): string =>
  angabe('Start', {
    id: start.veranstaltungsId,
    wettkampf: [start.wettkampfnr, start.wettkampfart],
    person,
    ergebnis: ergebnis1(start.endzeit, start.platzierungen),
    zwischen: einmal(start.zwischenzeiten.map((z) => [z.distanz, z.zeit])),
    reaktion: start.reaktionen[0] && [start.reaktionen[0].art === '-', start.reaktionen[0].zeit],
  });

const staffel1 = (
  start: Start1 & {
    personen: readonly (Person1 & { startnummer: number })[];
    zwischenzeiten: readonly { startnummer: number; distanz: number; zeit: number | null }[];
    abloesen: readonly { startnummer: number; art: string; zeit: number | null }[];
  },
  mannschaft: string,
  disqualifiziert: number | undefined,
  verein: object,
): string =>
  angabe('Staffel', {
    id: start.veranstaltungsId,
    wettkampf: [start.wettkampfnr, start.wettkampfart],
    mannschaft: Number(mannschaft),
    verein,
    // Leer ist in 1.2.0 `NaN`, 0 meint die ganze Staffel.
    disqualifiziert: Number.isNaN(disqualifiziert) ? undefined : disqualifiziert,
    ergebnis: ergebnis1(start.endzeit, start.platzierungen),
    besetzung: sortiert(start.personen.map((p) => [p.startnummer, person1(p)])),
    zwischen: einmal(start.zwischenzeiten.map((z) => [z.startnummer, z.distanz, z.zeit])),
    abloesen: sortiert(start.abloesen.map((a) => [a.startnummer, a.art === '-', a.zeit])),
  });

const verein1 = (v: {
  bezeichnung: string;
  kennzahl: number;
  landesschwimmverband: string;
  nationenkuerzel: string;
}): string =>
  angabe('Verein', {
    ...vereinsname(v.bezeichnung, v.kennzahl),
    verband: zahl(v.landesschwimmverband),
    nation: v.nationenkuerzel,
  });

function protokoll1(graph: Protokoll): string[] {
  const wettkaempfe = [...graph.wettkampfByKey.values()];
  const eigener = (s: { verein: string; vereinskennzahl: number }): object =>
    vereinsname(s.verein, s.vereinskennzahl);
  return [
    ...gemeinsam1(graph),
    ...graph.vereine.map(verein1),
    ...wettkaempfe.flatMap(({ starts, staffeln }) => [
      ...starts.map((s) => einzel1(s, { ...person1(s), verein: eigener(s) })),
      ...staffeln.map((s) =>
        staffel1(s, s.nummerDerMannschaft, s.startnummerDisqualifiziert, eigener(s)),
      ),
    ]),
  ];
}

function vereinsliste1(graph: Vereinsliste): string[] {
  const { verein } = graph;
  const eigener = verein === null ? {} : vereinsname(verein.bezeichnung, verein.kennzahl);
  return [
    ...gemeinsam1(graph),
    ...(verein === null ? [] : [verein1(verein)]),
    ...graph.personen.flatMap((p) =>
      p.starts.map((s) => einzel1(s, { ...person1(p), verein: eigener })),
    ),
    ...graph.staffeln.flatMap((s) =>
      s.starts.map((start) =>
        staffel1(
          start,
          s.nummerDerMannschaft,
          start.platzierungen[0]?.startnummerDisqualifiziert,
          eigener,
        ),
      ),
    ),
  ];
}

const angaben2 = (liste: Ergebnisliste): string[] => [
  ...gemeinsam2(liste),
  ...liste.vereine.map((v) =>
    angabe('Verein', {
      ...vereinsname(v.name, v.kennzahl),
      verband: zahl(v.landesverband),
      nation: v.nation,
    }),
  ),
  ...liste.personen.flatMap((p) =>
    p.starts.map((s) =>
      angabe('Start', {
        id: p.id,
        wettkampf: [s.wettkampf.nummer, Wettkampfart.code(s.wettkampf.art)],
        person: { ...person2(p), verein: vereinsname(p.verein.name, p.verein.kennzahl) },
        ergebnis: ergebnis2(s),
        zwischen: sortiert(s.zwischenzeiten.map((z) => [z.meter, z.zeit])),
        reaktion: s.reaktion && [s.reaktion.vorSignal, s.reaktion.zeit],
      }),
    ),
  ),
  ...liste.staffeln.flatMap((staffel) =>
    staffel.starts.map((s) =>
      angabe('Staffel', {
        id: staffel.id,
        wettkampf: [s.wettkampf.nummer, Wettkampfart.code(s.wettkampf.art)],
        mannschaft: staffel.mannschaft,
        verein: vereinsname(staffel.verein.name, staffel.verein.kennzahl),
        disqualifiziert: s.disqualifiziert === 'staffel' ? 0 : s.disqualifiziert,
        ergebnis: ergebnis2(s),
        besetzung: sortiert(s.besetzung.map((p) => [p.position, person2(p)])),
        zwischen: sortiert(s.zwischenzeiten.map((z) => [z.position, z.meter, z.zeit])),
        abloesen: sortiert(s.abloesen.map((a) => [a.position, a.vorSignal, a.zeit])),
      }),
    ),
  ),
];

await test('Werte beider Ergebnislisten gleichen 1.2.0', () => {
  const found: Record<string, { nur1: string[]; nur2: string[] }> = {};
  for (const name of files) {
    const inhalt = readFileSync(new URL(name, fixtures), 'utf8');
    const { version, listenart } = v1.parseDsv(inhalt).document;
    if (version !== 7 && version !== 8) continue;
    const art = listenart?.toLowerCase();
    let alt: string[];
    if (art === 'wettkampfergebnisliste') {
      const { document } = v1.parseWettkampfergebnisliste(inhalt);
      alt = protokoll1(v1.projectWettkampfergebnisliste(document).graph);
    } else if (art === 'vereinsergebnisliste') {
      const { document } = v1.parseVereinsergebnisliste(inhalt);
      alt = vereinsliste1(v1.projectVereinsergebnisliste(document).graph);
    } else continue;

    const neu = angaben2(read(inhalt, { expect: 'Ergebnisliste' }).liste);
    counts.Dateien++;
    counts.Angaben += alt.length;
    const rest = new Map<string, number>();
    for (const item of alt) rest.set(item, (rest.get(item) ?? 0) + 1);
    const nur2: string[] = [];
    for (const item of neu) {
      const left = rest.get(item) ?? 0;
      if (left === 0) nur2.push(item);
      else rest.set(item, left - 1);
    }
    const nur1 = [...rest].flatMap(([item, left]) => Array<string>(left).fill(item));
    if (nur1.length + nur2.length > 0) {
      found[name] = { nur1: nur1.slice(0, 3), nur2: nur2.slice(0, 3) };
    }
  }
  console.log(counts);
  assert.ok(counts.Dateien >= 75);
  assert.ok(counts.Wiederholungen > 0);
  assert.deepEqual(found, {});
});
