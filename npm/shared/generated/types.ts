// Erzeugt von `cargo xtask generate`. Nicht von Hand ändern.
/* oxlint-disable typescript/no-namespace */
import type {
  Bahnlaenge,
  Zeitmessung,
  Technik,
  Ausuebung,
  Wettkampfart,
  Geschlecht,
  Bestenliste,
  Nichtwertung,
  Enm,
  Kampfrichterposition,
  Kampfrichtergruppe,
  Meldegeldtyp,
  Nachweisbahn,
  Startklasse,
  StartklasseBrust,
  StartklasseLagen,
} from './codes.js';

/** Kalendertag ohne Zeitzone. */
export type Datum = `${number}-${number}-${number}`;

/** Uhrzeit auf die Minute genau. */
export type Uhrzeit = `${number}:${number}`;

/**
 * Vierstellige Vereinskennzahl, auch mit führenden Nullen: Landesverbände haben Kennzahlen wie
 * `0100`. Eine Kennung, keine Menge; deshalb steht sie auch in JSON als Text.
 *
 * `0` heißt „keine“ und sagt dasselbe wie eine fehlende Angabe.
 */
export type Kennzahl = string;

/** Schwimmzeit, auf die Hundertstelsekunde genau. */
export type Zeit = number & { readonly __einheit: 'hundertstel' };

/** Geldbetrag in Euro, auf den Cent genau. */
export type Betrag = number & { readonly __einheit: 'cent' };

/** Länge eines Wettkampfs, bei Staffeln mit der Zahl der Teilnehmenden. */
export interface Strecke {
  /** Zahl der Teilnehmenden je Start; fehlt, wenn die Datei nichts angibt. */
  starter?: number;
  /** Strecke je Person in Metern; 0 steht für eine sonstige Strecke. */
  meter: number;
}

/** Altersklasse der Norm. */
export type Altersklasse = 'A' | 'B' | 'C' | 'D' | 'E' | 'J' | `${number}` | `${number}+`;

/** Wer in einer Wertung gewertet wird. */
export type Wertungsklasse =
  | { typ: 'offen' }
  | {
      typ: 'jahrgang';
      /** Ältester Jahrgang; fehlt bei „und älter“. */
      von?: number;
      /** Jüngster Jahrgang; fehlt bei „und jünger“. */
      bis?: number;
    }
  | {
      typ: 'altersklasse';
      /** Älteste Altersklasse; fehlt bei „und älter“. */
      von?: Altersklasse;
      /** Jüngste Altersklasse; fehlt bei „und jünger“. */
      bis?: Altersklasse;
    }
  | {
      typ: 'unbekannt';
      /** Code der Klassenart, sonst `JG` oder `AK`. */
      code: string;
      /** Untere Grenze. */
      von: string;
      /** Obere Grenze. */
      bis: string;
    };

/** Die Software, die eine Datei geschrieben hat. */
export interface Erzeuger {
  /** Name der Software. */
  software: string;
  /** Version der Software. */
  version: string;
  /** E-Mail-Adresse des Herstellers. */
  kontakt: string;
}

/** Eckdaten der Veranstaltung. */
export interface Veranstaltung {
  /** Name der Veranstaltung. */
  bezeichnung: string;
  /** Ort der Veranstaltung, nicht der Name des Bads. */
  ort: string;
  /** Bahnlänge des Wettkampfbeckens. */
  bahnlaenge: Bahnlaenge;
  /** Art der Zeitmessung. */
  zeitmessung: Zeitmessung;
}

/** Ansprechperson mit Anschrift. */
export interface Kontakt {
  /** Nachname, Vorname. */
  name: string;
  /** E-Mail-Adresse. */
  email: string;
  /** Straße und Hausnummer. */
  strasse?: string;
  /** Postleitzahl. */
  plz?: string;
  /** Ort. */
  ort?: string;
  /** Land als dreistelliges Nationenkürzel. */
  land?: string;
  /** Telefonnummer. */
  telefon?: string;
  /** Faxnummer. */
  fax?: string;
}

/** Ausrichter der Veranstaltung. */
export interface Ausrichter {
  /** Name des Vereins oder Verbands. */
  name: string;
  /** Ansprechperson. */
  kontakt: Kontakt;
}

/** Der Lauf, über den man sich für einen Wettkampf qualifiziert. */
export interface Qualifikation {
  /** Nummer des Wettkampfs. */
  nummer: number;
  /** Art des Wettkampfs; fehlt in manchen Dateien. */
  art?: Wettkampfart;
}

