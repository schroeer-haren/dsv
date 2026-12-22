// 9.4 und 9.5; ausstehend bis Paket P5. Wird weder übersetzt noch ausgeführt.
import { readFile } from 'node:fs/promises';
import { neueMeldung, read, write, Zeit } from '@schroeer-haren/dsv';
import type { Input, Vereinsmeldeliste } from '@schroeer-haren/dsv';

const { liste: ausschreibung } = read(await readFile('ausschreibung.dsv8'), {
  expect: 'Wettkampfdefinitionsliste',
});

const meldung = {
  ...neueMeldung(ausschreibung, {
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    verein: { name: 'SV Musterstadt', kennzahl: '1234', landesverband: 9, nation: 'GER' },
    ansprechpartner: { name: 'Meier, Anna', email: 'anna@example.org' },
  }),
  personen: [
    {
      id: 1,
      name: 'Schmidt, Lea',
      dsvId: 123456,
      geschlecht: 'weiblich',
      jahrgang: 2012,
      starts: [{ wettkampf: 1, meldezeit: Zeit.parse('32,10') }],
    },
    { id: 2, name: 'Berg, Mia', dsvId: null, geschlecht: 'weiblich', jahrgang: 2012 },
    { id: 3, name: 'Lang, Ida', geschlecht: 'weiblich', jahrgang: 2013 },
    { id: 4, name: 'Kurz, Eva', geschlecht: 'weiblich', jahrgang: 2013 },
  ],
  staffeln: [
    {
      id: 1,
      mannschaft: 1,
      klasse: { typ: 'jahrgang', von: 2012, bis: 2013 },
      starts: [
        {
          wettkampf: 12,
          meldezeit: Zeit.parse('2:18,40'),
          besetzung: [1, 2, 3, 4].map((person, i) => ({ position: i + 1, person })),
        },
      ],
    },
  ],
  kampfrichter: [
    {
      name: 'Meier, Jan',
      gruppe: 'wettkampfrichter',
      geschlecht: 'maennlich',
      einsaetze: [{ abschnitt: 1 }, { abschnitt: 2 }],
    },
  ],
} satisfies Input<Vereinsmeldeliste>;

const datei = write(meldung, { version: 8 });
console.log(datei.name); // '2027-01-10-Haren-SVMusterstadt-Me.DSV8'
console.log(datei.pack()); // { name: '….DSV8z', bytes: Uint8Array }

// 9.5: Jemanden nachmelden
const { liste, version } = read(datei.text, { expect: 'Vereinsmeldeliste' });
const nachmeldung = write(
  {
    ...liste,
    erzeuger: { software: 'Vereinsverwaltung', version: '3.2', kontakt: 'info@example.org' },
    personen: [
      ...liste.personen,
      {
        id: 5,
        name: 'Neu, Pia',
        geschlecht: 'weiblich',
        jahrgang: 2012,
        starts: [{ wettkampf: 1 }],
      },
    ],
  },
  { version, sequenceNumber: 2 },
);
console.log(nachmeldung.name); // '2027-01-10-Haren2-SVMusterstadt-Me.DSV8'
