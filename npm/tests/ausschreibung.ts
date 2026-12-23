// Werte der Ausschreibungen gegen die Fassung 1.2.0 aus npm, über alle echten Dateien und die
// gültigen synthetischen. Zahlen sind hier Zahlen, Codes haben Namen; sonst ist alles gleich.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

import * as v1 from 'dsv-1';

import {
  Ausuebung,
  Bahnlaenge,
  Bestenliste,
  convert,
  Geschlecht,
  isDsvError,
  Meldegeldtyp,
  Nachweisbahn,
  neueMeldung,
  read,
  Technik,
  Wettkampfart,
  write,
  Zeitmessung,
  type Vereinsmeldeliste,
  type Version,
  type Wettkampfdefinitionsliste,
} from '@schroeer-haren/dsv';

const fixtures = new URL('../../test/fixtures/', import.meta.url);
const files = ['real/', 'synth/'].flatMap((folder) =>
  readdirSync(new URL(folder, fixtures))
    .filter((name) => /\.(dsv\w*|txt)$/i.test(name) && !name.includes('verstoss'))
    .map((name) => ({
      name: folder + name,
      inhalt: readFileSync(new URL(folder + name, fixtures), 'utf8'),
    }))
    .filter(({ inhalt }) => /^FORMAT: *Wettkampfdefinitionsliste *; *[78]/im.test(inhalt)),
);

type Graph = ReturnType<typeof v1.projectWettkampfdefinitionsliste>['graph'];
type Anschrift = Omit<NonNullable<Graph['meldeadresse']>, 'name' | 'line'>;

const pad = (value: number): string => String(value).padStart(2, '0');
const datum = (value: { year: number; month: number; day: number } | null): string | undefined =>
  value === null ? undefined : `${String(value.year)}-${pad(value.month)}-${pad(value.day)}`;
const uhrzeit = (minuten: number | null): string | undefined =>
  minuten === null ? undefined : `${pad(Math.floor(minuten / 60))}:${pad(minuten % 60)}`;
const text = (value: string): string | undefined => (value === '' ? undefined : value);

const anschrift = (a: Anschrift): object => ({
  email: a.email,
  strasse: text(a.strasse),
  plz: text(a.plz),
  ort: text(a.ort),
  land: text(a.land),
  telefon: text(a.telefon),
  fax: text(a.fax),
});

function klasse(typ: string, von: string, bis: string): unknown {
  if (/^0+$/.test(von) && /^(0+|9999)$/.test(bis)) return { typ: 'offen' };
  const grenze = (value: string, offen: readonly string[]): unknown => {
    if (offen.includes(value)) return undefined;
    return typ === 'JG' ? Number(value) : value;
  };
  return {
    typ: typ === 'JG' ? 'jahrgang' : 'altersklasse',
    von: grenze(von, ['0']),
    bis: grenze(bis, ['0', '9999']),
  };
}

/** Eine Datei schreibt den Typ in Großbuchstaben. */
const meldegeldtyp = (typ: string): string =>
  ['Meldegeldpauschale', 'Einzelmeldegeld', 'Staffelmeldegeld', 'Wkmeldegeld'].find(
    (name) => name.toLowerCase() === typ.toLowerCase(),
  ) ?? typ;