/** Eine Wertung innerhalb eines Wettkampfs. */
export interface Wertung {
  /** In der ganzen Veranstaltung eindeutige Kennung. */
  id: number;
  /** Wer gewertet wird. */
  klasse: Wertungsklasse;
  /** Geschlecht; nennt die Datei keins, das des Wettkampfs. */
  geschlecht: Geschlecht;
  /** Bezeichnung der Wertung. */
  name: string;
}

/** Nummer und Art zusammen: Dieselbe Nummer gibt es als Vorlauf und als Finale. */
export interface WettkampfKey {
  /** Nummer des Wettkampfs. */
  nummer: number;
  /** Art des Wettkampfs. */
  art: Wettkampfart;
}

/** Stabile Kennung eines Befunds. */
export type DiagnosticCode =
  | 'missing-required-field'
  | 'missing-element'
  | 'cardinality-violation'
  | 'mutually-exclusive-elements'
  | 'invalid-value'
  | 'unknown-code'
  | 'unlisted-code'
  | 'not-in-version'
  | 'unknown-element'
  | 'row-skipped'
  | 'data-lost'
  | 'not-in-listenart'
  | 'start-without-wertung'
  | 'dangling-reference'
  | 'ambiguous-reference'
  | 'duplicate-entry'
  | 'implausible-value'
  | 'contradictory-value'
  | 'swapped-bounds'
  | 'repeated-row'
  | 'open-age-class'
  | 'start-type-mismatch'
  | 'replaced-in-file-name'
  | 'conflicting-rows'
  | 'unknown-verein'
  | 'incomplete-relay'
  | 'conditional-field-required'
  | 'element-order-violation'
  | 'reference-before-target'
  | 'unexpected-line-ending'
  | 'unterminated-field-list'
  | 'unexpected-field-count'
  | 'element-after-comment'
  | 'malformed-comment'
  | 'unexpected-bom'
  | 'replacement-character'
  | 'too-many-diagnostics'
  | 'forbidden-character';

/** Wie schwer ein Befund wiegt. */
export type Severity = 'info' | 'warning' | 'error';

/**
 * Ein Befund beim Lesen, Prüfen oder Schreiben.
 *
 * Auswerten lässt er sich über `code` und die Angaben; der Wortlaut der Meldung darf sich
 * jederzeit ändern.
 */
export interface Diagnostic {
  /** Stabile Kennung, etwa `missing-required-field`. */
  code: DiagnosticCode;
  /** Schwere. Ein Fehler verhindert beim Schreiben die Datei. */
  severity: Severity;
  /** Ob die Angabe im Modell fehlt und deshalb unter `losses` steht. */
  dataLost: boolean;
  /** Zeile der gelesenen Datei, ab 1. */
  line?: number;
  /** Stelle im Modell, etwa `personen[3].starts[0].endzeit`. */
  path?: string;
  /** Element der Norm, etwa `PNERGEBNIS`. */
  element?: string;
  /** Feld des Elements, etwa `endzeit`. */
  field?: string;
  /**
   * Der beanstandete Wert, höchstens 200 Zeichen. Er stammt aus der Datei und kann Namen oder
   * DSV-IDs enthalten.
   */
  value?: string;
  /** Was erwartet war. */
  expected?: string;
}

/** Stabile Kennung eines Fehlers. */
export type DsvErrorCode =
  | 'empty'
  | 'not-dsv'
  | 'invalid-encoding'
  | 'unsupported-version'
  | 'unknown-listenart'
  | 'wrong-listenart'
  | 'too-large'
  | 'archive-damaged'
  | 'archive-encrypted'
  | 'archive-unsupported'
  | 'archive-nested'
  | 'archive-file-count'
  | 'archive-file-name'
  | 'invalid-list'
  | 'not-packable'
  | 'no-element'
  | 'unknown-field'
  | 'forbidden-character'
  | 'not-representable';

/**
 * Eine Angabe aus der gelesenen Datei, die nicht ins Modell passt.
 *
 * Solange ein Modell Verluste führt, lässt es sich nicht schreiben. Wer die Angabe
 * geprüft und nachgetragen hat, entfernt den Eintrag ausdrücklich.
 */
export interface Loss {
  /** Zeile der gelesenen Datei, ab 1. */
  line: number;
  /** Element der Norm, etwa `PNERGEBNIS`. */
  element: string;
  /** Feld des Elements, etwa `endzeit`; fehlt, wenn die ganze Zeile entfiel. */
  field?: string;
  /** Der Rohtext des Felds oder der Zeile. */
  value: string;
  /** Wo der Wert im Modell stünde. */
  path?: string;
  /**
   * Sammeleintrag: Zahl weiterer Verluste ab dieser Zeile, die nicht einzeln aufgeführt
   * sind. `value` ist dann leer.
   */
  further?: number;
}

