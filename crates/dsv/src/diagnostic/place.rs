use alloc::string::String;
use core::fmt::Write;

/// Eine Stelle im Modell, höchstens vier Ebenen tief.
///
/// Sie verbindet Zeile und Pfad: Beim Lesen merkt sich der [`Report`](super::Report) je
/// Zeile ihre Stelle, und eine Regel, die nur das Modell kennt, bekommt daraus die Zeile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Place {
    steps: [Option<(&'static str, Option<u32>)>; 4],
}

impl Place {
    /// Das Modell selbst.
    pub(crate) const ROOT: Self = Self { steps: [None; 4] };

    /// Ein Eintrag einer Liste.
    pub(crate) fn at(self, list: &'static str, index: usize) -> Self {
        // Mehr Einträge, als `u32` zählt, passen in keine Datei.
        self.push((list, Some(u32::try_from(index).unwrap_or(u32::MAX))))
    }

    /// Ein geschachtelter Wert.
    pub(crate) fn field(self, name: &'static str) -> Self {
        self.push((name, None))
    }

    fn push(mut self, step: (&'static str, Option<u32>)) -> Self {
        if let Some(free) = self.steps.iter_mut().find(|s| s.is_none()) {
            *free = Some(step);
        }
        self
    }

    fn parent(mut self) -> Self {
        if let Some(last) = self.steps.iter_mut().rev().find(|s| s.is_some()) {
            *last = None;
        }
        self
    }

    /// Der Pfad als Text. Ein `^` vor dem Feldnamen meint den Besitzer der Stelle.
    pub(crate) fn path(self, field: Option<&str>) -> Option<String> {
        if let Some(outer) = field.and_then(|f| f.strip_prefix('^')) {
            return self.parent().path(Some(outer));
        }
        let mut path = String::new();
        for (name, index) in self.steps.into_iter().flatten() {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(name);
            if let Some(index) = index {
                // Schreiben in einen String schlägt nicht fehl.
                let _ = write!(path, "[{index}]");
            }
        }
        if let Some(field) = field {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(field);
        }
        (!path.is_empty()).then_some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schreibt_pfade() {
        let start = Place::ROOT.at("personen", 3).at("starts", 0);
        let row = start.at("platzierungen", 1);
        assert_eq!(
            row.path(Some("platz")).as_deref(),
            Some("personen[3].starts[0].platzierungen[1].platz")
        );
        assert_eq!(row.path(Some("^endzeit")).as_deref(), Some("personen[3].starts[0].endzeit"));
        assert_eq!(row.path(Some("^^name")).as_deref(), Some("personen[3].name"));
        assert_eq!(Place::ROOT.path(Some("veranstalter")).as_deref(), Some("veranstalter"));
        assert_eq!(Place::ROOT.path(None), None);
    }
}
