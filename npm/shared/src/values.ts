import type { Zeit as ZeitWert } from '../generated/types.js';

/** Schwimmzeit in Hundertstelsekunden. Vergleichen und Abziehen gehen direkt. */
export type Zeit = ZeitWert;

/** `99:59:59,99`: Das Format hat zwei Stellen für die Stunden. */
const MAX_ZEIT = 35_999_999;
const ZEIT = /^(?:(?:(\d{1,2}):)?([0-5]?\d):)?([0-5]?\d)[,.](\d{2})$/;

const pad = (value: number): string => String(value).padStart(2, '0');

/** Schwimmzeiten lesen und anzeigen. */
export const Zeit = {
  /** Liest `1:02,45`, `32,10` oder `00:01:02,45`. Wirft bei Unlesbarem einen `RangeError`. */
  parse(text: string): Zeit {
    const match = ZEIT.exec(text.trim());
    if (match === null) throw new RangeError(`"${text}" is not a time such as 1:02,45`);
    const [, hours = '0', minutes = '0', seconds = '0', hundredths = '0'] = match;
    const total = (Number(hours) * 60 + Number(minutes)) * 60 + Number(seconds);
    return Zeit.fromHundredths(total * 100 + Number(hundredths));
  },
  /** Macht aus einer Zahl eine Zeit. Wirft einen `RangeError`, wenn das nicht geht. */
  fromHundredths(value: number): Zeit {
    if (!Number.isInteger(value) || value < 0 || value > MAX_ZEIT) {
      throw new RangeError(`${String(value)} is not a whole number from 0 to ${String(MAX_ZEIT)}`);
    }
    return value as Zeit;
  },
  /** Kurz, wie auf einer Ergebnisliste: `32,10`, `1:02,45` oder `1:02:03,45`. */
  format(zeit: Zeit): string {
    const hundredths = zeit % 100;
    const total = (zeit - hundredths) / 100;
    const seconds = total % 60;
    const minutes = Math.floor(total / 60) % 60;
    const hours = Math.floor(total / 3600);
    const end = `${pad(seconds)},${pad(hundredths)}`;
    if (hours > 0) return `${String(hours)}:${pad(minutes)}:${end}`;
    if (minutes > 0) return `${String(minutes)}:${end}`;
    return `${String(seconds)},${pad(hundredths)}`;
  },
};
