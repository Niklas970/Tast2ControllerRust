//! The drawn keyboard and mouse: for binding keys and as the cheat sheet while playing.

use rune::tok::Theme;
use rune::{El, col, row};
use tast2controller::config::{Binding, Config, Profile};
use tast2controller::input::keys;

use crate::i18n::tr;
use crate::theme::*;
use crate::widgets::*;

/// (config name, caption, width in key units)
pub(crate) type Cap = (&'static str, &'static str, f32);

const KEYBOARD: &[&[Cap]] = &[
    &[("Escape", "Esc", 1.0), ("F1", "F1", 1.0), ("F2", "F2", 1.0), ("F3", "F3", 1.0), ("F4", "F4", 1.0), ("F5", "F5", 1.0), ("F6", "F6", 1.0), ("F7", "F7", 1.0), ("F8", "F8", 1.0), ("F9", "F9", 1.0), ("F10", "F10", 1.0), ("F11", "F11", 1.0), ("F12", "F12", 1.0)],
    &[("1", "1", 1.0), ("2", "2", 1.0), ("3", "3", 1.0), ("4", "4", 1.0), ("5", "5", 1.0), ("6", "6", 1.0), ("7", "7", 1.0), ("8", "8", 1.0), ("9", "9", 1.0), ("0", "0", 1.0), ("Backspace", "⌫", 2.0)],
    &[("Tab", "Tab", 1.5), ("Q", "Q", 1.0), ("W", "W", 1.0), ("E", "E", 1.0), ("R", "R", 1.0), ("T", "T", 1.0), ("Z", "Z", 1.0), ("U", "U", 1.0), ("I", "I", 1.0), ("O", "O", 1.0), ("P", "P", 1.0)],
    &[("CapsLock", "Caps", 1.75), ("A", "A", 1.0), ("S", "S", 1.0), ("D", "D", 1.0), ("F", "F", 1.0), ("G", "G", 1.0), ("H", "H", 1.0), ("J", "J", 1.0), ("K", "K", 1.0), ("L", "L", 1.0), ("Enter", "Enter", 2.0)],
    &[("LShift", "Shift", 2.25), ("Y", "Y", 1.0), ("X", "X", 1.0), ("C", "C", 1.0), ("V", "V", 1.0), ("B", "B", 1.0), ("N", "N", 1.0), ("M", "M", 1.0), ("RShift", "Shift", 1.75), ("Up", "↑", 1.0), ("Home", "Pos1", 1.0)],
    &[("LCtrl", "Strg", 1.5), ("LAlt", "Alt", 1.25), ("Space", "Leertaste", 5.0), ("RAlt", "AltGr", 1.25), ("Left", "←", 1.0), ("Down", "↓", 1.0), ("Right", "→", 1.0)],
];

const MOUSE: &[(&str, &str, &str)] = &[
    ("MouseLeft", "Links", "Left"), ("MouseRight", "Rechts", "Right"), ("MouseMiddle", "Mitte", "Middle"),
    ("WheelUp", "Rad ↑", "Wheel ↑"), ("WheelDown", "Rad ↓", "Wheel ↓"), ("Mouse4", "Seite 1", "Side 1"), ("Mouse5", "Seite 2", "Side 2"),
];

fn caption_of(key: &str, caption: &'static str) -> &'static str {
    match key {
        "LCtrl" => tr("Strg", "Ctrl"),
        "Space" => tr("Leertaste", "Space"),
        "Home" => tr("Pos1", "Home"),
        _ => caption,
    }
}

/// A config input name ("Space", "WheelUp") as the drawn key calls it.
pub(crate) fn input_name(input: &str) -> String {
    let Some(want) = keys::parse(input) else { return input.to_string() };
    let same = |key: &str| keys::parse(key) == Some(want);
    if let Some(&(_, de, en)) = MOUSE.iter().find(|m| same(m.0)) {
        let name = tr(de, en);
        return if input.starts_with("Wheel") { name.to_string() } else { format!("{} {name}", tr("Maus", "Mouse")) };
    }
    match KEYBOARD.iter().flat_map(|l| l.iter()).find(|c| same(c.0)) {
        Some(&(key, caption, _)) => caption_of(key, caption).to_string(),
        None => input.to_string(),
    }
}

pub(crate) fn action_of(b: &Binding) -> &str {
    match b {
        Binding::Simple(a) => a,
        Binding::Detailed(d) => &d.action,
    }
}

/// The binding of `key` in `p`, under whatever spelling the config uses.
pub(crate) fn bound_in<'a>(p: &'a Profile, key: &str) -> Option<(&'a String, &'a Binding)> {
    let want = keys::parse(key)?;
    p.bind.iter().find(|(input, _)| keys::parse(input) == Some(want))
}

