//! The window: sidebar, the four pages and the drawn keyboard.

use std::time::Duration;

use rune::tok::{self, TextStyle, Theme, type_};
use rune::{App, AppSpec, Color, Cx, El, LineCap, Shape, TextEdit, canvas, col, row, text, text_input};
use tast2controller::config::{Config, MouseTarget};
use tast2controller::{templates, update};
use tast2controller_input::{MouseConfig, MouseEngine};

use crate::logic::*;

// ---------------------------------------------------------------------------------- building blocks

fn accent() -> Color {
    rune::oklch(0.79, 0.135, 212.0)
}
fn accent_deep() -> Color {
    rune::oklch(0.55, 0.14, 250.0)
}
fn on_accent() -> Color {
    rune::oklch(0.17, 0.03, 250.0)
}
fn violet() -> Color {
    rune::oklch(0.68, 0.17, 300.0)
}
fn amber() -> Color {
    rune::oklch(0.80, 0.14, 75.0)
}
fn green() -> Color {
    rune::oklch(0.77, 0.17, 150.0)
}

fn label(s: impl Into<String>, color: Color) -> El {
    text(s.into()).font(type_::LABEL).color(color)
}

fn heading(s: impl Into<String>, t: Theme) -> El {
    text(s.into()).font(TextStyle::new(15.0, 650.0)).color(t.text)
}

fn button(caption: &str, key: &str, t: Theme, primary: bool, on: impl Fn(&mut State) + 'static) -> El {
    let fill = if primary { accent() } else { t.control_off };
    let fg = if primary { on_accent() } else { t.text };
    row().key(key.to_string()).h(34.0).px(16.0).radius(10.0).center().fill(fill).hover(if primary { accent().alpha(0.85) } else { t.hover })
        .child(label(caption, fg))
        .on_press(on)
}

fn big_button(caption: &str, key: &str, primary: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    let fill = if primary { accent() } else { t.control_off };
    let fg = if primary { on_accent() } else { t.text };
    row().key(key.to_string()).h(44.0).px(26.0).radius(12.0).center().fill(fill)
        .child(text(caption.to_string()).font(TextStyle::new(14.0, 650.0)).color(fg))
        .on_press(on)
}

fn chip(caption: &str, key: String, selected: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    row().key(key).h(30.0).px(13.0).radius(15.0).center()
        .fill(if selected { accent() } else { t.control_off })
        .child(label(caption, if selected { on_accent() } else { t.text }))
        .on_press(on)
}

fn switch(caption: &str, key: &str, on_state: bool, t: Theme, on: impl Fn(&mut State) + 'static) -> El {
    let knob = row().w(16.0).h(16.0).radius(8.0).fill(if on_state { on_accent() } else { t.text_secondary });
    let track = row().w(38.0).h(22.0).px(3.0).radius(11.0).center_y().fill(if on_state { accent() } else { t.control_off });
    let track = if on_state { track.justify_end() } else { track };
    row().key(key.to_string()).h(34.0).gap(12.0).center_y()
        .child(label(caption, t.text).grow(1.0))
        .child(track.child(knob))
        .on_press(on)
}

fn keycap(name: &str, t: Theme) -> El {
    row().h(26.0).px(9.0).radius(6.0).center().fill(t.control_off).border(1.0, t.card_border).child(label(name, t.text))
}

fn card(key: &str, t: Theme) -> El {
    col().key(key.to_string()).gap(12.0).padding(18.0).radius(16.0).fill(t.card).border(1.0, t.card_border)
}

fn field(key: &'static str, value: &TextEdit, hint: &str, t: Theme, f: fn(&mut State) -> &mut TextEdit) -> El {
    row().h(38.0).px(12.0).center_y().radius(10.0).fill(t.control_off).grow(1.0)
        .child(text_input(value, type_::BODY).key(key).single_line().grow(1.0).color(t.text)
            .placeholder(hint, t.text_secondary).on_edit(f))
}

fn dot(color: Color) -> El {
    row().w(9.0).h(9.0).radius(4.5).fill(color)
}

// ---------------------------------------------------------------------------------- icons

