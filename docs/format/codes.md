<!-- Erzeugt von `cargo xtask generate`. Nicht von Hand ändern. -->

# Codes

Welche Codes ein Feld zulässt, steht beim Feld: Nicht jedes erlaubt alle. Die Spalte „In JSON“ nennt den Wert im Modell der JavaScript-Pakete.

## Bahnlaenge

Bahnlänge des Wettkampfbeckens.

| Code | Bedeutung          | In JSON      | Gilt  |
| ---- | ------------------ | ------------ | ----- |
| `16` | 16⅔ m              | `16`         | immer |
| `20` | 20 m               | `20`         | immer |
| `25` | 25 m               | `25`         | immer |
| `33` | 33⅓ m              | `33`         | immer |
| `50` | 50 m               | `50`         | immer |
| `FW` | Freiwasser         | `freiwasser` | immer |
| `X`  | sonstige Bahnlänge | `sonstige`   | immer |

## Zeitmessung

Art der Zeitmessung.

| Code              | Bedeutung                    | In JSON           | Gilt  |
| ----------------- | ---------------------------- | ----------------- | ----- |
| `HANDZEIT`        | Handzeit                     | `handzeit`        | immer |
| `AUTOMATISCH`     | automatische Zeitmessung     | `automatisch`     | immer |
| `HALBAUTOMATISCH` | halbautomatische Zeitmessung | `halbautomatisch` | immer |

## Technik

Schwimmart.

| Code | Bedeutung            | In JSON         | Gilt  |
| ---- | -------------------- | --------------- | ----- |
| `F`  | Freistil             | `freistil`      | immer |
| `R`  | Rücken               | `ruecken`       | immer |
| `B`  | Brust                | `brust`         | immer |
| `S`  | Schmetterling        | `schmetterling` | immer |
| `L`  | Lagen                | `lagen`         | immer |
| `X`  | beliebige Sonderform | `sonderform`    | immer |

## Ausuebung

Welcher Teil der Schwimmart geschwommen wird.

| Code | Bedeutung            | In JSON             | Gilt    |
| ---- | -------------------- | ------------------- | ------- |
| `GL` | ganze Lage           | `ganze-lage`        | immer   |
| `BE` | Beine                | `beine`             | immer   |
| `AR` | Arme                 | `arme`              | immer   |
| `ST` | Start                | `start`             | immer   |
| `WE` | Wende                | `wende`             | immer   |
| `GB` | Gleitübung           | `gleituebung`       | immer   |
| `KB` | Kicks Bauchlage      | `kicks-bauchlage`   | ab DSV8 |
| `KR` | Kicks Rückenlage     | `kicks-rueckenlage` | ab DSV8 |
| `X`  | beliebige Sonderform | `sonderform`        | immer   |

## Wettkampfart

Art eines Wettkampfs.

| Code | Bedeutung     | In JSON         | Gilt  |
| ---- | ------------- | --------------- | ----- |
| `V`  | Vorlauf       | `vorlauf`       | immer |
| `Z`  | Zwischenlauf  | `zwischenlauf`  | immer |
| `F`  | Finale        | `finale`        | immer |
| `E`  | Entscheidung  | `entscheidung`  | immer |
| `A`  | Ausschwimmen  | `ausschwimmen`  | immer |
| `N`  | Nachschwimmen | `nachschwimmen` | immer |

## Geschlecht

Geschlecht einer Person, eines Wettkampfs oder einer Wertung.

| Code | Bedeutung | In JSON     | Gilt  |
| ---- | --------- | ----------- | ----- |
| `M`  | männlich  | `maennlich` | immer |
| `W`  | weiblich  | `weiblich`  | immer |
| `D`  | divers    | `divers`    | immer |
| `X`  | gemischt  | `gemischt`  | immer |

## Bestenliste

Zuordnung für die Auswertung der Bestenlisten.

| Code | Bedeutung                | In JSON       | Gilt  |
| ---- | ------------------------ | ------------- | ----- |
| `SW` | Jugend und offene Klasse | `standard`    | immer |
| `EW` | vereinfachter Wettkampf  | `vereinfacht` | immer |
| `PA` | Para-Schwimmen           | `para`        | immer |
| `MS` | Masters                  | `masters`     | immer |
| `KG` | kindgerechter Wettkampf  | `kindgerecht` | immer |
| `XX` | andere                   | `andere`      | immer |

## Nichtwertung

Grund, aus dem ein Ergebnis nicht gewertet wird.

