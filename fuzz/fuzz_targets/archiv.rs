//! Gepackte Dateien: Beliebige Bytes bringen den Leser weder zum Absturz noch über die Grenze,
//! und jeder Text, der sich packen lässt, kommt unverändert wieder heraus.
#![no_main]

use dsv::{PackedFile, ReadError, ReadOptions};
use libfuzzer_sys::fuzz_target;

const LIMIT: usize = 1 << 20;

fuzz_target!(|data: &[u8]| {
    let options = ReadOptions::new().max_unpacked_bytes(LIMIT);
    let _ = options.read(data);
    // Ein beliebiger Anfang ist selten ein Archiv.
    let _ = options.read([b"PK\x03\x04", data].concat());

    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let text = format!("FORMAT:Vereinsmeldeliste;8;\r\n{text}");
    let packed = PackedFile::new("a.DSV8", &text).unwrap();
    let unpacked = options.unpack(&packed.bytes).unwrap();
    assert_eq!((unpacked.name.as_deref(), &unpacked.text), (Some("a.DSV8"), &text));
    let ohne_namen = options.read(&packed.bytes).map(|mut reading| {
        reading.name = None;
        reading
    });
    assert_eq!(ohne_namen, options.read(&text));
    let short = ReadOptions::new().max_unpacked_bytes(text.len() - 1).read(&packed.bytes);
    assert_eq!(short, Err(ReadError::TooLarge { limit: text.len() - 1 }));
});