fn arc(cx: f32, cy: f32, r: f32) -> Vec<[f32; 2]> {
    (0..=24).map(|i| {
        let a = i as f32 / 24.0 * std::f32::consts::TAU;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect()
}

/// A gamepad, `w` points wide.
fn gamepad(w: f32, line: f32, color: Color) -> El {
    let k = w / 100.0;
    let p = |pts: &[[f32; 2]]| pts.iter().map(|p| [p[0] * k, p[1] * k]).collect::<Vec<_>>();
    let body = p(&[[22.0, 8.0], [36.0, 6.0], [50.0, 9.0], [64.0, 6.0], [78.0, 8.0], [90.0, 20.0], [97.0, 46.0], [96.0, 62.0],
        [88.0, 66.0], [78.0, 58.0], [70.0, 48.0], [30.0, 48.0], [22.0, 58.0], [12.0, 66.0], [4.0, 62.0], [3.0, 46.0], [10.0, 20.0]]);
    let mut s = Shape::new().stroke_with(body, true, line, LineCap::Round, color)
        .stroke(p(&[[18.0, 26.0], [32.0, 26.0]]), line, color)
        .stroke(p(&[[25.0, 19.0], [25.0, 33.0]]), line, color);
    for (x, y) in [(75.0, 19.0), (82.0, 26.0), (75.0, 33.0), (68.0, 26.0)] {
        s = s.stroke(arc(x * k, y * k, 2.0 * k), line, color);
    }
    for x in [39.0, 61.0] {
        s = s.stroke(arc(x * k, 37.0 * k, 5.0 * k), line, color);
    }
    canvas(s).size(w, w * 0.72)
}

fn nav_icon(tab: Tab, color: Color) -> El {
    let s = Shape::new();
    let s = match tab {
        Tab::Start => s.stroke_with(vec![[2.0, 9.0], [10.0, 2.0], [18.0, 9.0], [16.0, 9.0], [16.0, 18.0], [4.0, 18.0], [4.0, 9.0]], true, 1.6, LineCap::Round, color),
        Tab::Keys => [3.0, 8.5, 14.0].iter().fold(
            s.stroke_with(vec![[1.0, 4.0], [19.0, 4.0], [19.0, 16.0], [1.0, 16.0]], true, 1.6, LineCap::Round, color)
                .stroke(vec![[6.0, 12.5], [14.0, 12.5]], 1.6, color),
            |s, x| s.stroke(vec![[*x + 1.0, 8.0], [*x + 2.0, 8.0]], 1.8, color),
        ),
        Tab::Mouse => s.stroke_with(vec![[5.0, 6.0], [7.0, 2.5], [13.0, 2.5], [15.0, 6.0], [15.0, 14.0], [12.0, 18.0], [8.0, 18.0], [5.0, 14.0]], true, 1.6, LineCap::Round, color)
            .stroke(vec![[10.0, 5.0], [10.0, 8.5]], 1.6, color),
        Tab::Settings => [(5.0, 13.0), (10.0, 6.0), (15.0, 11.0)].iter().fold(s, |s, &(y, x)| {
            s.stroke(vec![[2.0, y], [18.0, y]], 1.4, color).stroke(arc(x, y, 2.2), 1.8, color)
        }),
    };
    canvas(s).size(20.0, 20.0)
}

// ---------------------------------------------------------------------------------- start page

/// (title, detail, colour) for the big status.
fn status(s: &State) -> (&'static str, String, Color) {
    match (&s.runner, s.capturing) {
        (Some(_), true) => ("Du steuerst die PS5", format!("{} gibt Maus und Tastatur frei", s.cfg.input.capture_toggle), green()),
        (Some(r), false) if r.is_streaming() => ("Verbunden", "Maus und Tastatur sind frei".into(), accent()),
        (Some(_), false) => ("Verbindet …", s.status.clone(), amber()),
        (None, _) if s.cfg.credentials().is_err() => ("PS5 koppeln", "In drei Schritten eingerichtet".into(), amber()),
        (None, _) => {
            let name = if s.cfg.console.nickname.is_empty() { "deiner PS5".to_string() } else { s.cfg.console.nickname.clone() };
            ("Bereit", format!("Gekoppelt mit {name}"), accent())
        }
    }
}

fn hero(s: &State, t: Theme) -> El {
    let (title, detail, color) = status(s);
    let mut actions = row().gap(10.0).center_y();
    if s.runner.is_some() {
        if !s.capturing {
            actions = actions.child(big_button("Steuerung übernehmen", "capture", true, t, take_input));
        }
        actions = actions.child(big_button("Trennen", "stop", false, t, stop));
    } else if s.cfg.credentials().is_ok() {
        actions = actions.child(big_button("▶  Verbinden", "start", true, t, start));
    }
    row().key("hero").padding(24.0).gap(20.0).radius(20.0).center_y()
        .gradient(accent_deep().alpha(0.38), accent().alpha(0.07)).border(1.0, color.alpha(0.35))
        .child(col().gap(10.0).grow(1.0)
            .child(row().gap(10.0).center_y().child(dot(color)).child(label("STATUS", t.text_secondary)))
            .child(text(title).font(TextStyle::new(30.0, 700.0)).color(t.text))
            .child(label(detail, t.text_secondary))
            .child(actions.mt(6.0)))
        .child(gamepad(170.0, 2.6, color))
}

fn power_card(s: &State, t: Theme) -> El {
    let (color, busy) = match s.power {
        PowerView::On => (green(), s.power_busy),
        PowerView::Rest => (amber(), s.power_busy),
        _ => (t.text_secondary, s.power_busy),
    };
    card("power", t).grow(1.0)
        .child(heading("Konsole", t))
        .child(row().gap(8.0).center_y().child(dot(color)).child(label(s.power.label(), t.text)))
        .child(row().gap(8.0).flex_wrap()
            .child(button("Einschalten", "wake", t, s.power == PowerView::Rest, wake))
            .child(button("Ruhemodus", "rest", t, false, rest))
            .child(button(if busy { "Prüfe …" } else { "Prüfen" }, "power-check", t, false, check_power)))
}

fn profile_card(s: &State, t: Theme) -> El {
    let start_name = s.cfg.input.start_profile.clone().or_else(|| s.cfg.profiles.first().map(|p| p.name.clone())).unwrap_or_default();
    let mut chips = row().gap(8.0).flex_wrap();
    for (n, p) in s.cfg.profiles.iter().enumerate() {
        let name = p.name.clone();
        chips = chips.child(chip(&p.name, format!("start-profile-{n}"), p.name.eq_ignore_ascii_case(&start_name), t,
            move |s: &mut State| s.cfg.input.start_profile = Some(name.clone())));
    }
    card("profile-card", t).grow(1.0)
        .child(heading("Startprofil", t))
        .child(chips)
        .child(row().gap(8.0).center_y()
            .child(keycap(&s.cfg.input.capture_toggle, t)).child(label("frei / zurück", t.text_secondary))
            .child(keycap(&s.cfg.input.quit, t).ml(8.0)).child(label("trennen", t.text_secondary)))
}

fn step(n: u32, title: &str, done: bool, active: bool, t: Theme, body: El) -> El {
    let badge = row().w(30.0).h(30.0).radius(15.0).center()
        .fill(if done { green() } else if active { accent() } else { t.control_off })
        .child(label(if done { "✓".to_string() } else { n.to_string() }, if done || active { on_accent() } else { t.text_secondary }));
    let head = heading(title, t);
    let content = col().gap(10.0).grow(1.0).child(head);
    let content = if active { content.child(body) } else { content };
    row().key(format!("step-{n}")).gap(14.0).items_start().padding(16.0).radius(14.0)
        .fill(t.card).border(1.0, if active { accent().alpha(0.6) } else { t.card_border })
        .child(badge).child(content)
}

fn pairing(s: &State, t: Theme) -> El {
    let has_account = s.account.is_some();
    let has_console = !s.host.text.trim().is_empty();
    let login = col().gap(10.0)
        .child(row().gap(10.0).child(button("Sony-Anmeldung öffnen", "open-login", t, true, open_login)))
        .child(row().gap(10.0).center_y()
            .child(field("redirect", &s.redirect, "Adresse der Seite „redirect“ hier einfügen", t, |s| &mut s.redirect))
            .child(button("Weiter", "get-account", t, false, fetch_account)));
    let mut consoles = row().gap(8.0).flex_wrap().center_y();
    for c in &s.found {
        let ip = c.ip.to_string();
        let selected = s.host.text.trim() == ip;
        consoles = consoles.child(chip(&console_label(c), format!("console-{ip}"), selected, t,
            move |s: &mut State| s.host = TextEdit::new(ip.clone())));
    }
    consoles = consoles.child(button(if s.searching { "Suche läuft …" } else { "PS5 suchen" }, "search", t, s.found.is_empty(), search));
    let console = col().gap(10.0)
        .child(consoles)
        .child(row().gap(10.0).center_y()
            .child(label("oder IP", t.text_secondary))
            .child(field("host", &s.host, "z. B. 192.168.1.50", t, |s| &mut s.host)));
    let code = col().gap(10.0)
        .child(label("PS5 › Einstellungen › System › Remote-Wiedergabe › Gerät verknüpfen", t.text_secondary))
        .child(row().gap(10.0).center_y()
            .child(field("pin", &s.pin, "8-stelliger Code", t, |s| &mut s.pin))
            .child(button("Koppeln", "pair", t, true, pair)));
    // the console can be picked while signing in: the search runs by itself
    let mut out = col().key("pairing").gap(10.0)
        .child(step(1, "Bei Sony anmelden", has_account, !has_account, t, login))
        .child(step(2, "PS5 auswählen", has_console, has_account, t, console))
        .child(step(3, "Code eingeben", false, has_account && has_console, t, code));
    if s.cfg.credentials().is_ok() {
        out = out.child(row().child(button("Abbrechen", "pair-close", t, false, |s: &mut State| s.pairing_open = false)));
    }
    out
}

fn start_page(s: &State, t: Theme) -> El {
    let paired = s.cfg.credentials().is_ok();
    let page = col().gap(16.0).child(hero(s, t));
    if !paired || s.pairing_open {
        return page.child(pairing(s, t));
    }
    page.child(row().gap(16.0).items_stretch().child(power_card(s, t)).child(profile_card(s, t)))
        .child(row().child(button("Neu koppeln", "pair-open", t, false, |s: &mut State| s.pairing_open = true)))
}

// ---------------------------------------------------------------------------------- keys page

/// (config name, caption, width in key units)
type Cap = (&'static str, &'static str, f32);

const KEYBOARD: &[&[Cap]] = &[
    &[("Escape", "Esc", 1.0), ("F1", "F1", 1.0), ("F2", "F2", 1.0), ("F3", "F3", 1.0), ("F4", "F4", 1.0), ("F5", "F5", 1.0), ("F6", "F6", 1.0), ("F7", "F7", 1.0), ("F8", "F8", 1.0), ("F9", "F9", 1.0), ("F10", "F10", 1.0), ("F11", "F11", 1.0), ("F12", "F12", 1.0)],
    &[("1", "1", 1.0), ("2", "2", 1.0), ("3", "3", 1.0), ("4", "4", 1.0), ("5", "5", 1.0), ("6", "6", 1.0), ("7", "7", 1.0), ("8", "8", 1.0), ("9", "9", 1.0), ("0", "0", 1.0), ("Backspace", "⌫", 2.0)],
    &[("Tab", "Tab", 1.5), ("Q", "Q", 1.0), ("W", "W", 1.0), ("E", "E", 1.0), ("R", "R", 1.0), ("T", "T", 1.0), ("Z", "Z", 1.0), ("U", "U", 1.0), ("I", "I", 1.0), ("O", "O", 1.0), ("P", "P", 1.0)],
    &[("CapsLock", "Caps", 1.75), ("A", "A", 1.0), ("S", "S", 1.0), ("D", "D", 1.0), ("F", "F", 1.0), ("G", "G", 1.0), ("H", "H", 1.0), ("J", "J", 1.0), ("K", "K", 1.0), ("L", "L", 1.0), ("Enter", "Enter", 2.0)],
    &[("LShift", "Shift", 2.25), ("Y", "Y", 1.0), ("X", "X", 1.0), ("C", "C", 1.0), ("V", "V", 1.0), ("B", "B", 1.0), ("N", "N", 1.0), ("M", "M", 1.0), ("RShift", "Shift", 1.75), ("Up", "↑", 1.0), ("Home", "Pos1", 1.0)],
    &[("LCtrl", "Strg", 1.5), ("LAlt", "Alt", 1.25), ("Space", "Leertaste", 5.0), ("RAlt", "AltGr", 1.25), ("Left", "←", 1.0), ("Down", "↓", 1.0), ("Right", "→", 1.0)],
];

const MOUSE: &[Cap] = &[
    ("MouseLeft", "Links", 1.0), ("MouseRight", "Rechts", 1.0), ("MouseMiddle", "Mitte", 1.0),
    ("WheelUp", "Rad ↑", 1.0), ("WheelDown", "Rad ↓", 1.0), ("Mouse4", "Seite 1", 1.0), ("Mouse5", "Seite 2", 1.0),
];

/// What can be bound, grouped: (group, [(action, caption)])
const ACTIONS: &[(&str, &[(&str, &str)])] = &[
    ("Tasten", &[("cross", "✕"), ("circle", "○"), ("square", "□"), ("triangle", "△"), ("l1", "L1"), ("r1", "R1"), ("l2", "L2"), ("r2", "R2"), ("l3", "L3"), ("r3", "R3")]),
    ("Steuerkreuz", &[("dpad_up", "↑"), ("dpad_down", "↓"), ("dpad_left", "←"), ("dpad_right", "→")]),
    ("Linker Stick", &[("left_stick_up", "↑"), ("left_stick_down", "↓"), ("left_stick_left", "←"), ("left_stick_right", "→"), ("left_stick_scale", "langsam")]),
    ("Rechter Stick", &[("right_stick_up", "↑"), ("right_stick_down", "↓"), ("right_stick_left", "←"), ("right_stick_right", "→")]),
    ("System", &[("options", "Options"), ("create", "Create"), ("touchpad", "Touchpad"), ("ps", "PS"), ("profile_next", "Profil weiter")]),
];

/// Short text and colour of an action, as shown on a key.
fn short(action: &str) -> (String, Color) {
    let a = action.to_ascii_lowercase();
    let arrow = |s: &str| match s {
        "up" => "↑",
        "down" => "↓",
        "left" => "←",
        _ => "→",
    };
    if let Some(d) = a.strip_prefix("left_stick_") {
        return (if d == "scale" { "langsam".into() } else { format!("L {}", arrow(d)) }, violet());
    }
    if let Some(d) = a.strip_prefix("right_stick_") {
        return (if d == "scale" { "langsam".into() } else { format!("R {}", arrow(d)) }, violet());
    }
    if let Some(d) = a.strip_prefix("dpad_") {
        return (format!("✚ {}", arrow(d)), amber());
    }
    if a.starts_with("profile") {
        return (a.strip_prefix("profile:").unwrap_or("Profil").to_string(), green());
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

fn drawn_key(s: &State, t: Theme, key: &'static str, caption: &str, w: f32, h: f32) -> El {
    let binding = bound(s, key).map(|(_, b)| short(&action_label(b)));
    let selected = s.key == Some(key);
    let reserved = [&s.cfg.input.capture_toggle, &s.cfg.input.quit].iter().any(|r| r.eq_ignore_ascii_case(key));
    let (action, color) = match (&binding, reserved) {
        (_, true) => ("frei".to_string(), t.text_secondary),
        (Some((a, c)), _) => (a.clone(), *c),
        (None, _) => (String::new(), t.text_secondary),
    };
    let fill = if selected { accent() } else if binding.is_some() { color.alpha(0.16) } else { t.control_off };
    let cap = col().key(format!("key-{key}")).w(w).h(h).radius(8.0).center().gap(1.0).fill(fill)
        .border(1.0, if binding.is_some() { color.alpha(0.55) } else { t.card_border })
        .child(text(caption.to_string()).font(TextStyle::new(10.0, 500.0)).color(if selected { on_accent() } else { t.text_secondary }))
        .child(text(action).font(TextStyle::new(11.0, 700.0)).color(if selected { on_accent() } else { t.text }));
    if reserved { cap } else { cap.on_press(move |s: &mut State| s.key = Some(key)) }
}

fn keyboard(s: &State, t: Theme) -> El {
    const UNIT: f32 = 44.0;
    const GAP: f32 = 4.0;
    let mut board = col().gap(GAP);
    for keys in KEYBOARD {
        let mut line = row().gap(GAP);
        for &(key, caption, w) in keys.iter() {
            line = line.child(drawn_key(s, t, key, caption, w * UNIT + (w - 1.0) * GAP, 40.0));
        }
        board = board.child(line);
    }
    let mut mouse = col().gap(GAP).child(label("Maus", t.text_secondary));
    for &(key, caption, _) in MOUSE {
        mouse = mouse.child(drawn_key(s, t, key, caption, 76.0, 32.0));
    }
    card("keyboard", t).child(row().gap(18.0).items_start().child(board).child(mouse))
}

fn picker(s: &State, t: Theme) -> El {
    let Some(key) = s.key else {
        return card("picker", t).child(label("Taste anklicken, dann die PS5-Funktion wählen.", t.text_secondary));
    };
    let current = bound(s, key).map(|(_, b)| action_label(b));
    let mut c = card("picker", t).gap(8.0).child(row().gap(10.0).center_y()
        .child(heading("Belegen:", t)).child(keycap(key, t)).child(row().grow(1.0))
        .child(button("Leeren", "bind-clear", t, false, move |s: &mut State| bind(s, key, None))));
    let option = |action: String, caption: &str| {
        let selected = current.as_deref() == Some(action.as_str());
        chip(caption, format!("act-{action}"), selected, t, move |s: &mut State| bind(s, key, Some(action.clone())))
    };
    for (group, actions) in ACTIONS {
        let mut line = row().gap(6.0).flex_wrap().center_y().child(label(*group, t.text_secondary).w(100.0));
        for (action, caption) in actions.iter() {
            line = line.child(option(action.to_string(), caption));
        }
        c = c.child(line);
    }
    if s.cfg.profiles.len() > 1 {
        let mut line = row().gap(6.0).flex_wrap().center_y().child(label("Profil", t.text_secondary).w(100.0));
        for p in &s.cfg.profiles {
            line = line.child(option(format!("profile:{}", p.name.replace('-', "_")), &p.name));
        }
        c = c.child(line);
    }
    c
}

fn profile_chips(s: &State, t: Theme, prefix: &str) -> El {
    let i = sel_index(s);
    let mut chips = row().gap(8.0).flex_wrap().center_y();
    for (n, p) in s.cfg.profiles.iter().enumerate() {
        chips = chips.child(chip(&p.name, format!("{prefix}-{n}"), n == i, t, move |s: &mut State| s.sel = n));
    }
    chips
}

fn keys_page(s: &State, t: Theme) -> El {
    let header = row().gap(10.0).center_y()
        .child(profile_chips(s, t, "profile").grow(1.0))
        .child(button("Vorlagen", "templates", t, s.templates_open, |s: &mut State| s.templates_open = !s.templates_open))
        .child(button("Profil löschen", "profile-remove", t, false, remove_profile));
    let mut page = col().gap(12.0).child(header);
    if s.templates_open {
        let mut line = row().gap(12.0).items_stretch();
        for (n, tp) in templates::TEMPLATES.iter().enumerate() {
            line = line.child(card(&format!("tpl-{n}"), t).grow(1.0).w(200.0)
                .child(heading(tp.label, t))
                .child(label(tp.about, t.text_secondary).wrap())
                .child(row().child(button("Übernehmen", &format!("template-{n}"), t, true, move |s: &mut State| apply_template(s, n)))));
        }
        page = page.child(line);
    }
    let legend = row().gap(16.0).center_y()
        .child(row().gap(6.0).center_y().child(dot(accent())).child(label("Tasten", t.text_secondary)))
        .child(row().gap(6.0).center_y().child(dot(violet())).child(label("Sticks", t.text_secondary)))
        .child(row().gap(6.0).center_y().child(dot(amber())).child(label("Steuerkreuz", t.text_secondary)))
        .child(row().gap(6.0).center_y().child(dot(green())).child(label("System", t.text_secondary)));
    page.child(keyboard(s, t)).child(legend).child(picker(s, t))
}

// ---------------------------------------------------------------------------------- mouse page

struct Knob {
    name: &'static str,
    min: f32,
    max: f32,
    step: f32,
    get: fn(&MouseConfig) -> f32,
    set: fn(&mut MouseConfig, f32),
}

const KNOBS: &[Knob] = &[
    Knob { name: "Empfindlichkeit", min: 0.01, max: 0.30, step: 0.005, get: |m| m.sensitivity, set: |m, v| m.sensitivity = v },
    Knob { name: "Kurve", min: 0.5, max: 3.0, step: 0.05, get: |m| m.curve, set: |m, v| m.curve = v },
    Knob { name: "Anti-Deadzone", min: 0.0, max: 0.4, step: 0.01, get: |m| m.anti_deadzone, set: |m, v| m.anti_deadzone = v },
    Knob { name: "Beschleunigung", min: 0.0, max: 2.0, step: 0.1, get: |m| m.acceleration, set: |m, v| m.acceleration = v },
    Knob { name: "Glättung (ms)", min: 1.0, max: 50.0, step: 1.0, get: |m| m.smoothing_ms, set: |m, v| m.smoothing_ms = v },
    Knob { name: "Beim Zielen (L2)", min: 0.1, max: 1.5, step: 0.05, get: |m| m.ads_multiplier, set: |m, v| m.ads_multiplier = v },
];

fn slider(n: usize, knob: &'static Knob, m: &MouseConfig, t: Theme) -> El {
    const WIDTH: f32 = 220.0;
    let value = (knob.get)(m);
    let share = ((value - knob.min) / (knob.max - knob.min)).clamp(0.0, 1.0);
    let x = 8.0 + share * (WIDTH - 16.0);
    let track = Shape::new()
        .line([8.0, 12.0], [WIDTH - 8.0, 12.0], 5.0, LineCap::Round, t.control_off)
        .line([8.0, 12.0], [x, 12.0], 5.0, LineCap::Round, accent())
        .stroke(arc(x, 12.0, 4.0), 7.0, Color::WHITE);
    row().key(format!("knob-{n}")).gap(12.0).center_y().h(30.0)
        .child(label(knob.name, t.text_secondary).w(120.0))
        .child(canvas(track).key(format!("slider-{n}")).size(WIDTH, 24.0).on_drag(move |s: &mut State, d, _| {
            let share = ((d.x - 8.0) / (d.w - 16.0).max(1.0)).clamp(0.0, 1.0);
            let raw = knob.min + share * (knob.max - knob.min);
            nudge(s, |m| (knob.set)(m, (raw / knob.step).round() * knob.step));
        }))
        .child(label(if knob.step >= 1.0 { format!("{value:.0}") } else { format!("{value:.2}") }, t.text).w(40.0))
}

/// Stick deflection (0..1) for a mouse speed in counts per millisecond, from the real engine.
fn deflection(m: &MouseConfig, speed: f32, aiming: bool) -> f32 {
    let mut cfg = m.clone();
    cfg.smoothing_ms = 100.0;
    cfg.sensitivity_x = 1.0;
    let mut engine = MouseEngine::new(cfg);
    engine.set_ads(aiming);
    engine.push(0, (speed * 100.0).round() as i32, 0);
    engine.tick(0).magnitude()
}

fn graph(m: &MouseConfig, t: Theme) -> El {
    const W: f32 = 300.0;
    const H: f32 = 190.0;
    const TOP_SPEED: f32 = 16.0;
    let line = |aiming: bool| {
        (0..=60).map(|i| {
            let speed = i as f32 / 60.0 * TOP_SPEED;
            [i as f32 / 60.0 * W, H - deflection(m, speed, aiming) * H]
        }).collect::<Vec<_>>()
    };
    let mut s = Shape::new();
    for i in 0..=4 {
        let y = H * i as f32 / 4.0;
        let x = W * i as f32 / 4.0;
        s = s.line([0.0, y], [W, y], 1.0, LineCap::Butt, t.separator).line([x, 0.0], [x, H], 1.0, LineCap::Butt, t.separator);
    }
    s = s.stroke(line(true), 2.0, violet()).stroke(line(false), 3.0, accent());
    card("graph", t)
        .child(heading("Maus → Stick", t))
        .child(canvas(s).size(W, H))
        .child(row().gap(16.0).center_y()
            .child(row().gap(6.0).center_y().child(dot(accent())).child(label("normal", t.text_secondary)))
            .child(row().gap(6.0).center_y().child(dot(violet())).child(label("beim Zielen", t.text_secondary)))
            .child(label("→ Mausgeschwindigkeit", t.text_secondary)))
}

/// (name, sensitivity, curve, smoothing)
const FEELS: &[(&str, f32, f32, f32)] = &[("Ruhig", 0.05, 1.6, 18.0), ("Ausgewogen", 0.08, 1.3, 12.0), ("Flink", 0.13, 1.1, 8.0)];

fn mouse_page(s: &State, t: Theme) -> El {
    let i = sel_index(s);
    let Some(p) = s.cfg.profiles.get(i) else {
        return col().child(label("Kein Profil in der Config.", t.text_secondary));
    };
    let m = p.mouse.engine.clone();
    let target = p.mouse.target;
    let mut targets = row().gap(8.0).flex_wrap().center_y().child(label("Maus bewegt", t.text_secondary));
    for (name, tg) in [("Rechten Stick", MouseTarget::RightStick), ("Linken Stick", MouseTarget::LeftStick), ("Gyro", MouseTarget::Gyro), ("Nichts", MouseTarget::None)] {
        targets = targets.child(chip(name, format!("tg-{name}"), target == tg, t, move |s: &mut State| {
            let i = sel_index(s);
            if let Some(p) = s.cfg.profiles.get_mut(i) {
                p.mouse.target = tg;
            }
        }));
    }
    let mut feels = row().gap(8.0).center_y();
    for &(name, sens, curve, smooth) in FEELS {
        let selected = (m.sensitivity - sens).abs() < 0.001 && (m.curve - curve).abs() < 0.01;
        feels = feels.child(chip(name, format!("feel-{name}"), selected, t, move |s: &mut State| {
            nudge(s, |m| {
                m.sensitivity = sens;
                m.curve = curve;
                m.smoothing_ms = smooth;
            })
        }));
    }
    let mut tuning = card("tuning", t).child(heading("Gefühl", t)).child(feels);
    for (n, knob) in KNOBS.iter().enumerate() {
        tuning = tuning.child(slider(n, knob, &m, t));
    }
    tuning = tuning.child(switch("Y-Achse umkehren", "invert-y", m.invert_y, t, |s: &mut State| nudge(s, |m| m.invert_y = !m.invert_y)));
    col().gap(14.0)
        .child(profile_chips(s, t, "mprofile"))
        .child(targets)
        .child(row().gap(16.0).items_start().child(tuning).child(graph(&m, t)))
}

// ---------------------------------------------------------------------------------- settings page

fn settings_page(s: &State, t: Theme) -> El {
    let ui = &s.cfg.ui;
    let line = |name: &str, value: El| row().gap(10.0).center_y().h(30.0).child(label(name, t.text_secondary).w(180.0)).child(value);
    let start = card("settings-start", t)
        .child(heading("Beim Start", t))
        .child(switch("Im Tray starten", "ui-tray", ui.start_in_tray, t, |s: &mut State| s.cfg.ui.start_in_tray = !s.cfg.ui.start_in_tray))
        .child(switch("Sofort verbinden", "ui-autoconnect", ui.connect_on_launch, t, |s: &mut State| s.cfg.ui.connect_on_launch = !s.cfg.ui.connect_on_launch))
        .child(switch("Steuerung sofort übernehmen", "ui-capture", s.cfg.input.capture_on_start, t, |s: &mut State| s.cfg.input.capture_on_start = !s.cfg.input.capture_on_start));
    let keys = card("settings-keys", t)
        .child(heading("Tastenkürzel", t))
        .child(line("Freigeben / übernehmen", keycap(&s.cfg.input.capture_toggle, t)))
        .child(line("Trennen", keycap(&s.cfg.input.quit, t)));
    let about = card("settings-about", t)
        .child(heading("Programm", t))
        .child(line("Version", label(update::current_version(), t.text)))
        .child(line("Config", label(s.path.display().to_string(), t.text).truncate_middle().grow(1.0)))
        .child(row().child(button(if s.checking { "Prüfe …" } else { "Nach Updates suchen" }, "update-check", t, false, check_update)));
    col().gap(16.0).child(start).child(keys).child(about)
}

// ---------------------------------------------------------------------------------- frame

fn sidebar(s: &State, t: Theme) -> El {
    let brand = row().gap(10.0).center_y().px(8.0).h(44.0)
        .child(gamepad(40.0, 1.8, accent()))
        .child(text("Tast2Controller").font(TextStyle::new(14.0, 700.0)).color(t.text));
    let mut nav = col().w(208.0).padding(14.0).gap(4.0).fill(t.card).child(brand).child(row().h(12.0));
    for (tab, name) in [(Tab::Start, "Start"), (Tab::Keys, "Tasten"), (Tab::Mouse, "Maus"), (Tab::Settings, "Einstellungen")] {
        let on = s.tab == tab;
        nav = nav.child(row().key(format!("nav-{name}")).h(38.0).px(12.0).gap(12.0).radius(10.0).center_y()
            .fill(if on { accent().alpha(0.16) } else { Color::WHITE.alpha(0.0) })
            .child(nav_icon(tab, if on { accent() } else { t.text_secondary }))
            .child(label(name, if on { t.text } else { t.text_secondary }))
            .on_press(move |s: &mut State| s.tab = tab));
    }
    let (title, _, color) = status(s);
    nav.child(row().grow(1.0))
        .child(row().gap(8.0).center_y().px(8.0).child(dot(color)).child(label(title, t.text)))
        .child(row().px(8.0).child(label(format!("Version {}", update::current_version()), t.text_secondary)))
}

fn update_banner(s: &State, t: Theme) -> Option<El> {
    let rel = s.update.as_ref()?;
    let caption = if s.updating { "Aktualisiere …" } else { "Aktualisieren" };
    Some(row().key("update").gap(12.0).padding(12.0).radius(12.0).center_y().fill(accent().alpha(0.14)).border(1.0, accent().alpha(0.5))
        .child(label(format!("Version {} ist da", rel.tag), t.text).grow(1.0))
        .child(button(caption, "update-install", t, true, install_update)))
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.env().system_dark);
    let (title, body) = match s.tab {
        Tab::Start => ("Start", start_page(s, t)),
        Tab::Keys => ("Tasten", keys_page(s, t)),
        Tab::Mouse => ("Maus", mouse_page(s, t)),
        Tab::Settings => ("Einstellungen", settings_page(s, t)),
    };
    let mut main = col().grow(1.0).h_full().padding(24.0).gap(14.0)
        .child(text(title).font(TextStyle::new(22.0, 700.0)).color(t.text));
    if let Some(banner) = update_banner(s, t) {
        main = main.child(banner);
    }
    main = main.child(col().key(format!("body-{}", s.tab as u8)).child(body).scroll(rune::ScrollSpec { stick_bottom: false }).shrink().min_h(0.0).grow(1.0));
    if !s.message.is_empty() {
        main = main.child(row().key("message").gap(10.0).padding(10.0).radius(12.0).center_y().fill(t.card).border(1.0, accent().alpha(0.4))
            .child(label(s.message.clone(), t.text).wrap().grow(1.0))
            .child(button("✕", "message-close", t, false, |s: &mut State| s.message.clear())));
    }
    row().w_full().h_full().items_stretch().fill(t.bg).child(sidebar(s, t)).child(main)
}

// ---------------------------------------------------------------------------------- start

/// Demo data for screenshots (`--scene`), independent of the config on this computer.
fn demo(s: &mut State, tab: Tab) {
    s.cfg = Config::default_config();
    s.cfg.console.nickname = "PS5-Wohnzimmer".into();
    s.cfg.console.regist_key = "0011223344556677".into();
    s.cfg.console.rp_key = "00112233445566778899aabbccddeeff".into();
    if let Some(tp) = templates::TEMPLATES.iter().find(|t| t.label == "GTA") {
        let _ = templates::apply(&mut s.cfg, tp);
    }
    s.path = "C:\\Users\\du\\AppData\\Roaming\\tast2controller\\tast2controller.toml".into();
    s.host = TextEdit::new("");
    s.message.clear();
    s.power = PowerView::On;
    s.tab = tab;
}

type Scene = (&'static str, fn(&mut State));

const SCENES: &[Scene] = &[
    ("start", |s| demo(s, Tab::Start)),
    ("setup", |s| {
        demo(s, Tab::Start);
        s.cfg = Config::default_config();
        s.power = PowerView::Unknown;
    }),
    ("keys", |s| {
        demo(s, Tab::Keys);
        s.key = Some("Space");
    }),
    ("mouse", |s| demo(s, Tab::Mouse)),
    ("settings", |s| demo(s, Tab::Settings)),
];

pub(crate) fn run() {
    // title bar, taskbar and Alt+Tab icon (must be set before the window opens)
    if let Err(e) = rune::set_app_icon(include_bytes!("../../assets/icon/tast2controller-256.png").as_slice()) {
        log::warn!("window icon: {e}");
    }
    let mut spec = AppSpec::new("Tast2ControllerRust", (1060.0, 760.0), State::default, view);
    spec.min_size = Some((1010.0, 620.0));
    spec.scenes = SCENES;
    let app = App::new(spec);
    let _ = HANDLE.set(app.handle());
    // screenshots: no network, no timers
    if !rune::is_headless() {
        background();
    }
    app.run();
}

fn background() {
    // Look for a newer release once; stay quiet when offline.
    std::thread::spawn(|| match update::check() {
        Ok(Some(rel)) => later(move |s| s.update = Some(rel)),
        Ok(None) => {}
        Err(e) => log::info!("update check: {e:#}"),
    });
    // Refresh the connection status twice a second.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        later(|s| init_window(s, 10));
        // Look for consoles right away so pairing needs no IP address.
        later(search);
        later(check_power);
        loop {
            std::thread::sleep(Duration::from_millis(500));
            if let Some(h) = HANDLE.get() {
                h.update(|s, _| {
                    if let Some(r) = &s.runner {
                        s.status = r.run_state().phase.label();
                        s.capturing = r.is_capturing();
                        if r.is_finished() {
                            s.runner = None;
                            s.capturing = false;
                        }
                    }
                    autosave(s);
                    fade_message(s);
                    if let Some(tray) = &s.tray {
                        tray.set_status(&format!("Tast2ControllerRust: {}", s.status), s.runner.is_some());
                    }
                });
            }
        }
    });
}