| Code | Bedeutung                | In JSON               | Gilt  |
| ---- | ------------------------ | --------------------- | ----- |
| `DS` | Disqualifikation         | `disqualifikation`    | immer |
| `NA` | nicht am Start           | `nicht-am-start`      | immer |
| `AB` | vom Wettkampf abgemeldet | `abgemeldet`          | immer |
| `AU` | aufgegeben               | `aufgegeben`          | immer |
| `ZU` | Zeitüberschreitung       | `zeitueberschreitung` | immer |

## Enm

Kennzeichen zum erhöhten nachträglichen Meldegeld.

| Code | Bedeutung                              | In JSON         | Gilt  |
| ---- | -------------------------------------- | --------------- | ----- |
| `E`  | Norm erreicht                          | `norm-erreicht` | immer |
| `F`  | erhöhtes Meldegeld fällig              | `faellig`       | immer |
| `N`  | Norm nicht erreicht, aber nachgewiesen | `nachgewiesen`  | immer |

## Kampfrichterposition

Aufgabe im Kampfgericht.

| Code   | Bedeutung                   | In JSON                    | Gilt  |
| ------ | --------------------------- | -------------------------- | ----- |
| `SCH`  | Schiedsrichter*in           | `schiedsrichter`           | immer |
| `STA`  | Starter*in                  | `starter`                  | immer |
| `ZRO`  | Zielrichterobmann           | `zielrichterobmann`        | immer |
| `ZR`   | Zielrichter*in              | `zielrichter`              | immer |
| `ZNO`  | Zeitnehmerobmann            | `zeitnehmerobmann`         | immer |
| `ZN`   | Zeitnehmer*in               | `zeitnehmer`               | immer |
| `RZN`  | Reservezeitnehmer*in        | `reservezeitnehmer`        | immer |
| `SR`   | Schwimmrichter*in           | `schwimmrichter`           | immer |
| `WRO`  | Wenderichterobmann          | `wenderichterobmann`       | immer |
| `WR`   | Wenderichter*in             | `wenderichter`             | immer |
| `AUS`  | Auswerter*in                | `auswerter`                | immer |
| `SP`   | Sprecher*in                 | `sprecher`                 | immer |
| `PKF`  | Protokollführer*in          | `protokollfuehrer`         | immer |
| `STO`  | Startordner*in              | `startordner`              | immer |
| `WKH`  | Wettkampfhelfer*in          | `wettkampfhelfer`          | immer |
| `ASCH` | Assistenz-Schiedsrichter*in | `assistenz-schiedsrichter` | immer |
| `SIB`  | Sicherheitsbeauftragte*r    | `sicherheitsbeauftragter`  | immer |
| `SAUF` | Streckenaufsicht            | `streckenaufsicht`         | immer |
| `VER`  | Ordner Versorgungsstelle    | `versorgungsstelle`        | immer |
| `ZBV`  | sonstige Kampfrichter*innen | `sonstige`                 | immer |

`SPR` wird als `SP` gelesen, aber nie geschrieben.

## Kampfrichtergruppe

Gruppe, für die sich jemand als Kampfrichterin oder Kampfrichter meldet.

| Code  | Bedeutung           | In JSON            | Gilt  |
| ----- | ------------------- | ------------------ | ----- |
| `WKR` | Wettkampfrichter*in | `wettkampfrichter` | immer |
| `AUS` | Auswerter*in        | `auswerter`        | immer |
| `SCH` | Schiedsrichter*in   | `schiedsrichter`   | immer |
| `SPR` | Sprecher*in         | `sprecher`         | immer |

## Meldegeldtyp

Wofür ein Meldegeld erhoben wird.

| Code                  | Bedeutung                                            | In JSON                | Gilt     |
| --------------------- | ---------------------------------------------------- | ---------------------- | -------- |
| `Meldegeldpauschale`  | Pauschale je Verein                                  | `pauschale-je-verein`  | ab DSV8  |
| `Meldegeldpauschale`  | Pauschale je Meldung                                 | `pauschale-je-meldung` | nur DSV7 |
| `Einzelmeldegeld`     | je Einzelstart                                       | `einzelmeldegeld`      | immer    |
| `Staffelmeldegeld`    | je Staffelstart                                      | `staffelmeldegeld`     | immer    |
| `Wkmeldegeld`         | für einen bestimmten Wettkampf, geht den anderen vor | `wettkampfmeldegeld`   | immer    |
| `Mannschaftmeldegeld` | für Mannschaftswettkämpfe                            | `mannschaftsmeldegeld` | immer    |
| `Teilnehmermeldegeld` | je Person mit mindestens einer Einzelmeldung         | `teilnehmermeldegeld`  | ab DSV8  |
| `Abschnittspauschale` | je Verein und gemeldetem Abschnitt                   | `abschnittspauschale`  | ab DSV8  |

