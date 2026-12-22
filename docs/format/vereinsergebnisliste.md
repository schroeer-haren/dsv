<!-- Erzeugt von `cargo xtask generate`. Nicht von Hand ändern. -->

# Vereinsergebnisliste

Zeichen und Datentypen erklärt der [Überblick](README.md), die Klartexte der Codes stehen [hier](codes.md).

| Element                                 | Vorkommen         | Bedeutung                                                           |
| --------------------------------------- | ----------------- | ------------------------------------------------------------------- |
| [`ERZEUGER`](#erzeuger)                 | genau einmal      | Software, die die Datei geschrieben hat.                            |
| [`VERANSTALTUNG`](#veranstaltung)       | genau einmal      | Eckdaten der Veranstaltung.                                         |
| [`VERANSTALTER`](#veranstalter)         | genau einmal      | Veranstalter.                                                       |
| [`AUSRICHTER`](#ausrichter)             | genau einmal      | Ausrichter mit Ansprechperson.                                      |
| [`ABSCHNITT`](#abschnitt)               | mindestens einmal | Ein Wettkampfabschnitt.                                             |
| [`KAMPFGERICHT`](#kampfgericht)         | beliebig oft      | Ein Einsatz im Kampfgericht.                                        |
| [`WETTKAMPF`](#wettkampf)               | mindestens einmal | Ein Wettkampf.                                                      |
| [`WERTUNG`](#wertung)                   | mindestens einmal | Eine Wertung eines Wettkampfs.                                      |
| [`VEREIN`](#verein)                     | genau einmal      | Ein teilnehmender Verein.                                           |
| [`PERSON`](#person)                     | beliebig oft      | Eine Person des Vereins.                                            |
| [`PERSONENERGEBNIS`](#personenergebnis) | beliebig oft      | Einzelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile.  |
| [`PNZWISCHENZEIT`](#pnzwischenzeit)     | beliebig oft      | Zwischenzeit eines Einzelstarts.                                    |
| [`PNREAKTION`](#pnreaktion)             | beliebig oft      | Reaktionszeit eines Einzelstarts.                                   |
| [`STAFFEL`](#staffel)                   | beliebig oft      | Eine Staffel des Vereins.                                           |
| [`STAFFELPERSON`](#staffelperson)       | beliebig oft      | Ein Mitglied einer Staffel.                                         |
| [`STAFFELERGEBNIS`](#staffelergebnis)   | beliebig oft      | Staffelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile. |
| [`STZWISCHENZEIT`](#stzwischenzeit)     | beliebig oft      | Zwischenzeit einer Staffel.                                         |
| [`STABLOESE`](#stabloese)               | beliebig oft      | Ablösezeit in einer Staffel.                                        |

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

## ABSCHNITT

Ein Wettkampfabschnitt.

Vorkommen: mindestens einmal. Norm DSV8: S. 17, 27, 40.

| Nr. | Feld              | Datentyp         | Pflicht | Werte    | Bedeutung                                                                        |
| --: | ----------------- | ---------------- | ------- | -------- | -------------------------------------------------------------------------------- |
|   1 | `abschnittsnr`    | Zahl             | ja      | 0 bis 99 | Nummer des Abschnitts, maximal zweistellig.                                      |
|   2 | `abschnittsdatum` | Datum TT.MM.JJJJ | ja      |          | Datum, an dem der Abschnitt stattfindet. Übliche Form: `01.01.1900..`.           |
|   3 | `anfangszeit`     | Uhrzeit HH:MM    | ja      |          | Uhrzeit, zu der der Abschnitt beginnt.                                           |
|   4 | `relativeAngabe`  | Code             | –       | `J`, `N` | J, wenn die Uhrzeit den Abstand zum vorherigen Abschnitt angibt. Leer heißt `N`. |

## KAMPFGERICHT

Ein Einsatz im Kampfgericht.

Vorkommen: beliebig oft. Norm DSV8: S. 27, 40.

| Nr. | Feld                     | Datentyp                                              | Pflicht | Werte                                                                                                                                            | Bedeutung                                         |
| --: | ------------------------ | ----------------------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------- |
|   1 | `abschnittsnr`           | Zahl                                                  | ja      | 0 bis 99                                                                                                                                         | Nummer des Abschnitts.                            |
|   2 | `position`               | [Kampfrichterposition](codes.md#kampfrichterposition) | ja      | `SCH`, `STA`, `ZRO`, `ZR`, `ZNO`, `ZN`, `RZN`, `SR`, `WRO`, `WR`, `AUS`, `SP`, `PKF`, `STO`, `WKH`, `ASCH`, `SIB`, `SAUF`, `VER`, `ZBV`, `SPR` ² | Funktion im Kampfgericht.                         |
|   3 | `nameKampfrichter`       | Text                                                  | ja      |                                                                                                                                                  | Name und Vorname.                                 |
|   4 | `vereinDesKampfrichters` | Text                                                  | ja      |                                                                                                                                                  | Verein der Kampfrichterin oder des Kampfrichters. |

## WETTKAMPF

Ein Wettkampf.

Vorkommen: mindestens einmal. Norm DSV8: S. 12, 29, 42.

| Nr. | Feld                         | Datentyp                              | Pflicht | Werte                                                                   | Bedeutung                                                                         |
| --: | ---------------------------- | ------------------------------------- | ------- | ----------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
|   1 | `wettkampfnr`                | Zahl                                  | ja      | 0 bis 999                                                               | Nummer des Wettkampfes, maximal dreistellig.                                      |
|   2 | `wettkampfart`               | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N`                                            | Art des Wettkampfes.                                                              |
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
|   7 | `geschlecht`        | [Geschlecht](codes.md#geschlecht)     | –       | `M`, `W`, `D` (ab DSV8), `X`     | Geschlecht der Wertung; ohne Angabe gilt das Geschlecht des Wettkampfes.                |
|   8 | `wertungsname`      | Text                                  | ja      |                                  | Textliche Bezeichnung der Wertung.                                                      |

## VEREIN

Ein teilnehmender Verein.

Vorkommen: genau einmal. Norm DSV8: S. 30, 43.

| Nr. | Feld                   | Datentyp | Pflicht | Werte      | Bedeutung                                                                                                                  |
| --: | ---------------------- | -------- | ------- | ---------- | -------------------------------------------------------------------------------------------------------------------------- |
|   1 | `vereinsbezeichnung`   | Text     | ja      |            | Name des Vereins.                                                                                                          |
|   2 | `vereinskennzahl`      | Zahl     | ja      | 0 bis 9999 | Vierstellige Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen. Keine Angabe: `0`. Übliche Form: `0, 0001..9999`. |
|   3 | `landesschwimmverband` | Zahl     | ja      | 0 bis 99   | Kennzahl des Landesschwimmverbands; 0 bei ausländischen Vereinen, 99 bei Auswahlmannschaften. Übliche Form: `0..18, 99`.   |
|   4 | `nationenkuerzel`      | Text     | ja      |            | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`.                                                               |

## PERSON

Eine Person des Vereins.

Vorkommen: beliebig oft. Norm DSV8: S. 32.

| Nr. | Feld               | Datentyp                          | Pflicht | Werte         | Bedeutung                                                                        |
| --: | ------------------ | --------------------------------- | ------- | ------------- | -------------------------------------------------------------------------------- |
|   1 | `name`             | Text                              | ja      |               | Name und Vorname.                                                                |
|   2 | `dsvId`            | Zahl                              | ja      |               | DSV-Identifikationsnummer. Keine Angabe: `0`. Übliche Form: `0, 100000..999999`. |
|   3 | `veranstaltungsId` | Zahl                              | ja      |               | Kennung der Person innerhalb dieser Veranstaltung.                               |
|   4 | `geschlecht`       | [Geschlecht](codes.md#geschlecht) | ja      | `M`, `W`, `D` | Geschlecht.                                                                      |
|   5 | `jahrgang`         | Zahl                              | ja      | 1000 bis 9999 | Geburtsjahrgang, vierstellig.                                                    |
|   6 | `altersklasse`     | Zahl                              | –       | 0 bis 65535   | Altersklasse; die Norm beschreibt das Feld nicht.                                |
|   7 | `nationalitaet1`   | Text                              | –       |               | Erste Staatsangehörigkeit, WA-Nationenkürzel. Übliche Form: `GER, AUT, …`.       |
|   8 | `nationalitaet2`   | Text                              | –       |               | Zweite Staatsangehörigkeit, WA-Nationenkürzel. Übliche Form: `GER, AUT, …`.      |
|   9 | `nationalitaet3`   | Text                              | –       |               | Dritte Staatsangehörigkeit, WA-Nationenkürzel. Übliche Form: `GER, AUT, …`.      |

## PERSONENERGEBNIS

Einzelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile.

Vorkommen: beliebig oft. Norm DSV8: S. 32.

| Nr. | Feld                                | Datentyp                              | Pflicht | Werte                        | Bedeutung                                                                                     |
| --: | ----------------------------------- | ------------------------------------- | ------- | ---------------------------- | --------------------------------------------------------------------------------------------- |
|   1 | `veranstaltungsId`                  | Zahl                                  | ja      |                              | Kennung der Person innerhalb dieser Veranstaltung.                                            |
|   2 | `wettkampfnr`                       | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                                                                       |
|   3 | `wettkampfart`                      | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                                                                          |
|   4 | `wertungsId`                        | Zahl                                  | ja      |                              | Kennung der Wertung innerhalb dieser Veranstaltung.                                           |
|   5 | `platz`                             | Zahl                                  | ja      |                              | Erreichter Platz; bei gesetztem Grund der Nichtwertung muss hier 0 stehen. Keine Angabe: `0`. |
|   6 | `endzeit`                           | Zeit HH:MM:SS,hh                      | ja      |                              | Geschwommene Endzeit. Keine Angabe: `00:00:00,00`.                                            |
|   7 | `grundDerNichtwertung`              | [Nichtwertung](codes.md#nichtwertung) | –       | `DS`, `NA`, `AB`, `AU`, `ZU` | Grund, aus dem das Ergebnis nicht gewertet wird.                                              |
|   8 | `disqualifikationsbemerkung`        | Text                                  | –       |                              | Erläuterung zur Disqualifikation.                                                             |
|   9 | `erhoehtesNachtraeglichesMeldegeld` | [Enm](codes.md#enm)                   | –       | `E`, `F`, `N`                | Kennzeichen für erhöhtes oder nachträgliches Meldegeld.                                       |

## PNZWISCHENZEIT

Zwischenzeit eines Einzelstarts.

Vorkommen: beliebig oft. Norm DSV8: S. 33, 46.

| Nr. | Feld               | Datentyp                              | Pflicht | Werte                        | Bedeutung                                    |
| --: | ------------------ | ------------------------------------- | ------- | ---------------------------- | -------------------------------------------- |
|   1 | `veranstaltungsId` | Zahl                                  | ja      |                              | Kennung der Person, definiert in PNERGEBNIS. |
|   2 | `wettkampfnr`      | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                      |
|   3 | `wettkampfart`     | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                         |
|   4 | `distanz`          | Zahl                                  | ja      |                              | Zurückgelegte Strecke in Metern.             |
|   5 | `zwischenzeit`     | Zeit HH:MM:SS,hh                      | ja      |                              | Zwischenzeit bei dieser Distanz.             |

## PNREAKTION

Reaktionszeit eines Einzelstarts.

Vorkommen: beliebig oft. Norm DSV8: S. 33, 46.

| Nr. | Feld               | Datentyp                              | Pflicht | Werte                        | Bedeutung                                            |
| --: | ------------------ | ------------------------------------- | ------- | ---------------------------- | ---------------------------------------------------- |
|   1 | `veranstaltungsId` | Zahl                                  | ja      |                              | Kennung der Person, definiert in PNERGEBNIS.         |
|   2 | `wettkampfnr`      | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                              |
|   3 | `wettkampfart`     | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                                 |
|   4 | `art`              | Code                                  | –       | `-`, `+`                     | `-` vor dem Startsignal, `+` danach. Leer heißt `+`. |
|   5 | `reaktionszeit`    | Zeit HH:MM:SS,hh                      | ja      |                              | Gemessene Reaktionszeit.                             |

## STAFFEL

Eine Staffel des Vereins.

Vorkommen: beliebig oft. Norm DSV8: S. 34.

| Nr. | Feld                      | Datentyp                          | Pflicht | Werte      | Bedeutung                                                |
| --: | ------------------------- | --------------------------------- | ------- | ---------- | -------------------------------------------------------- |
|   1 | `nummerDerMannschaft`     | Zahl                              | ja      |            | Nummer der Mannschaft innerhalb des Vereins.             |
|   2 | `veranstaltungsIdStaffel` | Zahl                              | ja      |            | Kennung der Staffel innerhalb dieser Veranstaltung.      |
|   3 | `wertungsklasseTyp`       | [Klassentyp](codes.md#klassentyp) | ja      | `JG`, `AK` | Art der Wertungsklasse.                                  |
|   4 | `mindestJgAk`             | Jahrgang oder Altersklasse        | ja      |            | Untere Grenze des Jahrgangs oder der Altersklasse.       |
|   5 | `maximalJgAk`             | Jahrgang oder Altersklasse        | –       |            | Obere Grenze; ohne Angabe gilt der Wert von mindestJgAk. |

## STAFFELPERSON

Ein Mitglied einer Staffel.

Vorkommen: beliebig oft. Norm DSV8: S. 35, 48.

| Nr. | Feld                      | Datentyp                              | Pflicht | Werte                        | Bedeutung                                                                                     |
| --: | ------------------------- | ------------------------------------- | ------- | ---------------------------- | --------------------------------------------------------------------------------------------- |
|   1 | `veranstaltungsIdStaffel` | Zahl                                  | ja      |                              | Kennung der Staffel, definiert in STERGEBNIS.                                                 |
|   2 | `wettkampfnr`             | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                                                                       |
|   3 | `wettkampfart`            | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                                                                          |
|   4 | `name`                    | Text                                  | ja      |                              | Name und Vorname.                                                                             |
|   5 | `dsvId`                   | Zahl                                  | ja      |                              | Sechsstellige DSV-ID; 0 wenn unbekannt. Keine Angabe: `0`. Übliche Form: `0, 100000..999999`. |
|   6 | `startnummer`             | Zahl                                  | ja      | 0 bis 255                    | Startnummer innerhalb der Staffel.                                                            |
|   7 | `geschlecht`              | [Geschlecht](codes.md#geschlecht)     | ja      | `M`, `W`, `D`                | Geschlecht der Person.                                                                        |
|   8 | `jahrgang`                | Zahl                                  | ja      | 1000 bis 9999                | Vierstelliger Jahrgang.                                                                       |
|   9 | `altersklasse`            | Zahl                                  | –       | 0 bis 65535                  | Altersklasse; die Norm beschreibt das Feld nicht.                                             |
|  10 | `nationalitaet1`          | Text                                  | –       |                              | WA-Nationenkürzel. Übliche Form: `GER, AUT, …`.                                               |
|  11 | `nationalitaet2`          | Text                                  | –       |                              | Zweite Staatsangehörigkeit. Übliche Form: `GER, AUT, …`.                                      |
|  12 | `nationalitaet3`          | Text                                  | –       |                              | Dritte Staatsangehörigkeit. Übliche Form: `GER, AUT, …`.                                      |

## STAFFELERGEBNIS

Staffelergebnis in der Vereinsergebnisliste, je Wertung eine Zeile.

Vorkommen: beliebig oft. Norm DSV8: S. 35.

| Nr. | Feld                                | Datentyp                              | Pflicht | Werte                        | Bedeutung                                                                                     |
| --: | ----------------------------------- | ------------------------------------- | ------- | ---------------------------- | --------------------------------------------------------------------------------------------- |
|   1 | `veranstaltungsIdStaffel`           | Zahl                                  | ja      |                              | Kennung der Staffel innerhalb dieser Veranstaltung.                                           |
|   2 | `wettkampfnr`                       | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                                                                       |
|   3 | `wettkampfart`                      | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                                                                          |
|   4 | `wertungsId`                        | Zahl                                  | ja      |                              | Kennung der Wertung innerhalb dieser Veranstaltung.                                           |
|   5 | `platz`                             | Zahl                                  | ja      |                              | Erreichter Platz; bei gesetztem Grund der Nichtwertung muss hier 0 stehen. Keine Angabe: `0`. |
|   6 | `endzeit`                           | Zeit HH:MM:SS,hh                      | ja      |                              | Geschwommene Endzeit. Keine Angabe: `00:00:00,00`.                                            |
|   7 | `grundDerNichtwertung`              | [Nichtwertung](codes.md#nichtwertung) | –       | `DS`, `NA`, `AB`, `AU`, `ZU` | Grund, aus dem das Ergebnis nicht gewertet wird.                                              |
|   8 | `startnummerDisqualifiziert`        | Zahl                                  | –       | 0 bis 255                    | Startnummer der disqualifizierten Person; 0 bei allgemeinem Disqualifikationsgrund.           |
|   9 | `disqualifikationsbemerkung`        | Text                                  | –       |                              | Erläuterung zur Disqualifikation.                                                             |
|  10 | `erhoehtesNachtraeglichesMeldegeld` | [Enm](codes.md#enm)                   | –       | `E`, `F`, `N`                | Kennzeichen für erhöhtes oder nachträgliches Meldegeld.                                       |

## STZWISCHENZEIT

Zwischenzeit einer Staffel.

Vorkommen: beliebig oft. Norm DSV8: S. 36, 49.

| Nr. | Feld                      | Datentyp                              | Pflicht | Werte                        | Bedeutung                          |
| --: | ------------------------- | ------------------------------------- | ------- | ---------------------------- | ---------------------------------- |
|   1 | `veranstaltungsIdStaffel` | Zahl                                  | ja      |                              | Kennung der Staffel.               |
|   2 | `wettkampfnr`             | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.            |
|   3 | `wettkampfart`            | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.               |
|   4 | `startnummer`             | Zahl                                  | ja      | 0 bis 255                    | Startnummer innerhalb der Staffel. |
|   5 | `distanz`                 | Zahl                                  | ja      |                              | Zurückgelegte Strecke in Metern.   |
|   6 | `zwischenzeit`            | Zeit HH:MM:SS,hh                      | ja      |                              | Zwischenzeit bei dieser Distanz.   |

## STABLOESE

Ablösezeit in einer Staffel.

Vorkommen: beliebig oft. Norm DSV8: S. 37, 49.

| Nr. | Feld                      | Datentyp                              | Pflicht | Werte                        | Bedeutung                                                          |
| --: | ------------------------- | ------------------------------------- | ------- | ---------------------------- | ------------------------------------------------------------------ |
|   1 | `veranstaltungsIdStaffel` | Zahl                                  | ja      |                              | Kennung der Staffel.                                               |
|   2 | `wettkampfnr`             | Zahl                                  | ja      | 0 bis 999                    | Nummer des Wettkampfes.                                            |
|   3 | `wettkampfart`            | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z`, `F`, `E`, `A`, `N` | Art des Wettkampfes.                                               |
|   4 | `startnummer`             | Zahl                                  | ja      | 0 bis 255                    | Startnummer innerhalb der Staffel.                                 |
|   5 | `art`                     | Code                                  | –       | `-`, `+`                     | `-` für eine negative, `+` für eine positive Zeit. Leer heißt `+`. |
|   6 | `reaktionszeit`           | Zeit HH:MM:SS,hh                      | ja      |                              | Gemessene Ablösezeit.                                              |