/** Was eine Änderung bedeutet. */
export type ChangeKind = 'meaning-changed' | 'dropped' | 'input-needed';

/** Eine Stelle, an der sich die Versionen unterscheiden. */
export interface Change {
  /** Was zu tun ist. */
  kind: ChangeKind;
  /** Stelle im Modell, etwa `meldegelder[0].art`. */
  path: string;
  /**
   * Der Wert davor, wie er in JSON heißt. Fehlt bei `InputNeeded`: Dort steht er noch im
   * Modell.
   */
  before?: string;
  /** Der Wert danach; nur bei `MeaningChanged`. */
  after?: string;
}

/** Ausschreibung einer Veranstaltung: Termine, Wettkämpfe, Wertungen und Meldegelder. */
export interface Wettkampfdefinitionsliste {
  /** Die Listenart der Norm. */
  listenart: 'Wettkampfdefinitionsliste';
  /** Software, die die Datei geschrieben hat. */
  erzeuger: Erzeuger;
  /** Eckdaten der Veranstaltung. */
  veranstaltung: Veranstaltung;
  /** Schwimmhalle; zum Schreiben Pflicht. */
  schwimmhalle?: Wettkampfdefinitionsliste.Schwimmhalle;
  /**
   * Wo die Ausschreibung im Netz steht. Freier Text: Manche Dateien nennen nur
   * `www.example.org`.
   */
  ausschreibungImNetz?: string;
  /** Name des Veranstalters. */
  veranstalter: string;
  /** Ausrichter; zum Schreiben Pflicht. */
  ausrichter?: Ausrichter;
  /** Wohin die Meldungen gehen; zum Schreiben Pflicht. */
  meldeadresse?: Kontakt;
  /** Ende der Meldefrist; zum Schreiben Pflicht. */
  meldeschluss?: Wettkampfdefinitionsliste.Meldeschluss;
  /** Konto für die Meldegelder. Schließt `lastschrift` aus. */
  bankverbindung?: Wettkampfdefinitionsliste.Bankverbindung;
  /** Ob die Meldegelder ausschließlich per Lastschrift eingezogen werden; ab DSV8. */
  lastschrift?: boolean;
  /** Hinweise, für die es kein eigenes Feld gibt. */
  besonderes?: string;
  /** Wann und wo Pflichtzeiten erreicht sein müssen. */
  nachweis?: Wettkampfdefinitionsliste.Nachweis;
  /** Abschnitte der Veranstaltung. */
  abschnitte: Array<Wettkampfdefinitionsliste.Abschnitt>;
  /** Wettkämpfe mit ihren Wertungen und Pflichtzeiten. */
  wettkaempfe: Array<Wettkampfdefinitionsliste.Wettkampf>;
  /** Was eine Meldung kostet. */
  meldegelder: Array<Wettkampfdefinitionsliste.Meldegeld>;
  /** Angaben der gelesenen Datei, die im Modell fehlen. */
  losses: Array<Loss>;
}

export namespace Wettkampfdefinitionsliste {
  /** Die Schwimmhalle mit ihrer Anschrift. */
  export interface Schwimmhalle {
    /** Name der Schwimmhalle. */
    name: string;
    /** Ort. */
    ort: string;
    /** Land als dreistelliges Nationenkürzel. */
    land: string;
    /** Straße und Hausnummer. */
    strasse?: string;
    /** Postleitzahl, mit führenden Nullen. */
    plz?: string;
    /** Telefonnummer. */
    telefon?: string;
    /** Faxnummer. */
    fax?: string;
    /** E-Mail-Adresse. */
    email?: string;
  }

  /** Ende der Meldefrist. */
  export interface Meldeschluss {
    /** Letzter Tag; zum Schreiben Pflicht. */
    datum?: Datum;
    /** Uhrzeit an diesem Tag; zum Schreiben Pflicht. */
    uhrzeit?: Uhrzeit;
  }

  /** Konto für die Meldegelder. */
  export interface Bankverbindung {
    /** IBAN. */
    iban: string;
    /** Name der Bank. */
    bank?: string;
    /** BIC. */
    bic?: string;
    /** Wem das Konto gehört. Erst ab DSV8, dort Pflicht. */
    kontoinhaber?: string;
  }

