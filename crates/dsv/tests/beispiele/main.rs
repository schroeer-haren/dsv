//! Die Beispiele aus Abschnitt 8 des Entwurfs, wie ein Nutzer sie schreibt.
//!
//! Was spätere Pakete liefern, steht schon da, wird aber erst mit `--cfg pending`
//! übersetzt. Das Paket, das ein Beispiel erfüllt, nimmt die Bedingung heraus.

mod p1_ergebnisse;
mod p1_fehler;
mod p1_mangel_beheben;

#[cfg(pending)] // Paket P5
mod p5_vereinsmeldung;
#[cfg(pending)] // Paket P6
mod p6_ausschreibung;
#[cfg(pending)] // Paket P6
mod p6_versionswechsel;

type Test = Result<(), Box<dyn std::error::Error>>;