/// Short text and colour of an action, as shown on a key.
pub(crate) fn short(action: &str) -> (String, rune::Color) {
    let a = action.to_ascii_lowercase();
    let arrow = |s: &str| match s {
        "up" => "↑",
        "down" => "↓",
        "left" => "←",
        _ => "→",
    };
    if let Some(d) = a.strip_prefix("left_stick_") {
        return (if d == "scale" { tr("langsam", "slow").into() } else { format!("L {}", arrow(d)) }, violet());
    }
    if let Some(d) = a.strip_prefix("right_stick_") {
        return (if d == "scale" { tr("langsam", "slow").into() } else { format!("R {}", arrow(d)) }, violet());
    }
    if let Some(d) = a.strip_prefix("dpad_") {
        return (format!("✚ {}", arrow(d)), amber());
    }
    if a.starts_with("profile") {
        return (a.strip_prefix("profile:").unwrap_or(tr("Profil", "Profile")).to_string(), green());
    }
    match a.as_str() {
        "cross" => ("✕".into(), accent()),
        "circle" => ("○".into(), accent()),
        "square" => ("□".into(), accent()),
        "triangle" => ("△".into(), accent()),
        "options" => ("Opt".into(), green()),
        "create" | "share" => ("Create".into(), green()),
        "touchpad" => ("Pad".into(), green()),
        "ps" => ("PS".into(), green()),
        _ => (a.to_uppercase(), accent()),
    }
}

/// How the keyboard is drawn.
pub(crate) struct Board<'a> {
    pub(crate) cfg: &'a Config,
    pub(crate) profile: usize,
    pub(crate) selected: Option<&'static str>,
    /// Size factor; 1.0 is the editor on the keys page.
    pub(crate) scale: f32,
}

impl Board<'_> {
    fn key(&self, t: Theme, key: &'static str, caption: &'static str, w: f32, h: f32) -> (El, bool) {
        let binding = self.cfg.profiles.get(self.profile).and_then(|p| bound_in(p, key));
        let shown = binding.map(|(_, b)| {
            let (mut a, c) = short(action_of(b));
            if let Binding::Detailed(d) = b {
                if d.toggle {
                    a.push_str(" ⇄");
                }
                if d.turbo_hz.is_some() {
                    a.push_str(" ≋");
                }
            }
            (a, c)
        });
        let selected = self.selected == Some(key);
        let reserved = [&self.cfg.input.capture_toggle, &self.cfg.input.quit].iter().any(|r| r.eq_ignore_ascii_case(key));
        let (action, color) = match (&shown, reserved) {
            (_, true) => (tr("frei", "free").to_string(), t.text_secondary),
            (Some((a, c)), _) => (a.clone(), *c),
            (None, _) => (String::new(), t.text_secondary),
        };
        let k = self.scale;
        let fill = if selected { accent() } else if shown.is_some() { color.alpha(0.18) } else { t.control_off };
        let cap = col().key(format!("key-{key}")).w(w * k).h(h * k).radius(8.0 * k).center().gap(k).fill(fill)
            .border(1.0, if shown.is_some() { color.alpha(0.6) } else { t.card_border })
            .child(sized(caption_of(key, caption), 10.0 * k, 500.0, if selected { on_accent() } else { t.text_secondary }))
            .child(sized(action, 11.0 * k, 700.0, if selected { on_accent() } else { t.text }));
        (cap, reserved)
    }

    /// The keyboard with the mouse buttons beside it; `on_pick` makes keys clickable.
    pub(crate) fn draw(&self, t: Theme, on_pick: Option<fn(&mut crate::logic::State, &'static str)>) -> El {
        const UNIT: f32 = 44.0;
        const GAP: f32 = 4.0;
        let k = self.scale;
        let press = |cap: (El, bool), key: &'static str| match (on_pick, cap.1) {
            (Some(pick), false) => cap.0.on_press(move |s: &mut crate::logic::State| pick(s, key)),
            _ => cap.0,
        };
        let mut board = col().gap(GAP * k);
        for line_keys in KEYBOARD {
            let mut line = row().gap(GAP * k);
            for &(key, caption, w) in line_keys.iter() {
                line = line.child(press(self.key(t, key, caption, w * UNIT + (w - 1.0) * GAP, 40.0), key));
            }
            board = board.child(line);
        }
        let mut mouse = col().gap(GAP * k).child(label(tr("Maus", "Mouse"), t.text_secondary));
        for &(key, de, en) in MOUSE {
            mouse = mouse.child(press(self.key(t, key, tr(de, en), 76.0, 32.0), key));
        }
        row().gap(18.0 * k).items_start().child(board).child(mouse)
    }

    /// Width of `draw` at scale 1.
    pub(crate) const WIDTH: f32 = 620.0 + 18.0 + 76.0;
    pub(crate) const HEIGHT: f32 = 6.0 * 40.0 + 5.0 * 4.0 + 20.0;
}

pub(crate) fn legend(t: Theme) -> El {
    let item = |c, s: &str| row().gap(6.0).center_y().child(dot(c)).child(label(s, t.text_secondary));
    row().gap(16.0).center_y()
        .child(item(accent(), tr("Tasten", "Buttons")))
        .child(item(violet(), "Sticks"))
        .child(item(amber(), tr("Steuerkreuz", "D-pad")))
        .child(item(green(), "System"))
        .child(label(tr("⇄ halten · ≋ Dauerfeuer", "⇄ toggle · ≋ turbo"), t.text_secondary))
}