  /** Wann und auf welcher Bahn eine Pflichtzeit erreicht sein muss. */
  export interface Nachweis {
    /** Erster Tag; zum Schreiben Pflicht. */
    von?: Datum;
    /** Letzter Tag. */
    bis?: Datum;
    /** Bahnlänge, auf der Zeiten zählen. */
    bahnlaenge: Nachweisbahn;
  }

  /** Ein Abschnitt der Veranstaltung. */
  export interface Abschnitt {
    /** Nummer des Abschnitts. */
    nummer: number;
    /** Tag; zum Schreiben Pflicht. */
    datum?: Datum;
    /** Einlass. */
    einlass?: Uhrzeit;
    /** Beginn der Kampfrichtersitzung. */
    kampfrichtersitzung?: Uhrzeit;
    /** Beginn; zum Schreiben Pflicht. */
    anfangszeit?: Uhrzeit;
    /** Ob die drei Uhrzeiten den Abstand zum vorherigen Abschnitt angeben. */
    relativ: boolean;
  }

  /** Ein Wettkampf mit seinen Wertungen und Pflichtzeiten. */
  export interface Wettkampf {
    /** Nummer des Wettkampfs. */
    nummer: number;
    /** Art des Wettkampfs. */
    art: Wettkampfart;
    /** Nummer des Abschnitts. */
    abschnitt: number;
    /** Strecke, bei Staffeln mit der Zahl der Teilnehmenden. */
    strecke: Strecke;
    /** Schwimmart. */
    technik: Technik;
    /** Welcher Teil der Schwimmart geschwommen wird. */
    ausuebung: Ausuebung;
    /** Wer startet. */
    geschlecht: Geschlecht;
    /** Zuordnung für die Bestenlisten. */
    bestenliste: Bestenliste;
    /** Lauf, über den man sich qualifiziert. */
    qualifikation?: Qualifikation;
    /**
     * Kommentar in derselben Zeile der Datei, ohne die Klammern `(*` und `*)`. Die Norm hat kein
     * Feld für den Namen einer Sonderform; Programme schreiben ihn hierher. Geschrieben wird er
     * nur, wenn er dasteht; ein Semikolon und die Klammern selbst darf er nicht enthalten.
     */
    kommentar?: string;
    /** Wertungen dieses Wettkampfs. */
    wertungen: Array<Wertung>;
    /** Zeiten, die für einen Start nachzuweisen sind. */
    pflichtzeiten: Array<Wettkampfdefinitionsliste.Pflichtzeit>;
  }

  /** Eine Zeit, die für einen Start nachzuweisen ist. */
  export interface Pflichtzeit {
    /** Für wen sie gilt. */
    klasse: Wertungsklasse;
    /** Die nachzuweisende Zeit. */
    zeit: Zeit;
    /** Geschlecht, falls ein gemischter Wettkampf je Geschlecht andere Zeiten verlangt. */
    geschlecht?: Geschlecht;
  }

  /** Ein Posten der Meldegelder. */
  export interface Meldegeld {
    /** Wofür der Betrag erhoben wird. */
    art: Meldegeldtyp;
    /** Der Betrag. */
    betrag: Betrag;
    /** Nummer des Wettkampfs; Pflicht beim Wettkampfmeldegeld. */
    wettkampf?: number;
  }
}
/** Welche der beiden Ergebnisdateien ein Modell beschreibt. */
export type Ergebnisart = 'Wettkampfergebnisliste' | 'Vereinsergebnisliste';

/** Ergebnisse einer Veranstaltung: ein Protokoll oder die Ergebnisse eines Vereins. */
export interface Ergebnisliste {
  /** Welche der beiden Dateien es ist. */
  listenart: Ergebnisart;
  /** Software, die die Datei geschrieben hat. */
  erzeuger: Erzeuger;
  /** Eckdaten der Veranstaltung. */
  veranstaltung: Veranstaltung;
  /** Name des Veranstalters. */
  veranstalter: string;
  /** Ausrichter; zum Schreiben Pflicht. */
  ausrichter?: Ausrichter;
  /** Abschnitte der Veranstaltung. */
  abschnitte: Array<Ergebnisliste.Abschnitt>;
  /** Kampfgericht je Abschnitt. */
  kampfgericht: Array<Ergebnisliste.Kampfrichter>;
  /** Wettkämpfe mit ihren Wertungen. */
  wettkaempfe: Array<Ergebnisliste.Wettkampf>;
  /** Teilnehmende Vereine; in der Vereinsergebnisliste genau einer. */
  vereine: Array<Ergebnisliste.Verein>;
  /** Personen mit ihren Einzelstarts. */
  personen: Array<Ergebnisliste.Person>;
  /** Staffeln mit ihren Starts. */
  staffeln: Array<Ergebnisliste.Staffel>;
  /** Angaben der gelesenen Datei, die im Modell fehlen. */
  losses: Array<Loss>;
}

