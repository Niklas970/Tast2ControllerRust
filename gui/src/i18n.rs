//! The window's two languages.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_language(code: &str) {
    ENGLISH.store(code.eq_ignore_ascii_case("en"), Ordering::Relaxed);
}

pub(crate) fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// The German or the English text, whichever is chosen.
pub(crate) fn tr(de: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { de }
}
