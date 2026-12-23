<!-- Erzeugt von `cargo xtask generate`. Nicht von Hand ändern. -->

# Wettkampfdefinitionsliste

Zeichen und Datentypen erklärt der [Überblick](README.md), die Klartexte der Codes stehen [hier](codes.md).

| Element                                       | Vorkommen                 | Bedeutung                                                                                |
| --------------------------------------------- | ------------------------- | ---------------------------------------------------------------------------------------- |
| [`ERZEUGER`](#erzeuger)                       | genau einmal              | Software, die die Datei geschrieben hat.                                                 |
| [`VERANSTALTUNG`](#veranstaltung)             | genau einmal              | Eckdaten der Veranstaltung.                                                              |
| [`VERANSTALTUNGSORT`](#veranstaltungsort)     | genau einmal              | Schwimmhalle mit Anschrift.                                                              |
| [`AUSSCHREIBUNGIMNETZ`](#ausschreibungimnetz) | genau einmal              | Wo die Ausschreibung im Netz steht. Die Zeile muss da sein, auch wenn die Adresse fehlt. |
| [`VERANSTALTER`](#veranstalter)               | genau einmal              | Veranstalter.                                                                            |
| [`AUSRICHTER`](#ausrichter)                   | genau einmal              | Ausrichter mit Ansprechperson.                                                           |
| [`MELDEADRESSE`](#meldeadresse)               | genau einmal              | Wohin die Meldungen gehen.                                                               |
| [`MELDESCHLUSS`](#meldeschluss)               | genau einmal              | Ende der Meldefrist.                                                                     |
| [`BANKVERBINDUNG`](#bankverbindung)           | höchstens einmal          | Konto für die Meldegelder. Steht nicht zusammen mit `LASTSCHRIFT`.                       |
| [`LASTSCHRIFT`](#lastschrift)                 | höchstens einmal, ab DSV8 | Einzug der Meldegelder per Lastschrift. Steht nicht zusammen mit `BANKVERBINDUNG`.       |
| [`BESONDERES`](#besonderes)                   | höchstens einmal          | Hinweise, für die es kein eigenes Element gibt.                                          |
| [`NACHWEIS`](#nachweis)                       | höchstens einmal          | In welchem Zeitraum und auf welcher Bahn Pflichtzeiten erreicht sein müssen.             |
| [`ABSCHNITT`](#abschnitt)                     | mindestens einmal         | Ein Wettkampfabschnitt, hier auch mit Einlass und Kampfrichtersitzung.                   |
| [`WETTKAMPF`](#wettkampf)                     | mindestens einmal         | Ein Wettkampf.                                                                           |
| [`WERTUNG`](#wertung)                         | mindestens einmal         | Eine Wertung eines Wettkampfs.                                                           |
| [`PFLICHTZEIT`](#pflichtzeit)                 | beliebig oft              | Zeit, die für einen Start in einer Wertungsklasse nachzuweisen ist.                      |
| [`MELDEGELD`](#meldegeld)                     | mindestens einmal         | Ein Posten der Meldegelder.                                                              |

## ERZEUGER

Software, die die Datei geschrieben hat.

Vorkommen: genau einmal. Norm DSV8: S. 8, 17, 26, 39.

| Nr. | Feld       | Datentyp | Pflicht | Werte | Bedeutung                                |
| --: | ---------- | -------- | ------- | ----- | ---------------------------------------- |
|   1 | `software` | Text     | ja      |       | Name der erzeugenden Software.           |
|   2 | `version`  | Text     | ja      |       | Versionskennung der Software.            |
|   3 | `kontakt`  | Text     | ja      |       | E-Mail-Adresse des Software-Herstellers. |

## VERANSTALTUNG

Eckdaten der Veranstaltung.

Vorkommen: genau einmal. Norm DSV8: S. 8, 17, 26, 39.

| Nr. | Feld                        | Datentyp                            | Pflicht | Werte                                        | Bedeutung                       |
| --: | --------------------------- | ----------------------------------- | ------- | -------------------------------------------- | ------------------------------- |
|   1 | `veranstaltungsbezeichnung` | Text                                | ja      |                                              | Name der Veranstaltung.         |
|   2 | `veranstaltungsort`         | Text                                | ja      |                                              | Ort der Veranstaltung.          |
|   3 | `bahnlaenge`                | [Bahnlaenge](codes.md#bahnlaenge)   | ja      | `16`, `20`, `25`, `33`, `50`, `FW`, `X`      | Bahnlänge des Wettkampfbeckens. |
|   4 | `zeitmessung`               | [Zeitmessung](codes.md#zeitmessung) | ja      | `HANDZEIT`, `AUTOMATISCH`, `HALBAUTOMATISCH` | Art der Zeitmessung.            |

## VERANSTALTUNGSORT

Schwimmhalle mit Anschrift.

Vorkommen: genau einmal. Norm DSV8: S. 8.

| Nr. | Feld               | Datentyp | Pflicht | Werte | Bedeutung                                                    |
| --: | ------------------ | -------- | ------- | ----- | ------------------------------------------------------------ |
|   1 | `nameSchwimmhalle` | Text     | ja      |       | Name der Schwimmhalle.                                       |
|   2 | `strasse`          | Text     | –       |       | Straße.                                                      |
|   3 | `plz`              | Text     | –       |       | Postleitzahl.                                                |
|   4 | `ort`              | Text     | ja      |       | Ort.                                                         |
|   5 | `land`             | Text     | ja      |       | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`. |
|   6 | `telefon`          | Text     | –       |       | Telefonnummer.                                               |
|   7 | `fax`              | Text     | –       |       | Faxnummer.                                                   |
|   8 | `email`            | Text     | –       |       | E-Mail-Adresse.                                              |

## AUSSCHREIBUNGIMNETZ

Wo die Ausschreibung im Netz steht. Die Zeile muss da sein, auch wenn die Adresse fehlt.

Vorkommen: genau einmal. Norm DSV8: S. 9.

| Nr. | Feld              | Datentyp | Pflicht | Werte | Bedeutung                          |
| --: | ----------------- | -------- | ------- | ----- | ---------------------------------- |
|   1 | `internetadresse` | Text     | –       |       | Internetadresse der Ausschreibung. |

## VERANSTALTER

Veranstalter.

Vorkommen: genau einmal. Norm DSV8: S. 9, 26, 39.

| Nr. | Feld                   | Datentyp | Pflicht | Werte | Bedeutung               |
| --: | ---------------------- | -------- | ------- | ----- | ----------------------- |
|   1 | `nameDesVeranstalters` | Text     | ja      |       | Name des Veranstalters. |

## AUSRICHTER

Ausrichter mit Ansprechperson.

Vorkommen: genau einmal. Norm DSV8: S. 9, 27, 40.

| Nr. | Feld                 | Datentyp | Pflicht | Werte | Bedeutung                                                    |
| --: | -------------------- | -------- | ------- | ----- | ------------------------------------------------------------ |
|   1 | `nameDesAusrichters` | Text     | ja      |       | Name des Ausrichters.                                        |
|   2 | `name`               | Text     | ja      |       | Name und Vorname der Ansprechperson.                         |
|   3 | `strasse`            | Text     | –       |       | Straße.                                                      |
|   4 | `plz`                | Text     | –       |       | Postleitzahl.                                                |
|   5 | `ort`                | Text     | –       |       | Ort.                                                         |
|   6 | `land`               | Text     | –       |       | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`. |
|   7 | `telefon`            | Text     | –       |       | Telefonnummer.                                               |
|   8 | `fax`                | Text     | –       |       | Faxnummer.                                                   |
|   9 | `email`              | Text     | ja      |       | E-Mail-Adresse.                                              |

## MELDEADRESSE

Wohin die Meldungen gehen.

Vorkommen: genau einmal. Norm DSV8: S. 9.

| Nr. | Feld      | Datentyp | Pflicht | Werte | Bedeutung                                                    |
| --: | --------- | -------- | ------- | ----- | ------------------------------------------------------------ |
|   1 | `name`    | Text     | ja      |       | Name und Vorname der Person, die die Meldungen annimmt.      |
|   2 | `strasse` | Text     | –       |       | Straße.                                                      |
|   3 | `plz`     | Text     | –       |       | Postleitzahl.                                                |
|   4 | `ort`     | Text     | –       |       | Ort.                                                         |
|   5 | `land`    | Text     | –       |       | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`. |
|   6 | `telefon` | Text     | –       |       | Telefonnummer.                                               |
|   7 | `fax`     | Text     | –       |       | Faxnummer.                                                   |
|   8 | `email`   | Text     | ja      |       | E-Mail-Adresse.                                              |

## MELDESCHLUSS

Ende der Meldefrist.

Vorkommen: genau einmal. Norm DSV8: S. 9.

| Nr. | Feld      | Datentyp         | Pflicht | Werte | Bedeutung                   |
| --: | --------- | ---------------- | ------- | ----- | --------------------------- |
|   1 | `datum`   | Datum TT.MM.JJJJ | ja      |       | Datum des Meldeschlusses.   |
|   2 | `uhrzeit` | Uhrzeit HH:MM    | ja      |       | Uhrzeit des Meldeschlusses. |

## BANKVERBINDUNG

Konto für die Meldegelder. Steht nicht zusammen mit `LASTSCHRIFT`.

Vorkommen: höchstens einmal. Norm DSV8: S. 10.

| Nr. | Feld           | Datentyp | Pflicht | Werte | Bedeutung                                                        |
| --: | -------------- | -------- | ------- | ----- | ---------------------------------------------------------------- |
|   1 | `nameDerBank`  | Text     | –       |       | Name der Bank.                                                   |
|   2 | `iban`         | Text     | ja      |       | IBAN für die Überweisung der Meldegelder.                        |
|   3 | `bic`          | Text     | –       |       | BIC.                                                             |
|   4 | `kontoinhaber` | Text     | ja      |       | Name der Person oder des Vereins, dem das Konto gehört. Ab DSV8. |

## LASTSCHRIFT

Einzug der Meldegelder per Lastschrift. Steht nicht zusammen mit `BANKVERBINDUNG`.

Vorkommen: höchstens einmal, ab DSV8. Norm DSV8: S. 10.

| Nr. | Feld      | Datentyp | Pflicht | Werte    | Bedeutung                                                                                 |
| --: | --------- | -------- | ------- | -------- | ----------------------------------------------------------------------------------------- |
|   1 | `hinweis` | Code     | –       | `J`, `N` | J, wenn die Meldegelder ausschließlich per Lastschrift eingezogen werden. Leer heißt `N`. |

## BESONDERES

Hinweise, für die es kein eigenes Element gibt.

Vorkommen: höchstens einmal. Norm DSV8: S. 10.

| Nr. | Feld          | Datentyp | Pflicht | Werte | Bedeutung                                  |
| --: | ------------- | -------- | ------- | ----- | ------------------------------------------ |
|   1 | `anmerkungen` | Text     | ja      |       | Freier Text, etwa zu besonderen Wertungen. |

## NACHWEIS

In welchem Zeitraum und auf welcher Bahn Pflichtzeiten erreicht sein müssen.

Vorkommen: höchstens einmal. Norm DSV8: S. 10.

| Nr. | Feld          | Datentyp                              | Pflicht | Werte                  | Bedeutung                                                          |
| --: | ------------- | ------------------------------------- | ------- | ---------------------- | ------------------------------------------------------------------ |
|   1 | `nachweisVon` | Datum TT.MM.JJJJ                      | ja      |                        | Erster Tag, an dem eine nachgewiesene Zeit geschwommen sein darf.  |
|   2 | `nachweisBis` | Datum TT.MM.JJJJ                      | –       |                        | Letzter Tag, an dem eine nachgewiesene Zeit geschwommen sein darf. |
|   3 | `bahnlaenge`  | [Nachweisbahn](codes.md#nachweisbahn) | ja      | `25`, `50`, `FW`, `AL` | Bahnlänge, auf der nachgewiesene Zeiten zählen.                    |

## ABSCHNITT

Ein Wettkampfabschnitt, hier auch mit Einlass und Kampfrichtersitzung.

Vorkommen: mindestens einmal. Norm DSV8: S. 10.

| Nr. | Feld                  | Datentyp         | Pflicht | Werte    | Bedeutung                                                                                |
| --: | --------------------- | ---------------- | ------- | -------- | ---------------------------------------------------------------------------------------- |
|   1 | `abschnittsnr`        | Zahl             | ja      | 0 bis 99 | Nummer des Abschnitts, maximal zweistellig.                                              |
|   2 | `abschnittsdatum`     | Datum TT.MM.JJJJ | ja      |          | Datum, an dem der Abschnitt stattfindet. Übliche Form: `01.01.1900..`.                   |
|   3 | `einlass`             | Uhrzeit HH:MM    | –       |          | Uhrzeit des Einlasses.                                                                   |
|   4 | `kampfrichtersitzung` | Uhrzeit HH:MM    | –       |          | Uhrzeit der Kampfrichtersitzung.                                                         |
|   5 | `anfangszeit`         | Uhrzeit HH:MM    | ja      |          | Uhrzeit, zu der der Abschnitt beginnt.                                                   |
|   6 | `relativeAngabe`      | Code             | –       | `J`, `N` | J, wenn die drei Uhrzeiten den Abstand zum vorherigen Abschnitt angeben. Leer heißt `N`. |

## WETTKAMPF

Ein Wettkampf.

Vorkommen: mindestens einmal. Norm DSV8: S. 12, 29, 42.

| Nr. | Feld                         | Datentyp                              | Pflicht | Werte                                                                   | Bedeutung                                                                         |
| --: | ---------------------------- | ------------------------------------- | ------- | ----------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
|   1 | `wettkampfnr`                | Zahl                                  | ja      | 0 bis 999                                                               | Nummer des Wettkampfes, maximal dreistellig.                                      |
|   2 | `wettkampfart`               | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A` ¹, `N` ¹                                        | Art des Wettkampfes.                                                              |
|   3 | `abschnittsnr`               | Zahl                                  | ja      | 0 bis 99                                                                | Nummer des Abschnitts.                                                            |
|   4 | `anzahlStarter`              | Zahl                                  | –       | 0 bis 65535                                                             | Anzahl der Starter; bei Staffeln die Zahl der Teilnehmenden. Übliche Form: `1..`. |
|   5 | `einzelstrecke`              | Zahl                                  | ja      | 0 bis 25000                                                             | Strecke in Metern, 1 bis 25000, oder 0 für sonstige.                              |
|   6 | `technik`                    | [Technik](codes.md#technik)           | ja      | `F`, `R`, `B`, `S`, `L`, `X`                                            | Schwimmart.                                                                       |
|   7 | `ausuebung`                  | [Ausuebung](codes.md#ausuebung)       | ja      | `GL`, `BE`, `AR`, `ST`, `WE`, `GB`, `KB` (ab DSV8), `KR` (ab DSV8), `X` | Art der Ausübung.                                                                 |
|   8 | `geschlecht`                 | [Geschlecht](codes.md#geschlecht)     | ja      | `M`, `W`, `D` (ab DSV8), `X`                                            | Geschlecht der Teilnehmenden.                                                     |
|   9 | `zuordnungBestenliste`       | [Bestenliste](codes.md#bestenliste)   | ja      | `SW`, `EW`, `PA`, `MS`, `KG`, `XX`                                      | Zuordnung für Bestenlistenauswertungen.                                           |
|  10 | `qualifikationswettkampfnr`  | Zahl                                  | –       | 0 bis 999                                                               | Nummer des qualifizierenden Vor- oder Zwischenlaufs.                              |
|  11 | `qualifikationswettkampfart` | [Wettkampfart](codes.md#wettkampfart) | –       | `V`, `Z`, `F`, `E`                                                      | Art des qualifizierenden Wettkampfes.                                             |

## WERTUNG

Eine Wertung eines Wettkampfs.

Vorkommen: mindestens einmal. Norm DSV8: S. 14, 30, 43.

| Nr. | Feld                | Datentyp                              | Pflicht | Werte                            | Bedeutung                                                                               |
| --: | ------------------- | ------------------------------------- | ------- | -------------------------------- | --------------------------------------------------------------------------------------- |
|   1 | `wettkampfnr`       | Zahl                                  | ja      | 0 bis 999                        | Nummer des Wettkampfes.                                                                 |
|   2 | `wettkampfart`      | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A` ¹, `N` ¹ | Art des Wettkampfes.                                                                    |
|   3 | `wertungsId`        | Zahl                                  | ja      |                                  | Veranstaltungsweit eindeutige Kennung der Wertung.                                      |
|   4 | `wertungsklasseTyp` | [Klassentyp](codes.md#klassentyp)     | ja      | `JG`, `AK`                       | Art der Wertungsklasse.                                                                 |
|   5 | `mindestJgAk`       | Jahrgang oder Altersklasse            | ja      |                                  | Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.                   |
|   6 | `maximalJgAk`       | Jahrgang oder Altersklasse            | –       |                                  | Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk. |
|   7 | `geschlecht`        | [Geschlecht](codes.md#geschlecht)     | –       | `M`, `W`, `D`, `X`               | Geschlecht der Wertung; ohne Angabe gilt das Geschlecht des Wettkampfes.                |
|   8 | `wertungsname`      | Text                                  | ja      |                                  | Textliche Bezeichnung der Wertung.                                                      |

## PFLICHTZEIT

Zeit, die für einen Start in einer Wertungsklasse nachzuweisen ist.

Vorkommen: beliebig oft. Norm DSV8: S. 14.

| Nr. | Feld                | Datentyp                              | Pflicht | Werte                            | Bedeutung                                                                               |
| --: | ------------------- | ------------------------------------- | ------- | -------------------------------- | --------------------------------------------------------------------------------------- |
|   1 | `wettkampfnr`       | Zahl                                  | ja      | 0 bis 999                        | Nummer des Wettkampfes, maximal dreistellig.                                            |
|   2 | `wettkampfart`      | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A` ¹, `N` ¹ | Art des Wettkampfes.                                                                    |
|   3 | `wertungsklasseTyp` | [Klassentyp](codes.md#klassentyp)     | ja      | `JG`, `AK`                       | Art der Wertungsklasse.                                                                 |
|   4 | `mindestJgAk`       | Jahrgang oder Altersklasse            | ja      |                                  | Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.                   |
|   5 | `maximalJgAk`       | Jahrgang oder Altersklasse            | –       |                                  | Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk. |
|   6 | `pflichtzeit`       | Zeit HH:MM:SS,hh                      | ja      |                                  | Die nachzuweisende Zeit.                                                                |
|   7 | `geschlecht`        | [Geschlecht](codes.md#geschlecht)     | –       | `M`, `W`, `D`                    | Geschlecht, für das die Pflichtzeit gilt; ohne Angabe gilt sie für alle.                |

## MELDEGELD

Ein Posten der Meldegelder.

Vorkommen: mindestens einmal. Norm DSV8: S. 15.

| Nr. | Feld           | Datentyp                              | Pflicht | Werte                                                                                                                                                               | Bedeutung                                                                                                                                   |
| --: | -------------- | ------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
|   1 | `meldegeldTyp` | [Meldegeldtyp](codes.md#meldegeldtyp) | ja      | `Meldegeldpauschale`, `Einzelmeldegeld`, `Staffelmeldegeld`, `Wkmeldegeld`, `Mannschaftmeldegeld`, `Teilnehmermeldegeld` (ab DSV8), `Abschnittspauschale` (ab DSV8) | Wofür der Betrag erhoben wird. Die Pauschale gilt in DSV7 je Meldung, ab DSV8 je Verein. Groß- und Kleinschreibung zählen beim Lesen nicht. |
|   2 | `betrag`       | Betrag 0,00                           | ja      |                                                                                                                                                                     | Betrag in Euro. Übliche Form: `0,00`.                                                                                                       |
|   3 | `wettkampfnr`  | Zahl                                  | –       | 0 bis 999                                                                                                                                                           | Nummer des Wettkampfes; Pflicht beim Meldegeld für einen einzelnen Wettkampf.                                                               |