export namespace Ergebnisliste {
  /** Ein Abschnitt der Veranstaltung. */
  export interface Abschnitt {
    /** Nummer des Abschnitts. */
    nummer: number;
    /** Tag; zum Schreiben Pflicht. */
    datum?: Datum;
    /** Beginn; zum Schreiben Pflicht. */
    anfangszeit?: Uhrzeit;
    /** Ob die Uhrzeit den Abstand zum vorherigen Abschnitt angibt. */
    relativ: boolean;
  }

  /** Ein Einsatz im Kampfgericht. */
  export interface Kampfrichter {
    /** Nummer des Abschnitts. */
    abschnitt: number;
    /** Aufgabe im Kampfgericht. */
    position: Kampfrichterposition;
    /** Nachname, Vorname. */
    name: string;
    /** Verein der Person. */
    verein: string;
  }

  /** Ein Wettkampf mit seinen Wertungen. */
  export interface Wettkampf {
    /** Nummer des Wettkampfs. */
    nummer: number;
    /** Art des Wettkampfs. */
    art: Wettkampfart;
    /** Nummer des Abschnitts. */
    abschnitt: number;
    /** Strecke, bei Staffeln mit der Zahl der Teilnehmenden. */
    strecke: Strecke;
    /** Schwimmart. */
    technik: Technik;
    /** Welcher Teil der Schwimmart geschwommen wird. */
    ausuebung: Ausuebung;
    /** Wer startet. */
    geschlecht: Geschlecht;
    /** Zuordnung für die Bestenlisten. */
    bestenliste: Bestenliste;
    /** Lauf, über den man sich qualifiziert. */
    qualifikation?: Qualifikation;
    /**
     * Kommentar in derselben Zeile der Datei, ohne die Klammern `(*` und `*)`. Die Norm hat kein
     * Feld für den Namen einer Sonderform; Programme schreiben ihn hierher. Geschrieben wird er
     * nur, wenn er dasteht; ein Semikolon und die Klammern selbst darf er nicht enthalten.
     */
    kommentar?: string;
    /** Wertungen dieses Wettkampfs. */
    wertungen: Array<Wertung>;
  }

  /** Ein teilnehmender Verein. */
  export interface Verein {
    /** Name des Vereins. */
    name: string;
    /** Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV. */
    kennzahl?: Kennzahl;
    /** Kennzahl des Landesschwimmverbands; zum Schreiben Pflicht. */
    landesverband?: number;
    /** Nationenkürzel. */
    nation: string;
  }

  /** Für welchen Verein eine Person oder Staffel startet. */
  export interface Vereinsbezug {
    /** Name des Vereins. */
    name: string;
    /** Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV. */
    kennzahl?: Kennzahl;
  }

  /** Eine Person mit ihren Einzelstarts. */
  export interface Person {
    /** Kennung innerhalb der Veranstaltung. */
    id: number;
    /** Nachname, Vorname. */
    name: string;
    /** DSV-ID; fehlt, wenn die Datei die vorgeschriebene `0` nennt. */
    dsvId?: number;
    /** Geschlecht. */
    geschlecht: Geschlecht;
    /** Geburtsjahrgang; zum Schreiben Pflicht. */
    jahrgang?: number;
    /** Altersklasse, vor allem bei Masters. */
    altersklasse?: number;
    /** Staatsangehörigkeiten als Nationenkürzel, höchstens drei. */
    nationen: Array<string>;
    /** Verein der Person. */
    verein: Ergebnisliste.Vereinsbezug;
    /** Einzelstarts; darf in der Vereinsergebnisliste leer sein. */
    starts: Array<Ergebnisliste.Start>;
  }