/** Der Graph aus 1.2.0 in der Form des neuen Modells. */
function erwartet(
  graph: Graph,
  version: Version,
  kommentare: ReadonlyMap<number, string>,
): unknown {
  const wettkaempfe = [
    ...graph.abschnitte.flatMap((abschnitt) => abschnitt.wettkaempfe),
    ...graph.wettkaempfeOhneAbschnitt,
  ].toSorted((a, b) => a.line - b.line);
  const { veranstaltungsort, ausrichter, meldeadresse, meldeschluss, bankverbindung } = graph;
  return {
    veranstaltung: {
      bezeichnung: graph.veranstaltung.bezeichnung,
      ort: graph.veranstaltung.ort,
      bahnlaenge: Bahnlaenge.fromCode(graph.veranstaltung.bahnlaenge, version),
      zeitmessung: Zeitmessung.fromCode(graph.veranstaltung.zeitmessung, version),
    },
    schwimmhalle: veranstaltungsort && {
      ...anschrift(veranstaltungsort),
      name: veranstaltungsort.nameSchwimmhalle,
      email: text(veranstaltungsort.email),
    },
    ausschreibungImNetz: text(graph.ausschreibungImNetz),
    veranstalter: graph.veranstalter,
    ausrichter: ausrichter && {
      name: ausrichter.nameDesAusrichters,
      kontakt: { name: ausrichter.name, ...anschrift(ausrichter) },
    },
    meldeadresse: meldeadresse && { name: meldeadresse.name, ...anschrift(meldeadresse) },
    meldeschluss: meldeschluss && {
      datum: datum(meldeschluss.datum),
      uhrzeit: uhrzeit(meldeschluss.uhrzeit),
    },
    bankverbindung: bankverbindung && {
      iban: bankverbindung.iban,
      bank: text(bankverbindung.nameDerBank),
      bic: text(bankverbindung.bic),
      kontoinhaber: text(bankverbindung.kontoinhaber),
    },
    lastschrift: graph.lastschrift === '' ? undefined : graph.lastschrift === 'J',
    besonderes: text(graph.besonderes),
    nachweis: graph.nachweis && {
      von: datum(graph.nachweis.von),
      bis: datum(graph.nachweis.bis),
      bahnlaenge: Nachweisbahn.fromCode(graph.nachweis.bahnlaenge, version),
    },
    abschnitte: graph.abschnitte.map((a) => ({
      nummer: a.nummer,
      datum: datum(a.datum),
      einlass: uhrzeit(a.einlass),
      kampfrichtersitzung: uhrzeit(a.kampfrichtersitzung),
      anfangszeit: uhrzeit(a.anfangszeit),
      relativ: a.relativeAngabe === 'J',
    })),
    wettkaempfe: wettkaempfe.map((w) => ({
      nummer: w.nummer,
      kommentar: kommentare.get(w.line),
      art: Wettkampfart.fromCode(w.art, version),
      abschnitt: w.abschnittsnr,
      strecke: {
        // In 1.2.0 ein Text.
        starter: w.anzahlStarter === '' ? undefined : Number(w.anzahlStarter),
        meter: w.einzelstrecke,
      },
      technik: Technik.fromCode(w.technik, version),
      ausuebung: Ausuebung.fromCode(w.ausuebung, version),
      geschlecht: Geschlecht.fromCode(w.geschlecht, version),
      bestenliste: Bestenliste.fromCode(w.zuordnungBestenliste, version),
      qualifikation: w.qualifikationAus && {
        nummer: w.qualifikationAus.nummer,
        art: Wettkampfart.fromCode(w.qualifikationAus.art, version),
      },
      wertungen: w.wertungen.map((x) => ({
        id: x.id,
        klasse: klasse(x.wertungsklasseTyp, x.mindestJgAk, x.maximalJgAk),
        // 1.2.0 lässt es leer; gemeint ist das des Wettkampfs.
        geschlecht: Geschlecht.fromCode(text(x.geschlecht) ?? w.geschlecht, version),
        name: x.name,
      })),
      pflichtzeiten: w.pflichtzeiten.map((p) => ({
        klasse: klasse(p.wertungsklasseTyp, p.mindestJgAk, p.maximalJgAk),
        zeit: p.zeit,
        geschlecht: p.geschlecht === '' ? undefined : Geschlecht.fromCode(p.geschlecht, version),
      })),
    })),
    meldegelder: graph.meldegelder.map((m) => ({
      art: Meldegeldtyp.fromCode(meldegeldtyp(m.typ), version),
      betrag: m.betragInCent,
      wettkampf: m.wettkampfnr,
    })),
  };
}

/** Eine Wertung zu Wettkampf 5 als Finale; es gibt ihn nur als Entscheidung. */
const VERLUSTE: Record<string, string[]> = {
  'real/gh-dsvparser-definition.dsv7': ['WERTUNG:5;F;7;JG;0;9999;;OFFENE WERTUNG;'],
};

/** Ohne `undefined` und `null`, wie JSON. */
const plain = (value: unknown): unknown =>
  JSON.parse(JSON.stringify(value, (_key, item: unknown) => (item === null ? undefined : item)));

/** `write` nennt den ältesten Jahrgang zuerst. */
const geordnet = (liste: Wettkampfdefinitionsliste): Wettkampfdefinitionsliste => ({
  ...liste,
  wettkaempfe: liste.wettkaempfe.map((wettkampf) => ({
    ...wettkampf,
    wertungen: wettkampf.wertungen.map((wertung) => {
      const { klasse } = wertung;
      if (klasse.typ !== 'jahrgang') return wertung;
      const { von, bis } = klasse;
      if (von === undefined || bis === undefined || von <= bis) return wertung;
      return { ...wertung, klasse: { ...klasse, von: bis, bis: von } };
    }),
  })),
});

