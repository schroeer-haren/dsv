// Erzeugt von `cargo xtask generate`. Nicht von Hand ändern.
/* oxlint-disable typescript/no-namespace */
import { codeTable, type CodeTable } from '../src/code-table.js';

/** Bahnlänge des Wettkampfbeckens. */
export type Bahnlaenge =
  '16' | '20' | '25' | '33' | '50' | 'freiwasser' | 'sonstige' | `unbekannt:${string}`;
/** Bahnlänge des Wettkampfbeckens. */
export const Bahnlaenge: CodeTable<Bahnlaenge> = codeTable([
  ['16', '16', '16⅔ m'],
  ['20', '20', '20 m'],
  ['25', '25', '25 m'],
  ['33', '33', '33⅓ m'],
  ['50', '50', '50 m'],
  ['FW', 'freiwasser', 'Freiwasser'],
  ['X', 'sonstige', 'sonstige Bahnlänge'],
]);

/** Art der Zeitmessung. */
export type Zeitmessung = 'handzeit' | 'automatisch' | 'halbautomatisch' | `unbekannt:${string}`;
/** Art der Zeitmessung. */
export const Zeitmessung: CodeTable<Zeitmessung> = codeTable([
  ['HANDZEIT', 'handzeit', 'Handzeit'],
  ['AUTOMATISCH', 'automatisch', 'automatische Zeitmessung'],
  ['HALBAUTOMATISCH', 'halbautomatisch', 'halbautomatische Zeitmessung'],
]);

/** Schwimmart. */
export type Technik =
  | 'freistil'
  | 'ruecken'
  | 'brust'
  | 'schmetterling'
  | 'lagen'
  | 'sonderform'
  | `unbekannt:${string}`;
/** Schwimmart. */
export const Technik: CodeTable<Technik> = codeTable([
  ['F', 'freistil', 'Freistil'],
  ['R', 'ruecken', 'Rücken'],
  ['B', 'brust', 'Brust'],
  ['S', 'schmetterling', 'Schmetterling'],
  ['L', 'lagen', 'Lagen'],
  ['X', 'sonderform', 'beliebige Sonderform'],
]);

/** Welcher Teil der Schwimmart geschwommen wird. */
export type Ausuebung =
  | 'ganze-lage'
  | 'beine'
  | 'arme'
  | 'start'
  | 'wende'
  | 'gleituebung'
  | 'kicks-bauchlage'
  | 'kicks-rueckenlage'
  | 'sonderform'
  | `unbekannt:${string}`;
/** Welcher Teil der Schwimmart geschwommen wird. */
export const Ausuebung: CodeTable<Ausuebung> = codeTable([
  ['GL', 'ganze-lage', 'ganze Lage'],
  ['BE', 'beine', 'Beine'],
  ['AR', 'arme', 'Arme'],
  ['ST', 'start', 'Start'],
  ['WE', 'wende', 'Wende'],
  ['GB', 'gleituebung', 'Gleitübung'],
  ['KB', 'kicks-bauchlage', 'Kicks Bauchlage', 8],
  ['KR', 'kicks-rueckenlage', 'Kicks Rückenlage', 8],
  ['X', 'sonderform', 'beliebige Sonderform'],
]);

/** Art eines Wettkampfs. */
export type Wettkampfart =
  | 'vorlauf'
  | 'zwischenlauf'
  | 'finale'
  | 'entscheidung'
  | 'ausschwimmen'
  | 'nachschwimmen'
  | `unbekannt:${string}`;
/** Art eines Wettkampfs. */
export const Wettkampfart: CodeTable<Wettkampfart> = codeTable([
  ['V', 'vorlauf', 'Vorlauf'],
  ['Z', 'zwischenlauf', 'Zwischenlauf'],
  ['F', 'finale', 'Finale'],
  ['E', 'entscheidung', 'Entscheidung'],
  ['A', 'ausschwimmen', 'Ausschwimmen'],
  ['N', 'nachschwimmen', 'Nachschwimmen'],
]);

