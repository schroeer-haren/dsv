import { createDiagnostic } from '../diagnostics/create.js';
import type { Diagnostic } from '../diagnostics/types.js';
import type { TypedRecord } from '../parse/parse-typed-list.js';
import type { ListSchema } from '../schema/list-schema.js';

/** Ein Befund an einem einzelnen Feldwert, noch vor dem Zusammensetzen. */
interface CellFinding {
  readonly diagnostic: Diagnostic;
  /**
   * `true`, wenn der Wert den Aufbau der Datei verändern würde oder gar nicht
   * erst geschrieben werden kann. Solche Befunde sperren auch den Weg über
   * `…PreservingDefects`.
   */
  readonly structural: boolean;
}

/**
 * Zeichen, die ein Feld, eine Zeile oder den Text beenden — für diese
 * Bibliothek oder für ein anderes Programm, das die Datei liest.
 *
 * Die Spezifikation verbietet in einer Zeichenkette Semikolon und
 * Zeilenvorschub (dsv8.md:251). Was als Zeilenvorschub gilt, ist aber von
 * Programm zu Programm verschieden: Diese Bibliothek trennt nur an LF, andere
 * auch an einem einzelnen CR, an VT, FF, FS, GS, RS, NEL, U+2028 oder U+2029.
 * NUL beendet in manchen Programmen den Text.
 */
const STRUCTURAL = new Set([
  0x3b, 0x00, 0x0a, 0x0b, 0x0c, 0x0d, 0x1c, 0x1d, 0x1e, 0x85, 0x2028, 0x2029,
]);

/** Steuerzeichen (C0, DEL, C1); in einem Feldwert nie beabsichtigt. */
function isControl(codePoint: number): boolean {
  return codePoint < 0x20 || (codePoint >= 0x7f && codePoint <= 0x9f);
}

/** Eine einzelne Surrogathälfte; sie lässt sich nicht als UTF-8 schreiben. */
function isLoneSurrogate(codePoint: number): boolean {
  return codePoint >= 0xd800 && codePoint <= 0xdfff;
}

/**
 * Ob ein Wert überhaupt ein Zeichen enthält, das näher zu prüfen ist. Fast jeder
 * besteht nur aus druckbarem ASCII und den Buchstaben ab U+00A0; der schnelle
 * Durchlauf erspart ihm die Zerlegung in Codepunkte.
 */
function isSuspicious(value: string): boolean {
  for (let i = 0; i < value.length; i++) {
    const unit = value.charCodeAt(i);
    if (unit > 0x3b && unit < 0x7f) continue;
    if (unit < 0x20 || unit === 0x3b) return true;
    if (unit >= 0x7f && unit <= 0x9f) return true;
    if (unit === 0x2028 || unit === 0x2029 || (unit >= 0xd800 && unit <= 0xdfff)) return true;
  }
  return false;
}

/** Das erste unzulässige Zeichen; strukturverändernde haben Vorrang. */
function findForbidden(value: string): { codePoint: number; structural: boolean } | null {
  let control: number | null = null;

  for (const character of value) {
    const codePoint = character.codePointAt(0) ?? 0;
    if (STRUCTURAL.has(codePoint) || isLoneSurrogate(codePoint)) {
      return { codePoint, structural: true };
    }
    if (control === null && isControl(codePoint)) control = codePoint;
  }

  return control === null ? null : { codePoint: control, structural: false };
}

/**
 * Prüft die Feldnamen und Feldwerte der Records, **bevor** daraus Text wird.
 *
 * Am fertigen Text ist es dafür zu spät: Ein Staffelname `Team;⏎STARTPN:1;1;;`
 * ergibt zwei gültige Zeilen, und die Rücklese hat keinen Anlass zu einem
 * Befund. Ebenso verschwindet ein vertippter Feldname beim Zusammensetzen
 * spurlos — `meldzeit` ergäbe eine Meldung ohne Zeit.
 *
 * Beurteilt wird der Wert ohne umgebenden Leerraum, so wie er geschrieben wird.
 * Felder, die es erst ab DSV8 gibt, sind beim Schreiben als DSV7 bekannt und
 * entfallen wie bisher. Records unbekannter Elemente bleiben aussen vor; sie
 * meldet der Writer selbst.
 */
export function checkCells(records: readonly TypedRecord[], schema: ListSchema): CellFinding[] {
  const findings: CellFinding[] = [];
  const knownFields = new Map(
    schema.elements.map(({ def }) => [def, new Set(def.fields.map((f) => f.name))]),
  );

  for (const [recordIndex, record] of records.entries()) {
    const def = schema.find(record.element)?.def;
    if (def === undefined) continue;

    const known = knownFields.get(def);
    // Die Ausgabe führt je Record genau eine Zeile.
    const line = recordIndex + 1;

    for (const field of Object.keys(record.values)) {
      // Über `unknown`: Aufrufer ohne TypeScript reichen auch Zahlen durch.
      const value: unknown = record.values[field];
      if (value === undefined || value === null) continue;

      const isKnown = known?.has(field) === true;
      if (isKnown && typeof value === 'string' && !isSuspicious(value)) continue;

      const data = { element: def.name, field, recordIndex, value };

      if (!isKnown) {
        findings.push({
          structural: true,
          diagnostic: createDiagnostic(
            'unknown-field',
            'error',
            `${def.name} has no field ${field} (record ${String(recordIndex)})`,
            { line, data },
          ),
        });
        continue;
      }

      if (typeof value !== 'string') {
        findings.push({
          structural: true,
          diagnostic: createDiagnostic(
            'invalid-value',
            'error',
            `${def.name}.${field} must be a string, found ${typeof value} (record ${String(recordIndex)})`,
            { line, data },
          ),
        });
        continue;
      }

      const forbidden = findForbidden(value.trim());
      if (forbidden === null) continue;

      const character = `U+${forbidden.codePoint.toString(16).toUpperCase().padStart(4, '0')}`;
      findings.push({
        structural: forbidden.structural,
        diagnostic: createDiagnostic(
          'invalid-value',
          'error',
          `${def.name}.${field} contains the forbidden character ${character} (record ${String(recordIndex)})`,
          { line, data: { ...data, character } },
        ),
      });
    }
  }

  return findings;
}
