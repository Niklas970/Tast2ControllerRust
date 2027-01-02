//! Colours: Rune's light or dark theme plus a selectable accent.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use rune::Color;
use rune::tok::{self, Theme};
use tast2controller::config::UiConfig;

/// (config name, German, English, hue, chroma)
pub(crate) const ACCENTS: &[(&str, &str, &str, f32, f32)] = &[
    ("", "Cyan", "Cyan", 212.0, 0.135),
    ("blue", "Blau", "Blue", 255.0, 0.15),
    ("violet", "Violett", "Violet", 300.0, 0.16),
    ("pink", "Pink", "Pink", 350.0, 0.17),
    ("orange", "Orange", "Orange", 60.0, 0.16),
    ("green", "Grün", "Green", 150.0, 0.16),
];

static ACCENT: AtomicU8 = AtomicU8::new(0);
static DARK: AtomicBool = AtomicBool::new(true);

/// Opaque grey for shapes that overlap themselves (translucent ones would show the overlaps).
pub(crate) fn solid() -> Color {
    rune::oklch(if DARK.load(Ordering::Relaxed) { 0.34 } else { 0.84 }, 0.008, 250.0)
}

fn hue() -> (f32, f32) {
    let a = ACCENTS.get(ACCENT.load(Ordering::Relaxed) as usize).unwrap_or(&ACCENTS[0]);
    (a.3, a.4)
}

pub(crate) fn accent_of(index: usize) -> Color {
    let a = &ACCENTS[index];
    rune::oklch(0.76, a.4, a.3)
}

pub(crate) fn accent() -> Color {
    let (h, c) = hue();
    rune::oklch(0.76, c, h)
}

pub(crate) fn accent_deep() -> Color {
    let (h, c) = hue();
    rune::oklch(0.55, c, h + 30.0)
}

pub(crate) fn on_accent() -> Color {
    let (h, _) = hue();
    rune::oklch(0.17, 0.03, h)
}

pub(crate) fn violet() -> Color {
    rune::oklch(0.68, 0.17, 300.0)
}

pub(crate) fn amber() -> Color {
    rune::oklch(0.76, 0.15, 75.0)
}

pub(crate) fn green() -> Color {
    rune::oklch(0.72, 0.17, 150.0)
}

/// Applies the chosen accent and returns the theme.
pub(crate) fn theme(ui: &UiConfig, system_dark: bool) -> Theme {
    let i = ACCENTS.iter().position(|a| a.0.eq_ignore_ascii_case(&ui.accent)).unwrap_or(0);
    ACCENT.store(i as u8, Ordering::Relaxed);
    let dark = match ui.theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => system_dark,
    };
    DARK.store(dark, Ordering::Relaxed);
    tok::theme(dark)
}
