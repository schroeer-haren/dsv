//! Lesen stürzt nie ab, und die Befunde bleiben begrenzt.
#![no_main]

use dsv::Language;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    match dsv::read(data) {
        Ok(reading) => {
            assert!(reading.diagnostics.len() <= 3001);
            for diagnostic in &reading.diagnostics {
                assert!(!diagnostic.message(Language::De).is_empty());
                assert!(!diagnostic.message(Language::En).is_empty());
            }
        }
        Err(error) => assert!(!error.message(Language::De).is_empty()),
    }
});
