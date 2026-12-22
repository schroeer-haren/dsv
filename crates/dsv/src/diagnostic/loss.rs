use alloc::string::String;

/// Eine Angabe aus der gelesenen Datei, die nicht ins Modell passt.
///
/// Solange ein Modell Verluste führt, lässt es sich nicht schreiben. Wer die Angabe
/// geprüft und nachgetragen hat, entfernt den Eintrag ausdrücklich.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase", deny_unknown_fields))]
#[cfg_attr(feature = "tooling", derive(ts_rs::TS), ts(optional_fields))]
#[non_exhaustive]
pub struct Loss {
    /// Zeile der gelesenen Datei, ab 1.
    pub line: u32,
    /// Element der Norm, etwa `PNERGEBNIS`.
    pub element: String,
    /// Feld des Elements, etwa `endzeit`; fehlt, wenn die ganze Zeile entfiel.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub field: Option<String>,
    /// Der Rohtext des Felds oder der Zeile.
    pub value: String,
    /// Wo der Wert im Modell stünde.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub path: Option<String>,
    /// Sammeleintrag: Zahl weiterer Verluste ab dieser Zeile, die nicht einzeln aufgeführt
    /// sind. `value` ist dann leer.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub further: Option<u32>,
}
