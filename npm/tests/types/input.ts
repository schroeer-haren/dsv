// Typtests: Diese Datei wird nur übersetzt, nie ausgeführt.
import { read, write, Zeit } from '@schroeer-haren/dsv';
import type { Ergebnisliste, Input } from '@schroeer-haren/dsv';

type Equal<A, B> =
  (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
const expectType = <T extends true>(): T | undefined => undefined;

// Jedes gelesene Modell ist eine gültige Eingabe.
declare const gelesen: Ergebnisliste;
export const eingabe: Input<Ergebnisliste> = gelesen;
write(gelesen, { version: 8 });

// `expect` bestimmt den Typ der Liste.
const { liste } = read('', { expect: 'Ergebnisliste' });
expectType<Equal<typeof liste, Ergebnisliste>>();

// Die Marke bleibt beim Vergleichen eine Zahl, eine nackte Zahl ist keine Zeit.
const zeit: Zeit = Zeit.parse('32,10');
export const schneller: boolean = zeit < 3300;
// @ts-expect-error: Hundertstel oder Millisekunden? Nur `Zeit.fromHundredths` sagt es.
export const falsch: Zeit = 3210;

type Person = Input<Ergebnisliste.Person>;
const pflicht = {
  id: 1,
  name: 'Schmidt, Lea',
  geschlecht: 'weiblich',
  verein: { name: 'SV Musterstadt', kennzahl: '1234' },
} as const;

// Leere Listen dürfen fehlen, freiwillige Angaben auch `null` sein.
export const knapp: Person = pflicht;
export const mitNull: Person = { ...pflicht, dsvId: null, nationen: null };
// @ts-expect-error: Pflichtangaben bleiben Pflicht.
export const ohneName: Person = { id: 1, geschlecht: 'weiblich', verein: pflicht.verein };
// @ts-expect-error: Pflichtangaben dürfen nicht `null` sein.
export const nameNull: Person = { ...pflicht, name: null };
// @ts-expect-error: Vertippte Feldnamen fallen auf.
export const vertippt: Person = { ...pflicht, jahrgagn: 2012 };
// @ts-expect-error: Vertippte Codes fallen auf.
export const code: Person = { ...pflicht, geschlecht: 'weibl' };

export const start: Input<Ergebnisliste.Start> = {
  wettkampf: { nummer: 1, art: 'finale' },
  endzeit: zeit,
  platzierungen: [{ wertung: 1, platz: 1 }],
};
// @ts-expect-error: Auch tief in der Eingabe zählt die Marke.
export const nackteZahl: Input<Ergebnisliste.Start> = { ...start, endzeit: 3210 };
