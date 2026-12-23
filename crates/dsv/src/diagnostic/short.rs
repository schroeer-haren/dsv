use alloc::{borrow::Cow, format};

/// So viele Zeichen eines Werts stehen in `value`. Eine kaputte Zeile kann Megabytes haben.
pub(crate) const MAX_VALUE: usize = 200;

/// So viele Zeichen eines Werts stehen in einem Satz.
pub(super) const MAX_IN_MESSAGE: usize = 40;

/// Kürzt auf höchstens `max` Zeichen; das letzte ist dann „…“.
pub(crate) fn shorten(text: &str, max: usize) -> Cow<'_, str> {
    // Fast jeder Wert ist kurz, und ein Zeichen hat mindestens ein Byte.
    if text.len() <= max || text.chars().nth(max).is_none() {
        return Cow::Borrowed(text);
    }
    let end = text.char_indices().nth(max.saturating_sub(1)).map_or(0, |(at, _)| at);
    Cow::Owned(format!("{}…", text.get(..end).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kuerzt_nach_zeichen() {
        assert_eq!(shorten("äöü", 3), "äöü");
        assert_eq!(shorten("äöüß", 3), "äö…");
        assert_eq!(shorten("", 3), "");
    }
}
