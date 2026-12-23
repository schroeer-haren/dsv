//! Die Beispiele aus Abschnitt 8 des Entwurfs, wie ein Nutzer sie schreibt.

mod p1_ergebnisse;
mod p1_fehler;
mod p1_mangel_beheben;
mod p5_ohne_ausschreibung;
mod p5_vereinsmeldung;
mod p6_ausschreibung;
mod p6_vereinsergebnis;
mod p6_versionswechsel;

type Test = Result<(), Box<dyn std::error::Error>>;