  /** Ein Einzelstart mit seinem Ergebnis. */
  export interface Start {
    /** Der geschwommene Wettkampf. */
    wettkampf: WettkampfKey;
    /** Endzeit; fehlt, wenn die Datei keine nennt. */
    endzeit?: Zeit;
    /** Grund, aus dem das Ergebnis nicht zählt. */
    nichtwertung?: Nichtwertung;
    /** Erläuterung zur Disqualifikation. */
    bemerkung?: string;
    /** Platz je Wertung; zum Schreiben mindestens einer. */
    platzierungen: Array<Ergebnisliste.Platzierung>;
    /** Kennzeichen zum erhöhten nachträglichen Meldegeld. */
    enm?: Enm;
    /** Zwischenzeiten in der Reihenfolge der Datei. */
    zwischenzeiten: Array<Ergebnisliste.Zwischenzeit>;
    /** Reaktionszeit am Start. */
    reaktion?: Ergebnisliste.Reaktion;
  }

  /** Platz in einer Wertung. */
  export interface Platzierung {
    /** Kennung der Wertung. */
    wertung: number;
    /** Platz; fehlt, wenn das Ergebnis nicht zählt. */
    platz?: number;
  }

  /** Eine Zwischenzeit. */
  export interface Zwischenzeit {
    /** Zurückgelegte Strecke in Metern. */
    meter: number;
    /** Zeit seit dem Start. */
    zeit: Zeit;
  }

  /** Reaktionszeit am Start. */
  export interface Reaktion {
    /** Abstand zum Startsignal. */
    zeit: Zeit;
    /** Ob der Start vor dem Signal lag. */
    vorSignal: boolean;
  }

  /** Eine Staffelmannschaft mit ihren Starts. */
  export interface Staffel {
    /** Kennung der Staffel. Im Protokoll ist sie nur je Wettkampf eindeutig. */
    id: number;
    /** Nummer der Mannschaft im Verein. */
    mannschaft: number;
    /** Verein der Staffel. */
    verein: Ergebnisliste.Vereinsbezug;
    /** Klasse der Staffel; gibt es nur in der Vereinsergebnisliste und ist dort Pflicht. */
    klasse?: Wertungsklasse;
    /** Starts der Staffel. */
    starts: Array<Ergebnisliste.Staffelstart>;
  }

  /** Ein Staffelstart mit seinem Ergebnis. */
  export interface Staffelstart {
    /** Der geschwommene Wettkampf. */
    wettkampf: WettkampfKey;
    /** Endzeit; fehlt, wenn die Datei keine nennt. */
    endzeit?: Zeit;
    /** Grund, aus dem das Ergebnis nicht zählt. */
    nichtwertung?: Nichtwertung;
    /** Erläuterung zur Disqualifikation. */
    bemerkung?: string;
    /** Platz je Wertung; zum Schreiben mindestens einer. */
    platzierungen: Array<Ergebnisliste.Platzierung>;
    /** Kennzeichen zum erhöhten nachträglichen Meldegeld. */
    enm?: Enm;
    /** Wer den Fehler gemacht hat; fehlt, wenn die Datei es nicht sagt. */
    disqualifiziert?: Ergebnisliste.Disqualifiziert;
    /** Wer geschwommen ist. */
    besetzung: Array<Ergebnisliste.Staffelschwimmer>;
    /** Zwischenzeiten in der Reihenfolge der Datei. */
    zwischenzeiten: Array<Ergebnisliste.Staffelzwischenzeit>;
    /** Ablösezeiten in der Reihenfolge der Datei. */
    abloesen: Array<Ergebnisliste.Abloese>;
  }

  /** Ein Mitglied einer Staffel. Die Datei verweist hier auf niemanden, sie nennt alle Angaben. */
  export interface Staffelschwimmer {
    /** Stelle in der Staffel, ab 1. */
    position: number;
    /** Nachname, Vorname. */
    name: string;
    /** DSV-ID; fehlt, wenn die Datei die vorgeschriebene `0` nennt. */
    dsvId?: number;
    /** Geschlecht. */
    geschlecht: Geschlecht;
    /** Geburtsjahrgang; zum Schreiben Pflicht. */
    jahrgang?: number;
    /** Altersklasse, vor allem bei Masters. */
    altersklasse?: number;
    /** Staatsangehörigkeiten als Nationenkürzel, höchstens drei. */
    nationen: Array<string>;
  }

  /** Eine Zwischenzeit einer Staffel. */
  export interface Staffelzwischenzeit {
    /** Stelle in der Staffel, ab 1. */
    position: number;
    /** Von der Staffel zurückgelegte Strecke in Metern. */
    meter: number;
    /** Zeit seit dem Start. */
    zeit: Zeit;
  }

  /** Eine Ablösezeit. */
  export interface Abloese {
    /** Stelle der ablösenden Person, ab 1. */
    position: number;
    /** Abstand zum Anschlag. */
    zeit: Zeit;
    /** Ob die Ablösung vor dem Anschlag lag. */
    vorSignal: boolean;
  }

