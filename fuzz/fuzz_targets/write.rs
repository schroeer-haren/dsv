//! Was sich schreiben lässt, liest sich ohne Fehler und mit gleichem Modell.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(reading) = dsv::read(data) else {
        return;
    };
    let Ok(file) = dsv::write(&reading.liste, reading.version) else {
        return;
    };
    let again = dsv::read(file.text()).unwrap();
    assert!(!again.has_errors(), "{:?}\n{}", again.diagnostics, file.text());
    assert!(again.is_complete());
    assert_eq!(again.liste, reading.liste, "{}", file.text());
});
