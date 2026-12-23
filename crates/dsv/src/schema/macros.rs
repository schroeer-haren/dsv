//! Die Tabellensprache des Schemas.
//!
//! Die Makros reichen die Angaben der Tabelle unverändert an gewöhnliche Funktionen weiter.
//! Ein Tippfehler ist deshalb ein Fehler an seiner Stelle in der Tabelle und nicht im Makro.

/// Beschreibt Elemente der Norm und erzeugt je Element einen Zeilentyp.
///
/// Felder stehen in der Reihenfolge der Norm. Hinter einem Code-Typ schränken eckige
/// Klammern die Werte ein; der erste passende Eintrag gilt, seine Regeln sind die Methoden
/// von [`Allowed`]. Danach folgen Angaben, die Methoden von [`FieldDef`]:
///
/// - `required`: Pflichtfeld
/// - `none("0")`: Schreibweise der Norm für „keine Angabe“
/// - `default("N")`: Unterlassungswert, wenn das Feld leer ist
/// - `range(0..=99)`: zulässiger Zahlenbereich
/// - `since(Dsv8)`: Feld gibt es erst ab dieser Version
/// - `format(Nation)`: Form, die über den Datentyp hinausgeht, siehe [`Format`]
/// - `alias("SPR", "SP")`: abweichende Schreibweise, die mit Warnung gelesen wird
/// - `any_case`: Codes gelten beim Lesen auch in anderer Groß- und Kleinschreibung
macro_rules! elements {
    ($(
        $(#[doc = $element_doc:literal])+
        $element:literal as $row:ident, spec $spec:literal {
            $(
                $(#[doc = $field_doc:literal])+
                $field:ident: $name:literal
                    => $ty:ident $([$($code:ident $(.$rule:ident($($value:tt)*))*),+])?
                    $(, $option:ident $(($($argument:tt)*))?)*;
            )+
        }
    )+) => {
        $(
            $(#[doc = $element_doc])+
            #[derive(Debug)]
            pub(crate) struct $row<'a> {
                $(
                    $(#[doc = $field_doc])+
                    pub(crate) $field: Cell<'a, <$ty as FieldType>::Value<'a>>,
                )+
            }

            impl<'a> Row<'a> for $row<'a> {
                const DEF: &'static ElementDef = &ElementDef {
                    name: $element,
                    #[cfg(feature = "tooling")]
                    doc: concat!($($element_doc),+),
                    #[cfg(feature = "tooling")]
                    spec: $spec,
                    fields: &[$({
                        let field = FieldDef::new::<$ty>($name);
                        #[cfg(feature = "tooling")]
                        let field = field.doc(concat!($($field_doc),+));
                        field
                            $(.only(const { &[
                                $(Allowed::new($ty::code(&$ty::$code)) $(.$rule($($value)*))*),+
                            ] }))?
                            $(.$option($($($argument)*)?))*
                    }),+],
                };

                fn read<C: ReadCells<'a>>(cells: &mut C) -> Self {
                    $(let $field = cells.read::<$ty>();)+
                    Self { $($field),+ }
                }

                fn write<C: WriteCells>(&self, cells: &mut C) {
                    $(cells.write::<$ty>(&self.$field);)+
                }
            }
        )+
    };
}