  /** Wer den Fehler gemacht hat, der zur Disqualifikation führte. */
  export type Disqualifiziert = 'staffel' | number;
}
/** Die Meldung eines Vereins zu einer Veranstaltung. */
export interface Vereinsmeldeliste {
  /** Steht in JSON dabei, damit sich die Listen unterscheiden lassen. */
  listenart: 'Vereinsmeldeliste';
  /** Software, die die Datei geschrieben hat. */
  erzeuger: Erzeuger;
  /** Eckdaten der Veranstaltung. */
  veranstaltung: Veranstaltung;
  /** Abschnitte der Veranstaltung. */
  abschnitte: Array<Vereinsmeldeliste.Abschnitt>;
  /** Wettkämpfe der Veranstaltung, in der Reihenfolge, in der sie stattfinden. */
  wettkaempfe: Array<Vereinsmeldeliste.Wettkampf>;
  /** Der meldende Verein. */
  verein: Vereinsmeldeliste.Verein;
  /** Wer Fragen zur Meldung beantwortet. */
  ansprechpartner: Kontakt;
  /** Kampfrichter, die der Verein stellt. */
  kampfrichter: Array<Vereinsmeldeliste.Kampfrichter>;
  /** Trainer; Personen verweisen auf ihre Nummer. */
  trainer: Array<Vereinsmeldeliste.Trainer>;
  /** Alle Personen mit ihren Einzelstarts, auch wer nur in einer Staffel schwimmt. */
  personen: Array<Vereinsmeldeliste.Person>;
  /** Staffeln mit ihren Starts. */
  staffeln: Array<Vereinsmeldeliste.Staffel>;
  /** Angaben der gelesenen Datei, die im Modell fehlen. */
  losses: Array<Loss>;
}

export namespace Vereinsmeldeliste {
  /** Ein Abschnitt der Veranstaltung. */
  export interface Abschnitt {
    /** Nummer des Abschnitts. */
    nummer: number;
    /** Tag; zum Schreiben Pflicht. */
    datum?: Datum;
    /** Beginn; zum Schreiben Pflicht. */
    anfangszeit?: Uhrzeit;
    /** Ob die Uhrzeit den Abstand zum vorherigen Abschnitt angibt. */
    relativ: boolean;
  }

  /**
   * Ein Wettkampf, zu dem gemeldet werden kann.
   *
   * Starts nennen nur seine Nummer. Gemeldet wird zu Vorläufen und Entscheidungen; andere Arten
   * dürfen dastehen, nehmen aber keine Meldung an.
   */
  export interface Wettkampf {
    /** Nummer des Wettkampfs. */
    nummer: number;
    /** Art des Wettkampfs. */
    art: Wettkampfart;
    /** Nummer des Abschnitts. */
    abschnitt: number;
    /** Strecke; bei Staffeln gehört die Zahl der Teilnehmenden dazu. */
    strecke: Strecke;
    /** Schwimmart. */
    technik: Technik;
    /** Welcher Teil der Schwimmart geschwommen wird. */
    ausuebung: Ausuebung;
    /** Wer startet. */
    geschlecht: Geschlecht;
    /** Lauf, über den man sich qualifiziert. */
    qualifikation?: Qualifikation;
    /**
     * Kommentar in derselben Zeile der Datei, ohne die Klammern `(*` und `*)`. Die Norm hat kein
     * Feld für den Namen einer Sonderform; Programme schreiben ihn hierher. Geschrieben wird er
     * nur, wenn er dasteht; ein Semikolon und die Klammern selbst darf er nicht enthalten.
     */
    kommentar?: string;
  }

  /** Der meldende Verein. */
  export interface Verein {
    /** Name des Vereins. */
    name: string;
    /** Vereinskennzahl; fehlt bei Vereinen außerhalb des DSV. */
    kennzahl?: Kennzahl;
    /**
     * Kennzahl des Landesschwimmverbands: 1 bis 18, 99 für Auswahlmannschaften, 0 im Ausland.
     * Zum Schreiben Pflicht.
     */
    landesverband?: number;
    /** Nationenkürzel, etwa `GER`. */
    nation: string;
    /**
     * Ob der Verein dem Einzug per Lastschrift zustimmt. Gibt es ab DSV8; ohne Angabe heißt es
     * nein. In DSV7 lässt sich deshalb nur `true` nicht schreiben.
     */
    lastschrift?: boolean;
  }

