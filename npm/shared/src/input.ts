type Skalar = string | number | boolean;

type Weglassbar<T> = {
  [K in keyof T]-?: undefined extends T[K] ? K : T[K] extends readonly unknown[] ? K : never;
}[keyof T];

/**
 * Wie `T`, aber leere Listen dürfen fehlen und freiwillige Angaben auch `null` sein.
 *
 * Jedes gelesene Modell ist eine gültige Eingabe.
 */
// Die Umbenennung mit `as` statt `Exclude` im Schlüssel hält die Abbildung homomorph: Nur so
// zeigen Editoren die Doku-Kommentare der Felder auch hier.
export type Input<T> = T extends Skalar
  ? T
  : T extends readonly (infer E)[]
    ? readonly Input<E>[]
    : {
        [K in keyof T as K extends Weglassbar<T> ? never : K]: Input<T[K]>;
      } & {
        [K in keyof T as K extends Weglassbar<T> ? K : never]?: Input<NonNullable<T[K]>> | null;
      };