## Nachweisbahn

Bahnlänge, auf der eine Pflichtzeit nachzuweisen ist.

| Code | Bedeutung       | In JSON      | Gilt  |
| ---- | --------------- | ------------ | ----- |
| `25` | nur 25 m        | `25`         | immer |
| `50` | nur 50 m        | `50`         | immer |
| `FW` | Freiwasser      | `freiwasser` | immer |
| `AL` | alle Bahnlängen | `alle`       | immer |

## Startklasse

Startklasse im Para-Schwimmen für Freistil, Rücken und Schmetterling.

| Code  | Bedeutung        | In JSON | Gilt  |
| ----- | ---------------- | ------- | ----- |
| `AB`  | ohne Startklasse | `ohne`  | immer |
| `S1`  | S1               | `S1`    | immer |
| `S2`  | S2               | `S2`    | immer |
| `S3`  | S3               | `S3`    | immer |
| `S4`  | S4               | `S4`    | immer |
| `S5`  | S5               | `S5`    | immer |
| `S6`  | S6               | `S6`    | immer |
| `S7`  | S7               | `S7`    | immer |
| `S8`  | S8               | `S8`    | immer |
| `S9`  | S9               | `S9`    | immer |
| `S10` | S10              | `S10`   | immer |
| `S11` | S11              | `S11`   | immer |
| `S12` | S12              | `S12`   | immer |
| `S13` | S13              | `S13`   | immer |
| `S14` | S14              | `S14`   | immer |

## StartklasseBrust

Startklasse im Para-Schwimmen für Brust.

| Code   | Bedeutung        | In JSON | Gilt  |
| ------ | ---------------- | ------- | ----- |
| `AB`   | ohne Startklasse | `ohne`  | immer |
| `SB1`  | SB1              | `SB1`   | immer |
| `SB2`  | SB2              | `SB2`   | immer |
| `SB3`  | SB3              | `SB3`   | immer |
| `SB4`  | SB4              | `SB4`   | immer |
| `SB5`  | SB5              | `SB5`   | immer |
| `SB6`  | SB6              | `SB6`   | immer |
| `SB7`  | SB7              | `SB7`   | immer |
| `SB8`  | SB8              | `SB8`   | immer |
| `SB9`  | SB9              | `SB9`   | immer |
| `SB10` | SB10             | `SB10`  | immer |
| `SB11` | SB11             | `SB11`  | immer |
| `SB12` | SB12             | `SB12`  | immer |
| `SB13` | SB13             | `SB13`  | immer |
| `SB14` | SB14             | `SB14`  | immer |

## StartklasseLagen

Startklasse im Para-Schwimmen für Lagen.

| Code   | Bedeutung        | In JSON | Gilt  |
| ------ | ---------------- | ------- | ----- |
| `AB`   | ohne Startklasse | `ohne`  | immer |
| `SM1`  | SM1              | `SM1`   | immer |
| `SM2`  | SM2              | `SM2`   | immer |
| `SM3`  | SM3              | `SM3`   | immer |
| `SM4`  | SM4              | `SM4`   | immer |
| `SM5`  | SM5              | `SM5`   | immer |
| `SM6`  | SM6              | `SM6`   | immer |
| `SM7`  | SM7              | `SM7`   | immer |
| `SM8`  | SM8              | `SM8`   | immer |
| `SM9`  | SM9              | `SM9`   | immer |
| `SM10` | SM10             | `SM10`  | immer |
| `SM11` | SM11             | `SM11`  | immer |
| `SM12` | SM12             | `SM12`  | immer |
| `SM13` | SM13             | `SM13`  | immer |
| `SM14` | SM14             | `SM14`  | immer |

## Klassentyp

Art der Grenzen einer Wertungsklasse; im Modell steht sie in `Wertungsklasse`.

| Code | Bedeutung    | In JSON        | Gilt  |
| ---- | ------------ | -------------- | ----- |
| `JG` | Jahrgang     | `jahrgang`     | immer |
| `AK` | Altersklasse | `altersklasse` | immer |
