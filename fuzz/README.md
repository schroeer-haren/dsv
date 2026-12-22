# Fuzzing

Vier Ziele, siehe `fuzz_targets/`. Startbestand sind die Dateien aus `test/fixtures`.

Gefahren wird auf GitHub (`.github/workflows/fuzz.yml`): wöchentlich, von Hand und bei einem Push
auf einen Zweig `fuzz/…`. Zeitplan und Start von Hand wirken erst, wenn die Datei auf dem
Standardzweig liegt; bis dahin genügt `git push origin HEAD:fuzz/<name>`.

Ein Fund liegt als Artefakt `fund-<ziel>` am Lauf. Wiederholen, mit Rust Nightly und `cargo-fuzz`:

```bash
cargo +nightly fuzz run -s none <ziel> <datei>
```

Jeder behobene Fund bekommt einen gewöhnlichen Test im Kern.
