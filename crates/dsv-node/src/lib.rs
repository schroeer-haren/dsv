//! Node.js-Hülle: reicht Bytes und JSON-Text an `dsv-bridge` weiter, sonst nichts.
//!
//! Ein `panic` wird abgefangen und in JavaScript geworfen; der Prozess läuft weiter.

use napi_derive::napi;

/// Liest eine Datei.
#[napi(catch_unwind)]
pub fn read(data: &[u8], options: String) -> String {
    dsv_bridge::read(data, &options)
}

/// Prüft ein Modell.
#[napi(catch_unwind)]
pub fn check(liste: String, options: String) -> String {
    dsv_bridge::check(&liste, &options)
}

/// Prüft ein Modell und schreibt es.
#[napi(catch_unwind)]
pub fn write(liste: String, options: String) -> String {
    dsv_bridge::write(&liste, &options)
}

/// Bereitet ein Modell für eine andere Version vor.
#[napi(catch_unwind)]
pub fn convert(liste: String, options: String) -> String {
    dsv_bridge::convert(&liste, &options)
}

/// Packt eine geschriebene DSV8-Datei.
#[napi(catch_unwind)]
pub fn pack(name: String, text: String) -> String {
    dsv_bridge::pack(&name, &text)
}

/// Holt die Datei aus einer gepackten.
#[napi(catch_unwind)]
pub fn unpack(data: &[u8], options: String) -> String {
    dsv_bridge::unpack(data, &options)
}

/// Zerlegt eine Datei in Zeilen.
#[napi(catch_unwind)]
pub fn document(data: &[u8], options: String) -> String {
    dsv_bridge::document(data, &options)
}

/// Ändert Felder einer Datei.
#[napi(catch_unwind)]
pub fn document_set_fields(data: &[u8], edits: String) -> String {
    dsv_bridge::document_set_fields(data, &edits)
}