/// Nennt die Zeilentypen einer Liste und macht daraus eine Aufzählung.
///
/// Gleich gebaute Elemente stehen so nur einmal in einer Tabelle und trotzdem in jeder Liste.
macro_rules! rows {
    ($(#[$attribute:meta])* enum $rows:ident { $($row:ident),+ $(,)? }) => {
        $(#[$attribute])*
        #[allow(clippy::enum_variant_names, reason = "die Varianten heißen wie ihre Zeilentypen")]
        #[derive(Debug)]
        pub(crate) enum $rows<'a> {
            $($row($row<'a>)),+
        }

        impl<'a> $rows<'a> {
            /// Liest die Zeile eines Elements; `None`, wenn es nicht zu dieser Liste gehört.
            pub(crate) fn read<C: ReadCells<'a>>(element: &str, cells: &mut C) -> Option<Self> {
                $(if element == $row::DEF.name {
                    return Some(Self::$row($row::read(cells)));
                })+
                None
            }

            /// Schreibt die Zeile, wie sie gelesen wurde.
            #[cfg(feature = "tooling")]
            pub(crate) fn write(&self, writer: &mut crate::format::RowWriter<'_>) {
                match self {
                    $(Self::$row(row) => writer.row(crate::diagnostic::Place::ROOT, row)),+
                }
            }

            /// Namen der Elemente, für den Vergleich mit den Listen.
            #[cfg(test)]
            pub(crate) const ELEMENTS: &'static [&'static str] = &[$($row::DEF.name),+];
        }
    };
}

/// Beschreibt die Codes der Norm: Code, Name, Name in JSON, Klartext.
///
/// Heißt ein Code ab einer Version etwas anderes, steht er zweimal da: zuerst mit `since`,
/// danach ohne. `tolerated` nennt eine abweichende Schreibweise aus echten Dateien; sie wird
/// gelesen, aber nie geschrieben.
macro_rules! codes {
    ($(
        $(#[doc = $doc:literal])+
        $name:ident {
            $($code:literal => $variant:ident, $json:literal, $label:literal
                $(, since $since:ident)?;)+
            $(tolerated $alias:literal => $target:ident;)*
        }
    )+) => {$(
        $(#[doc = $doc])+
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(#[doc = $label] $variant,)+
            /// Ein Code, den diese Fassung nicht kennt, wie er in der Datei steht.
            Unbekannt(String),
        }

        #[allow(dead_code, reason = "`Klassentyp` ist intern und braucht nicht alles")]
        impl $name {
            /// Der Code, wie er in der Datei steht.
            pub const fn code(&self) -> &str {
                match self {
                    $(Self::$variant => $code,)+
                    Self::Unbekannt(code) => code.as_str(),
                }
            }

            /// Der Name in JSON; bei einem unbekannten Code der Code selbst.
            pub(crate) fn json_name(&self) -> &str {
                match self {
                    $(Self::$variant => $json,)+
                    Self::Unbekannt(code) => code,
                }
            }

            /// Der deutsche Klartext; bei einem unbekannten Code der Code selbst.
            pub fn label(&self) -> &str {
                match self {
                    $(Self::$variant => $label,)+
                    Self::Unbekannt(code) => code,
                }
            }

            /// Deutet einen Code. Die Version zählt, weil derselbe Code Verschiedenes
            /// heißen kann.
            pub fn from_code(code: &str, version: Version) -> Self {
                let _ = version;
                match code {
                    $($code $(if version >= $since)? => Self::$variant,)+
                    $($alias => Self::$target,)*
                    _ => {
                        // Ein Code aus einer späteren Version behält seinen Namen; dass er hier
                        // nicht gilt, meldet die Feldprüfung.
                        $($(if code == $code && version < $since {
                            return Self::$variant;
                        })?)+
                        Self::Unbekannt(code.to_owned())
                    }
                }
            }

            /// Steht für ein leeres Feld. Es lässt sich nicht schreiben.
            pub(crate) const fn missing() -> Self {
                Self::Unbekannt(String::new())
            }
        }

        impl FieldType for $name {
            const KIND: &'static str = "Code";
            const CODES: &'static [Allowed] = &[
                $(Allowed::new($code)$(.since($since))?,)+
                $(Allowed::new($alias).tolerated(),)*
            ];
            #[cfg(feature = "tooling")]
            const CODE_TYPE: Option<&'static str> = Some(stringify!($name));
            type Value<'a> = Self;

            fn decode(raw: &str, version: Version) -> Option<Self> {
                Some(Self::from_code(raw, version))
            }

            fn encode(value: &Self, out: &mut String) {
                out.push_str(value.code());
            }

            fn conflict(value: &Self, version: Version) -> Option<DiagnosticCode> {
                if let Self::Unbekannt(code) = value {
                    // Leerraum am Rand fällt beim Schreiben weg: ` R` läse sich als `R`. Eine
                    // andere Schreibweise lehnt schon die Feldprüfung ab.
                    let code = crate::document::trim(code);
                    let known = <Self as FieldType>::CODES.iter().any(|known| known.code == code);
                    return known.then_some(DiagnosticCode::InvalidValue);
                }
                let is_same = Self::from_code(value.code(), version) == *value;
                (!is_same).then_some(DiagnosticCode::NotInVersion)
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    Self::Unbekannt(code) => {
                        serializer.collect_str(&format_args!("unbekannt:{code}"))
                    }
                    known => serializer.serialize_str(known.json_name()),
                }
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                crate::text_serde::deserialize(deserializer, stringify!($name), |text| match text {
                    $($json => Some(Self::$variant),)+
                    // Ein inzwischen bekannter Code bekommt hier seinen Namen.
                    _ => text
                        .strip_prefix("unbekannt:")
                        .map(|code| Self::from_code(code, Version::Dsv8)),
                })
            }
        }

        #[cfg(feature = "tooling")]
        impl ts_rs::TS for $name {
            type WithoutGenerics = Self;
            type OptionInnerType = Self;

            fn docs() -> Option<String> {
                Some(ts_rs::format_docs(&[$($doc),+]))
            }

            fn name(_: &ts_rs::Config) -> String {
                stringify!($name).to_owned()
            }

            fn inline(_: &ts_rs::Config) -> String {
                concat!($("'", $json, "' | ",)+ "`unbekannt:${string}`").to_owned()
            }
        }

        #[cfg(feature = "tooling")]
        impl crate::tooling::CodeTable for $name {
            const ROWS: &'static [crate::tooling::CodeRow] = &[$({
                let row = crate::tooling::CodeRow::new($code, $json, $label);
                $(let row = row.since($since);)?
                row
            }),+];
            const ALIASES: &'static [(&'static str, &'static str)] =
                &[$(($alias, Self::code(&Self::$target))),*];
        }
    )+};
}