  /** Eine Kampfrichterin oder ein Kampfrichter des Vereins. */
  export interface Kampfrichter {
    /** Laufende Nummer in der Datei. Fehlt sie, vergibt das Schreiben die nächste freie. */
    nummer?: number;
    /** Nachname, Vorname. */
    name: string;
    /** Kampfrichtergruppe, für die die Person ausgebildet ist. */
    gruppe: Kampfrichtergruppe;
    /** Geschlecht; gibt es ab DSV8. */
    geschlecht?: Geschlecht;
    /** Abschnitte, in denen die Person zur Verfügung steht. */
    einsaetze: Array<Vereinsmeldeliste.Einsatz>;
  }

  /** Ein Abschnitt, in dem jemand zur Verfügung steht. */
  export interface Einsatz {
    /** Nummer des Abschnitts. */
    abschnitt: number;
    /** Gewünschte Aufgabe. */
    wunsch?: Kampfrichterposition;
  }

  /** Eine Trainerin oder ein Trainer. */
  export interface Trainer {
    /** Nummer innerhalb dieser Meldung; Personen verweisen darauf. */
    nummer: number;
    /** Nachname, Vorname. */
    name: string;
    /** Geschlecht; gibt es ab DSV8. */
    geschlecht?: Geschlecht;
  }

  /** Eine gemeldete Person mit ihren Einzelstarts. */
  export interface Person {
    /** Kennung innerhalb dieser Meldung; Staffeln verweisen darauf. */
    id: number;
    /** Nachname, Vorname. */
    name: string;
    /** Sechsstellige DSV-ID. Ohne Angabe schreibt die Bibliothek die vorgeschriebene `0`. */
    dsvId?: number;
    /** Geschlecht. */
    geschlecht: Geschlecht;
    /** Geburtsjahrgang; zum Schreiben Pflicht. */
    jahrgang?: number;
    /** Altersklasse; die Norm beschreibt das Feld nicht. */
    altersklasse?: number;
    /** Nummer aus `trainer` der Meldung. */
    trainer?: number;
    /** Bis zu drei Nationenkürzel. */
    nationen: Array<string>;
    /** Startklassen im Para-Schwimmen. */
    handicap?: Vereinsmeldeliste.Handicap;
    /** Einzelstarts; leer, wenn die Person nur in Staffeln schwimmt. */
    starts: Array<Vereinsmeldeliste.Start>;
  }

  /** Startklassen im Para-Schwimmen. */
  export interface Handicap {
    /** Kennung beim Deutschen Behindertensportverband. */
    dbsId?: string;
    /** Kennung beim Internationalen Paralympischen Komitee. */
    ipcId?: string;
    /** Startklasse für Freistil, Rücken und Schmetterling. */
    startklasse: Startklasse;
    /** Startklasse für Brust. */
    brust: StartklasseBrust;
    /** Startklasse für Lagen. */
    lagen: StartklasseLagen;
    /** Ausnahmen der Klassifizierung, durch einzelne Leerzeichen getrennt, etwa `T A 3 12+`. */
    exceptions?: string;
  }

  /** Ein gemeldeter Einzelstart. */
  export interface Start {
    /** Nummer des Wettkampfs. */
    wettkampf: number;
    /** Gemeldete Zeit; fehlt bei einer Meldung ohne Zeit. */
    meldezeit?: Zeit;
  }

  /** Eine gemeldete Staffel. */
  export interface Staffel {
    /** Kennung der Staffel innerhalb dieser Meldung. */
    id: number;
    /** `1` für die erste Mannschaft des Vereins, `2` für die zweite. */
    mannschaft: number;
    /** Wertungsklasse, in der die Staffel startet. */
    klasse: Wertungsklasse;
    /** Bezeichnung der Staffel. */
    name?: string;
    /** Starts mit ihrer Besetzung. */
    starts: Array<Vereinsmeldeliste.Staffelstart>;
  }

  /** Ein gemeldeter Staffelstart. */
  export interface Staffelstart {
    /** Nummer des Wettkampfs. */
    wettkampf: number;
    /** Gemeldete Zeit; fehlt bei einer Meldung ohne Zeit. */
    meldezeit?: Zeit;
    /** Wer an welcher Stelle schwimmt; leer, wenn es noch nicht feststeht. */
    besetzung: Array<Vereinsmeldeliste.Staffelschwimmer>;
  }

  /** Eine Stelle in der Besetzung einer Staffel. */
  export interface Staffelschwimmer {
    /** Stelle in der Staffel, ab 1. */
    position: number;
    /** Kennung der Person. */
    person: number;
  }
}