await test('Werte aller Ausschreibungen gleichen 1.2.0', () => {
  let wettkaempfe = 0;
  let geschrieben = 0;
  const abgelehnt: string[] = [];
  assert.equal(files.filter(({ name }) => name.startsWith('real/')).length, 31);
  for (const { name, inhalt } of files) {
    const { document } = v1.parseWettkampfdefinitionsliste(inhalt);
    const { graph } = v1.projectWettkampfdefinitionsliste(document);
    const gelesen = read(inhalt, { expect: 'Wettkampfdefinitionsliste' });
    const { listenart, erzeuger, losses, ...liste } = gelesen.liste;
    assert.equal(listenart, 'Wettkampfdefinitionsliste');
    assert.notEqual(erzeuger.software, '');
    const kommentare = new Map(
      document.document.items.flatMap((item) => {
        const inhalt =
          item.kind === 'element' ? item.comment?.trim().slice(2, -2).trim() : undefined;
        return inhalt ? [[item.line, inhalt] as const] : [];
      }),
    );
    assert.deepEqual(plain(liste), plain(erwartet(graph, gelesen.version, kommentare)), name);
    assert.deepEqual(
      losses.map(({ value }) => value),
      VERLUSTE[name] ?? [],
      name,
    );
    wettkaempfe += liste.wettkaempfe.length;

    try {
      const datei = write(gelesen.liste, { version: gelesen.version });
      assert.deepEqual(read(datei.text).liste, geordnet(gelesen.liste), name);
      geschrieben++;
    } catch (error) {
      if (!isDsvError(error)) throw error;
      const gruende = error.diagnostics.filter(({ severity }) => severity === 'error');
      const kurz = new Set(gruende.map((d) => `${d.code} ${d.element ?? ''}.${d.field ?? ''}`));
      abgelehnt.push(`${name}: ${[...kurz].join(', ')}`);
    }
  }
  console.log(`${String(files.length)} Dateien, ${String(wettkaempfe)} Wettkämpfe gleich`);
  console.log(`${String(geschrieben)} geschrieben, abgelehnt:`, abgelehnt);
});

const VOLL = readFileSync(new URL('synth/ausschreibung.dsv8', fixtures), 'utf8');
const ausschreibung = (inhalt: string): Wettkampfdefinitionsliste =>
  read(inhalt, { expect: 'Wettkampfdefinitionsliste' }).liste;
const meldung = (inhalt: string): Vereinsmeldeliste =>
  neueMeldung(ausschreibung(inhalt), {
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    verein: { name: 'SV Musterstadt', kennzahl: '1234', landesverband: 9, nation: 'GER' },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  });

await test('Eine neue Meldung verliert nichts still und sperrt nur, was sie übernimmt', () => {
  const unbekannt = meldung(
    VOLL.replace('WETTKAMPF:3;E;', 'WETTKAMPF:3;Q;').replace('WERTUNG:3;E;', 'WERTUNG:3;Q;'),
  );
  assert.deepEqual(
    unbekannt.wettkaempfe.map(({ nummer, art }) => `${String(nummer)} ${art}`),
    ['1 vorlauf', '12 entscheidung', '3 unbekannt:Q'],
  );
  assert.throws(
    () => write(unbekannt, { version: 8 }),
    (error) =>
      isDsvError(error) && error.diagnostics.some(({ path }) => path === 'wettkaempfe[2].art'),
  );

  // Eine unlesbare Strecke, einmal im Finale, einmal in einer Entscheidung.
  const finale = VOLL.replace('WETTKAMPF:101;F;2;1;100;', 'WETTKAMPF:101;F;2;1;x;');
  assert.equal(ausschreibung(finale).losses.length, 1);
  assert.deepEqual(meldung(finale).losses, []);
  const zeile = VOLL.replace('WETTKAMPF:101;F;', 'WETTKAMPF:x;F;');
  assert.ok(ausschreibung(zeile).losses.some(({ element }) => element === 'WETTKAMPF'));
  assert.deepEqual(meldung(zeile).losses, []);
  const [kopf = '', rest = ''] = VOLL.split(/(?=WETTKAMPF:1;)/);
  const davor = `${kopf}WETTKAMPF:102;F;2;1;50;F;GL;W;SW;1;V;\r\n${rest}`.replace(
    'WETTKAMPF:3;E;1;1;25;',
    'WETTKAMPF:3;E;1;1;x;',
  );
  assert.equal(ausschreibung(davor).losses[0]?.path, 'wettkaempfe[3].strecke.meter');
  assert.equal(meldung(davor).losses[0]?.path, 'wettkaempfe[2].strecke.meter');
});

await test('Grenzen an der offenen Klasse sind ein Fehler', () => {
  const liste = ausschreibung(VOLL);
  const [wettkampf] = liste.wettkaempfe;
  assert.ok(wettkampf?.wertungen[0]);
  const klasse = { typ: 'offen', von: 2012, bis: 2013 };
  const wertungen = [{ ...wettkampf.wertungen[0], klasse }];
  const falsch = { ...liste, wettkaempfe: [{ ...wettkampf, wertungen }] };
  assert.throws(
    () => write(falsch as Wettkampfdefinitionsliste, { version: 8 }),
    (error) =>
      isDsvError(error) &&
      error.code === 'invalid-input' &&
      error.diagnostics.some(({ path }) => path?.startsWith('wettkaempfe[0].wertungen[0]')),
  );
});

await test('Beim Wechsel nach DSV7 nennt convert auch eine verneinte Lastschrift', () => {
  const datei = readFileSync(new URL('synth/lastschrift-dsv8.dsv8', fixtures), 'utf8');
  const { changes } = convert(ausschreibung(datei.replace('LASTSCHRIFT:J;', 'LASTSCHRIFT:N;')), {
    version: 7,
  });
  assert.deepEqual(
    changes.filter(({ path }) => path === 'lastschrift'),
    [{ kind: 'dropped', path: 'lastschrift', before: 'false' }],
  );
});
