# Fuzzing

| Ziel       | Eingabe                      | Zusage                                                            |
| ---------- | ---------------------------- | ----------------------------------------------------------------- |
| `document` | beliebige Bytes              | bytegleich zurück; eine Änderung trifft nur ihr Feld              |
| `read`     | beliebige Bytes              | kein Absturz, begrenzte Befunde                                   |
| `write`    | beliebige Bytes, dann Modell | was sich schreiben lässt, liest sich gleich wieder                |
| `modell`   | frei gebaute Modelle         | abgelehnt, oder jede Angabe steht nach dem Lesen wieder im Modell |
| `archiv`   | beliebige Bytes und Texte    | kein Absturz, begrenzte Größe; gepackt und entpackt ist gleich    |
| `werte`    | beliebiger Text              | jeder Werttyp liest, was er anzeigt                               |

Startbestand sind die Dateien aus `test/fixtures`; `modell` und `werte` beginnen von selbst.

Gefahren wird auf GitHub (`.github/workflows/fuzz.yml`): wöchentlich, von Hand und bei einem Push
auf einen Zweig `fuzz/…`. Zeitplan und Start von Hand wirken erst, wenn die Datei auf dem
Standardzweig liegt; bis dahin genügt `git push origin HEAD:fuzz/<name>`.

Ein Fund liegt als Artefakt `fund-<ziel>` am Lauf. Wiederholen, mit `cargo-fuzz` und der Nightly aus `fuzz.yml`:

```bash
cargo +nightly fuzz run -s none <ziel> <datei>
```

Jeder behobene Fund bekommt einen gewöhnlichen Test im Kern.
