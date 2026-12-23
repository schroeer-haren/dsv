//! Browser-Hülle: reicht Bytes und JSON-Text an `dsv-bridge` weiter, sonst nichts.

use wasm_bindgen::prelude::wasm_bindgen;

/// Liest eine Datei.
#[wasm_bindgen]
pub fn read(data: &[u8], options: &str) -> String {
    dsv_bridge::read(data, options)
}

/// Prüft ein Modell.
#[wasm_bindgen]
pub fn check(liste: &str, options: &str) -> String {
    dsv_bridge::check(liste, options)
}

/// Prüft ein Modell und schreibt es.
#[wasm_bindgen]
pub fn write(liste: &str, options: &str) -> String {
    dsv_bridge::write(liste, options)
}

/// Bereitet ein Modell für eine andere Version vor.
#[wasm_bindgen]
pub fn convert(liste: &str, options: &str) -> String {
    dsv_bridge::convert(liste, options)
}

/// Packt eine geschriebene DSV8-Datei.
#[wasm_bindgen]
pub fn pack(name: &str, text: &str) -> String {
    dsv_bridge::pack(name, text)
}

/// Holt die Datei aus einer gepackten.
#[wasm_bindgen]
pub fn unpack(data: &[u8], options: &str) -> String {
    dsv_bridge::unpack(data, options)
}

/// Zerlegt eine Datei in Zeilen.
#[wasm_bindgen]
pub fn document(data: &[u8], options: &str) -> String {
    dsv_bridge::document(data, options)
}

/// Ändert Felder einer Datei.
#[wasm_bindgen]
pub fn document_set_fields(data: &[u8], edits: &str) -> String {
    dsv_bridge::document_set_fields(data, edits)
}
