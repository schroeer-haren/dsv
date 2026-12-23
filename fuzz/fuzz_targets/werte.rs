//! Jeder Werttyp liest beliebigen Text ohne Absturz, und was er anzeigt, liest er wieder.
#![no_main]

use std::fmt::{Debug, Display};
use std::str::FromStr;

use dsv::{Altersklasse, Betrag, Datum, Uhrzeit, Zeit};
use libfuzzer_sys::fuzz_target;

fn check<T: FromStr + Display + Debug + PartialEq>(text: &str) {
    if let Ok(value) = text.parse::<T>() {
        assert_eq!(value.to_string().parse::<T>().ok(), Some(value));
    }
}

fuzz_target!(|text: &str| {
    check::<Zeit>(text);
    check::<Datum>(text);
    check::<Uhrzeit>(text);
    check::<Betrag>(text);
    check::<Altersklasse>(text);
});