/** Geschlecht einer Person, eines Wettkampfs oder einer Wertung. */
export type Geschlecht = 'maennlich' | 'weiblich' | 'divers' | 'gemischt' | `unbekannt:${string}`;
/** Geschlecht einer Person, eines Wettkampfs oder einer Wertung. */
export const Geschlecht: CodeTable<Geschlecht> = codeTable([
  ['M', 'maennlich', 'männlich'],
  ['W', 'weiblich', 'weiblich'],
  ['D', 'divers', 'divers'],
  ['X', 'gemischt', 'gemischt'],
]);

/** Zuordnung für die Auswertung der Bestenlisten. */
export type Bestenliste =
  | 'standard'
  | 'vereinfacht'
  | 'para'
  | 'masters'
  | 'kindgerecht'
  | 'andere'
  | `unbekannt:${string}`;
/** Zuordnung für die Auswertung der Bestenlisten. */
export const Bestenliste: CodeTable<Bestenliste> = codeTable([
  ['SW', 'standard', 'Jugend und offene Klasse'],
  ['EW', 'vereinfacht', 'vereinfachter Wettkampf'],
  ['PA', 'para', 'Para-Schwimmen'],
  ['MS', 'masters', 'Masters'],
  ['KG', 'kindgerecht', 'kindgerechter Wettkampf'],
  ['XX', 'andere', 'andere'],
]);

/** Grund, aus dem ein Ergebnis nicht gewertet wird. */
export type Nichtwertung =
  | 'disqualifikation'
  | 'nicht-am-start'
  | 'abgemeldet'
  | 'aufgegeben'
  | 'zeitueberschreitung'
  | `unbekannt:${string}`;
/** Grund, aus dem ein Ergebnis nicht gewertet wird. */
export const Nichtwertung: CodeTable<Nichtwertung> = codeTable([
  ['DS', 'disqualifikation', 'Disqualifikation'],
  ['NA', 'nicht-am-start', 'nicht am Start'],
  ['AB', 'abgemeldet', 'vom Wettkampf abgemeldet'],
  ['AU', 'aufgegeben', 'aufgegeben'],
  ['ZU', 'zeitueberschreitung', 'Zeitüberschreitung'],
]);

/** Kennzeichen zum erhöhten nachträglichen Meldegeld. */
export type Enm = 'norm-erreicht' | 'faellig' | 'nachgewiesen' | `unbekannt:${string}`;
/** Kennzeichen zum erhöhten nachträglichen Meldegeld. */
export const Enm: CodeTable<Enm> = codeTable([
  ['E', 'norm-erreicht', 'Norm erreicht'],
  ['F', 'faellig', 'erhöhtes Meldegeld fällig'],
  ['N', 'nachgewiesen', 'Norm nicht erreicht, aber nachgewiesen'],
]);

/** Aufgabe im Kampfgericht. */
export type Kampfrichterposition =
  | 'schiedsrichter'
  | 'starter'
  | 'zielrichterobmann'
  | 'zielrichter'
  | 'zeitnehmerobmann'
  | 'zeitnehmer'
  | 'reservezeitnehmer'
  | 'schwimmrichter'
  | 'wenderichterobmann'
  | 'wenderichter'
  | 'auswerter'
  | 'sprecher'
  | 'protokollfuehrer'
  | 'startordner'
  | 'wettkampfhelfer'
  | 'assistenz-schiedsrichter'
  | 'sicherheitsbeauftragter'
  | 'streckenaufsicht'
  | 'versorgungsstelle'
  | 'sonstige'
  | `unbekannt:${string}`;
