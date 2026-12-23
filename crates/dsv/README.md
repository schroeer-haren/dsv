# dsv-schwimmen

Liest, prüft und schreibt DSV-Dateien des Deutschen Schwimm-Verbands in den Fassungen DSV7
und DSV8. Reines Rust, `no_std` mit `alloc`, ohne `unsafe`.

```rust
use dsv::Ergebnisliste;

# let bytes = include_bytes!("../../test/fixtures/synth/vereinsergebnis.dsv8");
let gelesen = dsv::read_as::<Ergebnisliste>(bytes)?;
for person in &gelesen.liste.personen {
    println!("{}: {} Starts", person.name, person.starts.len());
}
# Ok::<(), dsv::ReadError>(())
```

Stand: Version 2 entsteht gerade. Gelesen und geschrieben werden bisher die beiden
Ergebnislisten.
