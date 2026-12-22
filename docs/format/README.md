# Formatreferenz

Was in einer DSV-Datei stehen darf: jedes Element und jedes Feld der vier Listenarten in DSV7
und DSV8, so wie die Bibliothek es prüft. Die Seiten entstehen aus dem Schema in
`crates/dsv/src/schema/`; nur dieser Überblick ist von Hand geschrieben. Verbindlich bleibt der
[DSV-Standard](https://www.dsv.de/de/service/formulare/schwimmen/) selbst.

| Seite                                                     | Inhalt                                      |
| --------------------------------------------------------- | ------------------------------------------- |
| [Wettkampfdefinitionsliste](wettkampfdefinitionsliste.md) | Ausschreibung                               |
| [Vereinsmeldeliste](vereinsmeldeliste.md)                 | Meldung eines Vereins                       |
| [Vereinsergebnisliste](vereinsergebnisliste.md)           | Ergebnisse eines Vereins                    |
| [Wettkampfergebnisliste](wettkampfergebnisliste.md)       | Protokoll mit den Ergebnissen aller Vereine |
| [Codes](codes.md)                                         | Alle Codes mit Klartext und Namen in JSON   |

## Aufbau einer Datei

- Jede Zeile enthält ein Element: `NAME:feld;feld;feld;`. Hinter jedem Feld steht ein
  Semikolon, auch hinter dem letzten und hinter einem leeren.
- Das erste Element ist `FORMAT:<Listenart>;<Version>;`, das letzte `DATEIENDE` ohne
  Doppelpunkt. Beide stehen genau einmal in jeder Datei und fehlen deshalb auf den Seiten.
- Kommentare stehen zwischen `(*` und `*)`.
- Geschrieben wird UTF-8 mit CRLF. Gelesen wird auch LF.

## Datentypen

| Datentyp                   | Schreibweise                                                              |
| -------------------------- | ------------------------------------------------------------------------- |
| Text                       | Beliebige Zeichen außer Semikolon und Zeilenumbruch                       |
| Zahl                       | Ziffern ohne Vorzeichen                                                   |
| Zeit HH:MM:SS,hh           | `00:01:02,45`                                                             |
| Datum TT.MM.JJJJ           | `10.01.2027`                                                              |
| Uhrzeit HH:MM              | `09:00`                                                                   |
| Betrag 0,00                | Euro und Cent mit Komma, `7,50`                                           |
| Jahrgang oder Altersklasse | `2012`; `A` bis `E`, `J`; Masters `25`, in Staffeln `100+`; `0` für offen |
| Code                       | Einer der Werte beim Feld                                                 |

## Zeichen in den Tabellen

- **¹** Die Tabelle der Norm nennt den Code an dieser Stelle nicht, setzt ihn aber anderswo oder
  in ihrem eigenen Beispiel voraus. Er wird gelesen und geschrieben, dazu gibt es einen Hinweis.
- **²** Die Norm erlaubt den Code hier nicht. Er wird mit einer Warnung gelesen und nie
  geschrieben. Das betrifft `SPR`, das echte Dateien und die Beispiele der Norm im Kampfgericht
  statt `SP` benutzen, und `SB10`, das in ihrer Liste der Startklassen für Brust fehlt.
- **ab DSV8** In einer DSV7-Datei ist die Angabe ein Fehler.
- **Keine Angabe** nennt die Schreibweise der Norm für einen Wert, den niemand kennt, etwa `0`
  bei der DSV-ID. Ein leeres Pflichtfeld ist dagegen ein Mangel.