/** Aufgabe im Kampfgericht. */
export const Kampfrichterposition: CodeTable<Kampfrichterposition> = codeTable(
  [
    ['SCH', 'schiedsrichter', 'Schiedsrichter*in'],
    ['STA', 'starter', 'Starter*in'],
    ['ZRO', 'zielrichterobmann', 'Zielrichterobmann'],
    ['ZR', 'zielrichter', 'Zielrichter*in'],
    ['ZNO', 'zeitnehmerobmann', 'Zeitnehmerobmann'],
    ['ZN', 'zeitnehmer', 'Zeitnehmer*in'],
    ['RZN', 'reservezeitnehmer', 'Reservezeitnehmer*in'],
    ['SR', 'schwimmrichter', 'Schwimmrichter*in'],
    ['WRO', 'wenderichterobmann', 'Wenderichterobmann'],
    ['WR', 'wenderichter', 'Wenderichter*in'],
    ['AUS', 'auswerter', 'Auswerter*in'],
    ['SP', 'sprecher', 'Sprecher*in'],
    ['PKF', 'protokollfuehrer', 'Protokollführer*in'],
    ['STO', 'startordner', 'Startordner*in'],
    ['WKH', 'wettkampfhelfer', 'Wettkampfhelfer*in'],
    ['ASCH', 'assistenz-schiedsrichter', 'Assistenz-Schiedsrichter*in'],
    ['SIB', 'sicherheitsbeauftragter', 'Sicherheitsbeauftragte*r'],
    ['SAUF', 'streckenaufsicht', 'Streckenaufsicht'],
    ['VER', 'versorgungsstelle', 'Ordner Versorgungsstelle'],
    ['ZBV', 'sonstige', 'sonstige Kampfrichter*innen'],
  ],
  { SPR: 'SP' },
);

/** Gruppe, für die sich jemand als Kampfrichterin oder Kampfrichter meldet. */
export type Kampfrichtergruppe =
  'wettkampfrichter' | 'auswerter' | 'schiedsrichter' | 'sprecher' | `unbekannt:${string}`;
/** Gruppe, für die sich jemand als Kampfrichterin oder Kampfrichter meldet. */
export const Kampfrichtergruppe: CodeTable<Kampfrichtergruppe> = codeTable([
  ['WKR', 'wettkampfrichter', 'Wettkampfrichter*in'],
  ['AUS', 'auswerter', 'Auswerter*in'],
  ['SCH', 'schiedsrichter', 'Schiedsrichter*in'],
  ['SPR', 'sprecher', 'Sprecher*in'],
]);

/** Wofür ein Meldegeld erhoben wird. */
export type Meldegeldtyp =
  | 'pauschale-je-verein'
  | 'pauschale-je-meldung'
  | 'einzelmeldegeld'
  | 'staffelmeldegeld'
  | 'wettkampfmeldegeld'
  | 'mannschaftsmeldegeld'
  | 'teilnehmermeldegeld'
  | 'abschnittspauschale'
  | `unbekannt:${string}`;
/** Wofür ein Meldegeld erhoben wird. */
export const Meldegeldtyp: CodeTable<Meldegeldtyp> = codeTable([
  ['Meldegeldpauschale', 'pauschale-je-verein', 'Pauschale je Verein', 8],
  ['Meldegeldpauschale', 'pauschale-je-meldung', 'Pauschale je Meldung'],
  ['Einzelmeldegeld', 'einzelmeldegeld', 'je Einzelwettkampf'],
  ['Staffelmeldegeld', 'staffelmeldegeld', 'je Staffelwettkampf'],
  ['Wkmeldegeld', 'wettkampfmeldegeld', 'für einen bestimmten Wettkampf, geht den anderen vor'],
  ['Mannschaftmeldegeld', 'mannschaftsmeldegeld', 'für Mannschaftswettkämpfe'],
  ['Teilnehmermeldegeld', 'teilnehmermeldegeld', 'je Person mit mindestens einer Einzelmeldung', 8],
  ['Abschnittspauschale', 'abschnittspauschale', 'je Verein und gemeldetem Abschnitt', 8],
]);

/** Bahnlänge, auf der eine Pflichtzeit nachzuweisen ist. */
export type Nachweisbahn = '25' | '50' | 'freiwasser' | 'alle' | `unbekannt:${string}`;
/** Bahnlänge, auf der eine Pflichtzeit nachzuweisen ist. */
export const Nachweisbahn: CodeTable<Nachweisbahn> = codeTable([
  ['25', '25', 'nur 25 m'],
  ['50', '50', 'nur 50 m'],
  ['FW', 'freiwasser', 'Freiwasser'],
  ['AL', 'alle', 'alle Bahnlängen'],
]);

