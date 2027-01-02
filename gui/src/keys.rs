//! The keys page: profiles, templates, the drawn keyboard and the picker.

use rune::tok::Theme;
use rune::{El, col, row};
use tast2controller::config::Binding;
use tast2controller::templates;

use crate::i18n::{english, tr};
use crate::keyboard::{Board, action_of, legend};
use crate::logic::*;
use crate::widgets::*;

/// What can be bound, grouped: (German, English, [(action, German, English)])
type Group = (&'static str, &'static str, &'static [(&'static str, &'static str, &'static str)]);

const ACTIONS: &[Group] = &[
    ("Tasten", "Buttons", &[("cross", "✕", "✕"), ("circle", "○", "○"), ("square", "□", "□"), ("triangle", "△", "△"), ("l1", "L1", "L1"), ("r1", "R1", "R1"), ("l2", "L2", "L2"), ("r2", "R2", "R2"), ("l3", "L3", "L3"), ("r3", "R3", "R3")]),
    ("Steuerkreuz", "D-pad", &[("dpad_up", "↑", "↑"), ("dpad_down", "↓", "↓"), ("dpad_left", "←", "←"), ("dpad_right", "→", "→")]),
    ("Linker Stick", "Left stick", &[("left_stick_up", "↑", "↑"), ("left_stick_down", "↓", "↓"), ("left_stick_left", "←", "←"), ("left_stick_right", "→", "→"), ("left_stick_scale", "langsam", "slow")]),
    ("Rechter Stick", "Right stick", &[("right_stick_up", "↑", "↑"), ("right_stick_down", "↓", "↓"), ("right_stick_left", "←", "←"), ("right_stick_right", "→", "→")]),
    ("System", "System", &[("options", "Options", "Options"), ("create", "Create", "Create"), ("touchpad", "Touchpad", "Touchpad"), ("ps", "PS", "PS"), ("profile_next", "Profil weiter", "Next profile")]),
];

/// A template's name and description in the chosen language.
fn template_text(label: &'static str, about: &'static str) -> (&'static str, &'static str) {
    if !english() {
        return (label, about);
    }
    match label {
        "Shooter" => (label, "WASD, mouse as the right stick, left click fires, right click aims; F2 switches to the menu profile."),
        "GTA" => (label, "On foot (“gta”) and in a vehicle (“gta_fahren”, W/S = throttle/brake), switch with F2 / F1. Modelled on GTA V, check in game."),
        "Menü" => ("Menu", "Arrows/WASD as the D-pad, Enter and left click confirm, Backspace and right click go back."),
        _ => (label, about),
    }
}

pub(crate) fn profile_chips(s: &State, t: Theme, prefix: &str) -> El {
    let i = sel_index(s);
    let mut chips = row().gap(8.0).flex_wrap().center_y();
    for (n, p) in s.cfg.profiles.iter().enumerate() {
        chips = chips.child(chip(&p.name, format!("{prefix}-{n}"), n == i, t, move |s: &mut State| s.sel = n));
    }
    chips
}

fn toolbar(s: &State, t: Theme) -> El {
    row().gap(8.0).center_y()
        .child(field("profile-name", &s.profile_name, tr("Profilname", "Profile name"), t, |s| &mut s.profile_name))
        .child(button(tr("Neu", "New"), "profile-new", t, false, new_profile))
        .child(button(tr("Kopieren", "Copy"), "profile-copy", t, false, copy_profile))
        .child(button(tr("Umbenennen", "Rename"), "profile-rename", t, false, rename_profile))
        .child(button(tr("Löschen", "Delete"), "profile-remove", t, false, remove_profile))
        .child(row().w(1.0).h(22.0).fill(t.separator))
        .child(button("Export", "profile-export", t, false, |_| {}).on_press_tx(export_profile))
        .child(button("Import", "profile-import", t, false, |_| {}).on_press_tx(import_profile))
}

fn picker(s: &State, t: Theme) -> El {
    let Some(key) = s.key else {
        return card("picker", t).child(label(tr("Taste anklicken, dann die PS5-Funktion wählen.", "Click a key, then pick the PS5 function."), t.text_secondary));
    };
    let current = bound(s, key).map(|(_, b)| action_of(b).to_ascii_lowercase());
    let mut c = card("picker", t).gap(8.0).child(row().gap(10.0).center_y()
        .child(heading(tr("Belegen:", "Bind:"), t)).child(keycap(key, t)).child(row().grow(1.0))
        .child(button(tr("Leeren", "Clear"), "bind-clear", t, false, move |s: &mut State| bind(s, key, None))));
    let option = |action: String, caption: &str| {
        let selected = current.as_deref() == Some(action.to_ascii_lowercase().as_str());
        chip(caption, format!("act-{action}"), selected, t, move |s: &mut State| bind(s, key, Some(action.clone())))
    };
    for &(de, en, actions) in ACTIONS {
        let mut line = row().gap(6.0).flex_wrap().center_y().child(label(tr(de, en), t.text_secondary).w(100.0));
        for &(action, de, en) in actions {
            line = line.child(option(action.to_string(), tr(de, en)));
        }
        c = c.child(line);
    }
    if s.cfg.profiles.len() > 1 {
        let mut line = row().gap(6.0).flex_wrap().center_y().child(label(tr("Profil", "Profile"), t.text_secondary).w(100.0));
        for p in &s.cfg.profiles {
            line = line.child(option(format!("profile:{}", p.name.replace('-', "_")), &p.name));
        }
        c = c.child(line);
    }
    if let Some((_, binding)) = bound(s, key) {
        let (toggle, turbo) = match binding {
            Binding::Detailed(d) => (d.toggle, d.turbo_hz.is_some()),
            Binding::Simple(_) => (false, false),
        };
        c = c.child(row().gap(28.0).center_y()
            .child(label(tr("Verhalten", "Behaviour"), t.text_secondary).w(100.0 - 22.0))
            .child(switch(tr("Umschalten (einmal drücken = halten)", "Toggle (press once to hold)"), "mode-toggle", toggle, t, move |s: &mut State| set_mode(s, key, !toggle, turbo)))
            .child(switch(tr("Dauerfeuer beim Halten", "Turbo while held"), "mode-turbo", turbo, t, move |s: &mut State| set_mode(s, key, toggle, !turbo))));
    }
    c
}

pub(crate) fn page(s: &State, t: Theme) -> El {
    let header = row().gap(10.0).center_y()
        .child(profile_chips(s, t, "profile").grow(1.0))
        .child(button(tr("Vorlagen", "Templates"), "templates", t, s.templates_open, |s: &mut State| s.templates_open = !s.templates_open));
    let mut page = col().gap(12.0).child(header).child(toolbar(s, t));
    if s.templates_open {
        let mut line = row().gap(12.0).items_stretch();
        for (n, tp) in templates::TEMPLATES.iter().enumerate() {
            let (name, about) = template_text(tp.label, tp.about);
            line = line.child(card(&format!("tpl-{n}"), t).grow(1.0).w(200.0)
                .child(heading(name, t))
                .child(label(about, t.text_secondary).wrap())
                .child(row().child(button(tr("Übernehmen", "Add"), &format!("template-{n}"), t, true, move |s: &mut State| apply_template(s, n)))));
        }
        page = page.child(line);
    }
    let board = Board { cfg: &s.cfg, profile: sel_index(s), selected: s.key, scale: 1.0 };
    page.child(card("keyboard", t).child(board.draw(t, Some(|s: &mut State, key| s.key = Some(key)))))
        .child(legend(t))
        .child(picker(s, t))
}
