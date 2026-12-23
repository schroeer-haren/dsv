<!-- Erzeugt von `cargo xtask generate`. Nicht von Hand ändern. -->

# Vereinsmeldeliste

Zeichen und Datentypen erklärt der [Überblick](README.md), die Klartexte der Codes stehen [hier](codes.md).

| Element                               | Vorkommen         | Bedeutung                                                                             |
| ------------------------------------- | ----------------- | ------------------------------------------------------------------------------------- |
| [`ERZEUGER`](#erzeuger)               | genau einmal      | Software, die die Datei geschrieben hat.                                              |
| [`VERANSTALTUNG`](#veranstaltung)     | genau einmal      | Eckdaten der Veranstaltung.                                                           |
| [`ABSCHNITT`](#abschnitt)             | mindestens einmal | Ein Wettkampfabschnitt.                                                               |
| [`WETTKAMPF`](#wettkampf)             | mindestens einmal | Ein Wettkampf, zu dem gemeldet wird; anders als sonst ohne Zuordnung zur Bestenliste. |
| [`VEREIN`](#verein)                   | genau einmal      | Der meldende Verein.                                                                  |
| [`ANSPRECHPARTNER`](#ansprechpartner) | genau einmal      | Wer die Meldung abgibt und Rückfragen beantwortet.                                    |
| [`KARIMELDUNG`](#karimeldung)         | beliebig oft      | Eine gemeldete Kampfrichterin oder ein gemeldeter Kampfrichter.                       |
| [`KARIABSCHNITT`](#kariabschnitt)     | beliebig oft      | Ein Abschnitt, in dem die gemeldete Person zur Verfügung steht.                       |
| [`TRAINER`](#trainer)                 | beliebig oft      | Eine Trainerin oder ein Trainer.                                                      |
| [`PNMELDUNG`](#pnmeldung)             | beliebig oft      | Eine gemeldete Person; auch wer nur in einer Staffel schwimmt.                        |
| [`HANDICAP`](#handicap)               | beliebig oft      | Startklassen im Para-Schwimmen.                                                       |
| [`STARTPN`](#startpn)                 | beliebig oft      | Meldung einer Person zu einem Wettkampf.                                              |
| [`STMELDUNG`](#stmeldung)             | beliebig oft      | Eine gemeldete Staffel.                                                               |
| [`STARTST`](#startst)                 | beliebig oft      | Meldung einer Staffel zu einem Wettkampf.                                             |
| [`STAFFELPERSON`](#staffelperson)     | beliebig oft      | Ein Mitglied einer gemeldeten Staffel; die Angaben zur Person stehen in `PNMELDUNG`.  |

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

## ABSCHNITT

Ein Wettkampfabschnitt.

Vorkommen: mindestens einmal. Norm DSV8: S. 17, 27, 40.

| Nr. | Feld              | Datentyp         | Pflicht | Werte    | Bedeutung                                                                        |
| --: | ----------------- | ---------------- | ------- | -------- | -------------------------------------------------------------------------------- |
|   1 | `abschnittsnr`    | Zahl             | ja      | 0 bis 99 | Nummer des Abschnitts, maximal zweistellig.                                      |
|   2 | `abschnittsdatum` | Datum TT.MM.JJJJ | ja      |          | Datum, an dem der Abschnitt stattfindet. Übliche Form: `01.01.1900..`.           |
|   3 | `anfangszeit`     | Uhrzeit HH:MM    | ja      |          | Uhrzeit, zu der der Abschnitt beginnt.                                           |
|   4 | `relativeAngabe`  | Code             | –       | `J`, `N` | J, wenn die Uhrzeit den Abstand zum vorherigen Abschnitt angibt. Leer heißt `N`. |

## WETTKAMPF

Ein Wettkampf, zu dem gemeldet wird; anders als sonst ohne Zuordnung zur Bestenliste.

Vorkommen: mindestens einmal. Norm DSV8: S. 18.

| Nr. | Feld                         | Datentyp                              | Pflicht | Werte                                                                   | Bedeutung                                                                         |
| --: | ---------------------------- | ------------------------------------- | ------- | ----------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
|   1 | `wettkampfnr`                | Zahl                                  | ja      | 0 bis 999                                                               | Nummer des Wettkampfes, maximal dreistellig.                                      |
|   2 | `wettkampfart`               | [Wettkampfart](codes.md#wettkampfart) | ja      | `V`, `Z` ¹, `F` ¹, `E`, `A` ¹, `N` ¹                                    | Art des Wettkampfes.                                                              |
|   3 | `abschnittsnr`               | Zahl                                  | ja      | 0 bis 99                                                                | Nummer des Abschnitts, in dem der Wettkampf stattfindet.                          |
|   4 | `anzahlStarter`              | Zahl                                  | –       | 0 bis 65535                                                             | Anzahl der Starter; bei Staffeln die Zahl der Teilnehmenden. Übliche Form: `1..`. |
|   5 | `einzelstrecke`              | Zahl                                  | ja      | 0 bis 25000                                                             | Strecke in Metern, 1 bis 25000, oder 0 für sonstige.                              |
|   6 | `technik`                    | [Technik](codes.md#technik)           | ja      | `F`, `R`, `B`, `S`, `L`, `X`                                            | Schwimmart.                                                                       |
|   7 | `ausuebung`                  | [Ausuebung](codes.md#ausuebung)       | ja      | `GL`, `BE`, `AR`, `ST`, `WE`, `GB`, `KB` (ab DSV8), `KR` (ab DSV8), `X` | Art der Ausübung.                                                                 |
|   8 | `geschlecht`                 | [Geschlecht](codes.md#geschlecht)     | ja      | `M`, `W`, `D` (ab DSV8), `X`                                            | Geschlecht der Teilnehmenden.                                                     |
|   9 | `qualifikationswettkampfnr`  | Zahl                                  | –       | 0 bis 999                                                               | Nummer des qualifizierenden Wettkampfes.                                          |
|  10 | `qualifikationswettkampfart` | [Wettkampfart](codes.md#wettkampfart) | –       | `V`, `Z`, `F`, `E`                                                      | Art des qualifizierenden Wettkampfes.                                             |

## VEREIN

Der meldende Verein.

Vorkommen: genau einmal. Norm DSV8: S. 19.

| Nr. | Feld                   | Datentyp | Pflicht | Werte      | Bedeutung                                                                                                                  |
| --: | ---------------------- | -------- | ------- | ---------- | -------------------------------------------------------------------------------------------------------------------------- |
|   1 | `vereinsbezeichnung`   | Text     | ja      |            | Name des Vereins.                                                                                                          |
|   2 | `vereinskennzahl`      | Zahl     | ja      | 0 bis 9999 | Vierstellige Vereinskennzahl; 0 bei nicht dem DSV angehörenden Vereinen. Keine Angabe: `0`. Übliche Form: `0, 0001..9999`. |
|   3 | `landesschwimmverband` | Zahl     | ja      | 0 bis 99   | Kennzahl des Landesschwimmverbands; 0 im Ausland, 99 bei Auswahlmannschaften. Übliche Form: `0..18, 99`.                   |
|   4 | `nationenkuerzel`      | Text     | ja      |            | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`.                                                               |
|   5 | `lastschrift`          | Code     | –       | `J`, `N`   | J, wenn der Verein eine Lastschrifterlaubnis erteilt hat. Leer heißt `N`. Ab DSV8.                                         |

## ANSPRECHPARTNER

Wer die Meldung abgibt und Rückfragen beantwortet.

Vorkommen: genau einmal. Norm DSV8: S. 19.

| Nr. | Feld      | Datentyp | Pflicht | Werte | Bedeutung                                                    |
| --: | --------- | -------- | ------- | ----- | ------------------------------------------------------------ |
|   1 | `name`    | Text     | ja      |       | Name und Vorname der Ansprechperson.                         |
|   2 | `strasse` | Text     | –       |       | Straße.                                                      |
|   3 | `plz`     | Text     | –       |       | Postleitzahl.                                                |
|   4 | `ort`     | Text     | –       |       | Ort.                                                         |
|   5 | `land`    | Text     | –       |       | WA-Nationenkürzel, dreistellig. Übliche Form: `GER, AUT, …`. |
|   6 | `telefon` | Text     | –       |       | Telefonnummer.                                               |
|   7 | `fax`     | Text     | –       |       | Faxnummer.                                                   |
|   8 | `email`   | Text     | ja      |       | E-Mail-Adresse.                                              |

## KARIMELDUNG

Eine gemeldete Kampfrichterin oder ein gemeldeter Kampfrichter.

Vorkommen: beliebig oft. Norm DSV8: S. 19.

| Nr. | Feld                 | Datentyp                                          | Pflicht | Werte                      | Bedeutung                                 |
| --: | -------------------- | ------------------------------------------------- | ------- | -------------------------- | ----------------------------------------- |
|   1 | `nummerKampfrichter` | Zahl                                              | ja      |                            | Laufende Nummer innerhalb dieser Meldung. |
|   2 | `name`               | Text                                              | ja      |                            | Name und Vorname.                         |
|   3 | `kampfrichtergruppe` | [Kampfrichtergruppe](codes.md#kampfrichtergruppe) | ja      | `WKR`, `AUS`, `SCH`, `SPR` | Gruppe, für die gemeldet wird.            |
|   4 | `geschlecht`         | [Geschlecht](codes.md#geschlecht)                 | –       | `M`, `W`, `D`              | Geschlecht der Person. Ab DSV8.           |

## KARIABSCHNITT

Ein Abschnitt, in dem die gemeldete Person zur Verfügung steht.

Vorkommen: beliebig oft. Norm DSV8: S. 21.

| Nr. | Feld                 | Datentyp                                              | Pflicht | Werte                                                                                                                     | Bedeutung                                                                              |
| --: | -------------------- | ----------------------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
|   1 | `nummerKampfrichter` | Zahl                                                  | ja      |                                                                                                                           | Nummer der Person aus `KARIMELDUNG`.                                                   |
|   2 | `abschnittsnummer`   | Zahl                                                  | ja      | 0 bis 99                                                                                                                  | Nummer des Abschnitts.                                                                 |
|   3 | `einsatzwunsch`      | [Kampfrichterposition](codes.md#kampfrichterposition) | –       | `SCH`, `STA`, `ZRO`, `ZR`, `ZNO`, `ZN`, `RZN`, `SR`, `WRO`, `WR`, `AUS`, `SP`, `PKF`, `STO`, `ASCH`, `SIB`, `SAUF`, `VER` | Gewünschte Aufgabe im Kampfgericht. `SPR` wird als `SP` gelesen, aber nie geschrieben. |

## TRAINER

Eine Trainerin oder ein Trainer.

Vorkommen: beliebig oft. Norm DSV8: S. 21.

| Nr. | Feld            | Datentyp                          | Pflicht | Werte         | Bedeutung                                 |
| --: | --------------- | --------------------------------- | ------- | ------------- | ----------------------------------------- |
|   1 | `nummerTrainer` | Zahl                              | ja      |               | Laufende Nummer innerhalb dieser Meldung. |
|   2 | `name`          | Text                              | ja      |               | Name und Vorname.                         |
|   3 | `geschlecht`    | [Geschlecht](codes.md#geschlecht) | –       | `M`, `W`, `D` | Geschlecht der Person. Ab DSV8.           |

## PNMELDUNG

Eine gemeldete Person; auch wer nur in einer Staffel schwimmt.

Vorkommen: beliebig oft. Norm DSV8: S. 22.

| Nr. | Feld               | Datentyp                          | Pflicht | Werte         | Bedeutung                                                                                     |
| --: | ------------------ | --------------------------------- | ------- | ------------- | --------------------------------------------------------------------------------------------- |
|   1 | `name`             | Text                              | ja      |               | Name und Vorname.                                                                             |
|   2 | `dsvId`            | Zahl                              | ja      |               | Sechsstellige DSV-ID; 0 wenn unbekannt. Keine Angabe: `0`. Übliche Form: `0, 100000..999999`. |
|   3 | `veranstaltungsId` | Zahl                              | ja      |               | Kennung der Person innerhalb dieser Veranstaltung.                                            |
|   4 | `geschlecht`       | [Geschlecht](codes.md#geschlecht) | ja      | `M`, `W`, `D` | Geschlecht der Person.                                                                        |
|   5 | `jahrgang`         | Zahl                              | ja      | 1000 bis 9999 | Vierstelliger Jahrgang.                                                                       |
|   6 | `altersklasse`     | Zahl                              | –       | 0 bis 65535   | Altersklasse; die Norm beschreibt das Feld nicht.                                             |
|   7 | `nummerTrainer`    | Zahl                              | –       |               | Nummer der Trainerin oder des Trainers aus `TRAINER`.                                         |
|   8 | `nationalitaet1`   | Text                              | –       |               | WA-Nationenkürzel; leer wenn unbekannt. Übliche Form: `GER, AUT, …`.                          |
|   9 | `nationalitaet2`   | Text                              | –       |               | Zweite Staatsangehörigkeit. Übliche Form: `GER, AUT, …`.                                      |
|  10 | `nationalitaet3`   | Text                              | –       |               | Dritte Staatsangehörigkeit. Übliche Form: `GER, AUT, …`.                                      |

## HANDICAP

Startklassen im Para-Schwimmen.

Vorkommen: beliebig oft. Norm DSV8: S. 22.

| Nr. | Feld               | Datentyp                                      | Pflicht | Werte                                                                                                         | Bedeutung                                                                                                    |
| --: | ------------------ | --------------------------------------------- | ------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
|   1 | `veranstaltungsId` | Zahl                                          | ja      |                                                                                                               | Kennung der Person aus `PNMELDUNG`.                                                                          |
|   2 | `dbsId`            | Text                                          | –       |                                                                                                               | Kennung beim Deutschen Behindertensportverband.                                                              |
|   3 | `ipcId`            | Text                                          | –       |                                                                                                               | Kennung beim Internationalen Paralympischen Komitee.                                                         |
|   4 | `startklasse`      | [Startklasse](codes.md#startklasse)           | ja      | `AB`, `S1`, `S2`, `S3`, `S4`, `S5`, `S6`, `S7`, `S8`, `S9`, `S10`, `S11`, `S12`, `S13`, `S14`                 | Startklasse für Freistil, Rücken und Schmetterling.                                                          |
|   5 | `startklasseBrust` | [StartklasseBrust](codes.md#startklassebrust) | ja      | `AB`, `SB1`, `SB2`, `SB3`, `SB4`, `SB5`, `SB6`, `SB7`, `SB8`, `SB9`, `SB10` ², `SB11`, `SB12`, `SB13`, `SB14` | Startklasse für Brust.                                                                                       |
|   6 | `startklasseLagen` | [StartklasseLagen](codes.md#startklasselagen) | ja      | `AB`, `SM1`, `SM2`, `SM3`, `SM4`, `SM5`, `SM6`, `SM7`, `SM8`, `SM9`, `SM10`, `SM11`, `SM12`, `SM13`, `SM14`   | Startklasse für Lagen.                                                                                       |
|   7 | `exceptions`       | Text                                          | –       |                                                                                                               | Ausnahmen der Klassifizierung nach der Liste des DBS, getrennt durch Leerzeichen. Übliche Form: `T A 3 12+`. |

## STARTPN

Meldung einer Person zu einem Wettkampf.

Vorkommen: beliebig oft. Norm DSV8: S. 23.

| Nr. | Feld               | Datentyp         | Pflicht | Werte     | Bedeutung                                                                                |
| --: | ------------------ | ---------------- | ------- | --------- | ---------------------------------------------------------------------------------------- |
|   1 | `veranstaltungsId` | Zahl             | ja      |           | Kennung der Person aus `PNMELDUNG`.                                                      |
|   2 | `wettkampfnummer`  | Zahl             | ja      | 0 bis 999 | Nummer des Wettkampfes.                                                                  |
|   3 | `meldezeit`        | Zeit HH:MM:SS,hh | –       |           | Gemeldete Zeit; 00:00:00,00 oder leer heißt ohne Meldezeit. Keine Angabe: `00:00:00,00`. |

## STMELDUNG

Eine gemeldete Staffel.

Vorkommen: beliebig oft. Norm DSV8: S. 23.

| Nr. | Feld                      | Datentyp                          | Pflicht | Werte      | Bedeutung                                                                               |
| --: | ------------------------- | --------------------------------- | ------- | ---------- | --------------------------------------------------------------------------------------- |
|   1 | `nummerDerMannschaft`     | Zahl                              | ja      |            | Laufende Nummer der Mannschaft des Vereins.                                             |
|   2 | `veranstaltungsIdStaffel` | Zahl                              | ja      |            | Kennung der Staffel innerhalb dieser Veranstaltung.                                     |
|   3 | `wertungsklasseTyp`       | [Klassentyp](codes.md#klassentyp) | ja      | `JG`, `AK` | Art der Wertungsklasse.                                                                 |
|   4 | `mindestJgAk`             | Jahrgang oder Altersklasse        | ja      |            | Kleinster Jahrgang oder größte Altersklasse; 0 für die offene Klasse.                   |
|   5 | `maximalJgAk`             | Jahrgang oder Altersklasse        | –       |            | Größter Jahrgang oder kleinste Altersklasse; ohne Angabe gilt der Wert von mindestJgAk. |
|   6 | `nameDerStaffel`          | Text                              | –       |            | Bezeichnung der Staffel.                                                                |

## STARTST

Meldung einer Staffel zu einem Wettkampf.

Vorkommen: beliebig oft. Norm DSV8: S. 24.

| Nr. | Feld                      | Datentyp         | Pflicht | Werte     | Bedeutung                                                                                |
| --: | ------------------------- | ---------------- | ------- | --------- | ---------------------------------------------------------------------------------------- |
|   1 | `veranstaltungsIdStaffel` | Zahl             | ja      |           | Kennung der Staffel aus `STMELDUNG`.                                                     |
|   2 | `wettkampfnummer`         | Zahl             | ja      | 0 bis 999 | Nummer des Wettkampfes.                                                                  |
|   3 | `meldezeit`               | Zeit HH:MM:SS,hh | –       |           | Gemeldete Zeit; 00:00:00,00 oder leer heißt ohne Meldezeit. Keine Angabe: `00:00:00,00`. |

## STAFFELPERSON

Ein Mitglied einer gemeldeten Staffel; die Angaben zur Person stehen in `PNMELDUNG`.

Vorkommen: beliebig oft. Norm DSV8: S. 24.

| Nr. | Feld                      | Datentyp | Pflicht | Werte     | Bedeutung                            |
| --: | ------------------------- | -------- | ------- | --------- | ------------------------------------ |
|   1 | `veranstaltungsIdStaffel` | Zahl     | ja      |           | Kennung der Staffel aus `STMELDUNG`. |
|   2 | `wettkampfnummer`         | Zahl     | ja      | 0 bis 999 | Nummer des Wettkampfes.              |
|   3 | `veranstaltungsId`        | Zahl     | ja      |           | Kennung der Person aus `PNMELDUNG`.  |
|   4 | `startnummer`             | Zahl     | ja      | 0 bis 255 | Startnummer innerhalb der Staffel.   |