/** Startklasse im Para-Schwimmen für Freistil, Rücken und Schmetterling. */
export type Startklasse =
  | 'ohne'
  | 'S1'
  | 'S2'
  | 'S3'
  | 'S4'
  | 'S5'
  | 'S6'
  | 'S7'
  | 'S8'
  | 'S9'
  | 'S10'
  | 'S11'
  | 'S12'
  | 'S13'
  | 'S14'
  | `unbekannt:${string}`;
/** Startklasse im Para-Schwimmen für Freistil, Rücken und Schmetterling. */
export const Startklasse: CodeTable<Startklasse> = codeTable([
  ['AB', 'ohne', 'ohne Startklasse'],
  ['S1', 'S1', 'S1'],
  ['S2', 'S2', 'S2'],
  ['S3', 'S3', 'S3'],
  ['S4', 'S4', 'S4'],
  ['S5', 'S5', 'S5'],
  ['S6', 'S6', 'S6'],
  ['S7', 'S7', 'S7'],
  ['S8', 'S8', 'S8'],
  ['S9', 'S9', 'S9'],
  ['S10', 'S10', 'S10'],
  ['S11', 'S11', 'S11'],
  ['S12', 'S12', 'S12'],
  ['S13', 'S13', 'S13'],
  ['S14', 'S14', 'S14'],
]);

/** Startklasse im Para-Schwimmen für Brust. */
export type StartklasseBrust =
  | 'ohne'
  | 'SB1'
  | 'SB2'
  | 'SB3'
  | 'SB4'
  | 'SB5'
  | 'SB6'
  | 'SB7'
  | 'SB8'
  | 'SB9'
  | 'SB10'
  | 'SB11'
  | 'SB12'
  | 'SB13'
  | 'SB14'
  | `unbekannt:${string}`;
/** Startklasse im Para-Schwimmen für Brust. */
export const StartklasseBrust: CodeTable<StartklasseBrust> = codeTable([
  ['AB', 'ohne', 'ohne Startklasse'],
  ['SB1', 'SB1', 'SB1'],
  ['SB2', 'SB2', 'SB2'],
  ['SB3', 'SB3', 'SB3'],
  ['SB4', 'SB4', 'SB4'],
  ['SB5', 'SB5', 'SB5'],
  ['SB6', 'SB6', 'SB6'],
  ['SB7', 'SB7', 'SB7'],
  ['SB8', 'SB8', 'SB8'],
  ['SB9', 'SB9', 'SB9'],
  ['SB10', 'SB10', 'SB10'],
  ['SB11', 'SB11', 'SB11'],
  ['SB12', 'SB12', 'SB12'],
  ['SB13', 'SB13', 'SB13'],
  ['SB14', 'SB14', 'SB14'],
]);

/** Startklasse im Para-Schwimmen für Lagen. */
export type StartklasseLagen =
  | 'ohne'
  | 'SM1'
  | 'SM2'
  | 'SM3'
  | 'SM4'
  | 'SM5'
  | 'SM6'
  | 'SM7'
  | 'SM8'
  | 'SM9'
  | 'SM10'
  | 'SM11'
  | 'SM12'
  | 'SM13'
  | 'SM14'
  | `unbekannt:${string}`;
/** Startklasse im Para-Schwimmen für Lagen. */
export const StartklasseLagen: CodeTable<StartklasseLagen> = codeTable([
  ['AB', 'ohne', 'ohne Startklasse'],
  ['SM1', 'SM1', 'SM1'],
  ['SM2', 'SM2', 'SM2'],
  ['SM3', 'SM3', 'SM3'],
  ['SM4', 'SM4', 'SM4'],
  ['SM5', 'SM5', 'SM5'],
  ['SM6', 'SM6', 'SM6'],
  ['SM7', 'SM7', 'SM7'],
  ['SM8', 'SM8', 'SM8'],
  ['SM9', 'SM9', 'SM9'],
  ['SM10', 'SM10', 'SM10'],
  ['SM11', 'SM11', 'SM11'],
  ['SM12', 'SM12', 'SM12'],
  ['SM13', 'SM13', 'SM13'],
  ['SM14', 'SM14', 'SM14'],
]);
