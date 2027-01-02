//! The cheat sheet: the key layout drawn large, as a page, in its own window, and the small
//! overlay that shows the active profile while playing.

use rune::tok::Theme;
use rune::{App, AppHandle, AppSpec, Cx, El, WindowHandle, WindowOptions, WindowSpec, col, open_window, row};
use tast2controller::config::{Config, Profile};

use crate::i18n::tr;
use crate::keyboard::{Board, action_of, input_name, legend, short};
use crate::logic::{State, Tab, sel_index, take_input};
use crate::theme::*;
use crate::widgets::*;

/// What a second window shows; kept current by the main window.
#[derive(Clone, Default)]
pub(crate) struct Float {
    cfg: Option<Config>,
    profile: usize,
    captured: bool,
    area: (f32, f32),
}

#[derive(Default)]
pub(crate) struct Floats {
    sheet: Option<(WindowHandle, AppHandle<Float>)>,
    overlay: Option<(WindowHandle, AppHandle<Float>)>,
}

/// The profile in use: the running session's, else the one picked in the window.
pub(crate) fn shown_profile(s: &State) -> usize {
    let same = |p: &Profile| p.name.replace('-', "_").eq_ignore_ascii_case(&s.live_profile.replace('-', "_"));
    s.runner.as_ref().and_then(|_| s.cfg.profiles.iter().position(same)).unwrap_or_else(|| sel_index(s))
}

/// Every function of the profile with its keys, for reading off while playing.
fn list(p: &Profile, t: Theme, k: f32) -> El {
    let mut by_action: Vec<(String, Vec<String>)> = Vec::new();
    for (input, binding) in &p.bind {
        let action = action_of(binding).to_ascii_lowercase();
        match by_action.iter_mut().find(|(a, _)| *a == action) {
            Some((_, inputs)) => inputs.push(input_name(input)),
            None => by_action.push((action, vec![input_name(input)])),
        }
    }
    let order = |a: &str| ["cross", "circle", "square", "triangle", "l1", "r1", "l2", "r2", "l3", "r3", "dpad", "left_stick", "right_stick"]
        .iter().position(|p| a.starts_with(p)).unwrap_or(99);
    by_action.sort_by_key(|(a, _)| (order(a), a.clone()));
    let mut out = row().gap(8.0 * k).flex_wrap();
    for (action, inputs) in by_action {
        let (caption, color) = short(&action);
        out = out.child(row().gap(8.0 * k).px(10.0 * k).h(30.0 * k).radius(9.0 * k).center_y().fill(color.alpha(0.16)).border(1.0, color.alpha(0.5))
            .child(sized(caption, 13.0 * k, 700.0, t.text))
            .child(sized(inputs.join(", "), 12.0 * k, 500.0, t.text_secondary)));
    }
    out
}

/// The board as large as `area` allows, and the list below it.
fn sheet(cfg: &Config, profile: usize, area: (f32, f32), t: Theme) -> El {
    // leave room for the list under the keyboard
    let scale = ((area.0 - 40.0) / Board::WIDTH).min((area.1 - 150.0) / Board::HEIGHT).clamp(0.8, 2.6);
    let board = Board { cfg, profile, selected: None, scale };
    let mut out = col().gap(14.0).child(card("sheet-board", t).child(row().center().child(board.draw(t, None))));
    if let Some(p) = cfg.profiles.get(profile) {
        out = out.child(list(p, t, scale.clamp(1.0, 1.5)));
    }
    out
}

fn bar(name: &str, captured: bool, cfg: &Config, t: Theme) -> El {
    row().gap(10.0).center_y()
        .child(dot(if captured { green() } else { t.text_secondary }))
        .child(sized(name.to_string(), 20.0, 750.0, t.text))
        .child(keycap(&cfg.input.capture_toggle, t).ml(12.0))
        .child(label(tr("frei / zurück", "release / take"), t.text_secondary))
        .child(keycap(&cfg.input.quit, t).ml(8.0))
        .child(label(tr("trennen", "disconnect"), t.text_secondary))
}

/// The cheat sheet as a page of the main window (without the sidebar, for size).
pub(crate) fn page(s: &State, t: Theme) -> El {
    let i = shown_profile(s);
    let name = s.cfg.profiles.get(i).map_or(String::new(), |p| p.name.clone());
    let mut top = row().gap(10.0).center_y()
        .child(button(tr("← Zurück", "← Back"), "sheet-back", t, false, |s: &mut State| s.tab = Tab::Start))
        .child(bar(&name, s.capturing, &s.cfg, t).grow(1.0));
    if s.runner.is_none() {
        for (n, p) in s.cfg.profiles.iter().enumerate() {
            top = top.child(chip(&p.name, format!("sheet-profile-{n}"), n == i, t, move |s: &mut State| s.sel = n));
        }
    } else if !s.capturing {
        top = top.child(button(tr("Steuerung übernehmen", "Take control"), "sheet-capture", t, true, take_input));
    }
    top = top.child(button(tr("Eigenes Fenster", "Own window"), "sheet-window", t, false, open_sheet));
    col().w_full().h_full().padding(20.0).gap(14.0)
        .child(top)
        .child(col().key("sheet-area").grow(1.0).min_h(0.0)
            .on_layout(|s: &mut State, [_, _, w, h]| s.sheet_area = (w, h))
            .child(sheet(&s.cfg, i, s.sheet_area, t).scroll(rune::ScrollSpec { stick_bottom: false }).shrink().min_h(0.0).grow(1.0)))
        .child(legend(t))
}

fn sheet_view(f: &Float, cx: &mut Cx<Float>) -> El {
    let Some(cfg) = &f.cfg else { return col() };
    let t = theme(&cfg.ui, cx.env().system_dark);
    let name = cfg.profiles.get(f.profile).map_or(String::new(), |p| p.name.clone());
    col().w_full().h_full().padding(20.0).gap(14.0).fill(t.bg)
        .child(bar(&name, f.captured, cfg, t))
        .child(col().key("float-area").grow(1.0).min_h(0.0)
            .on_layout(|f: &mut Float, [_, _, w, h]| f.area = (w, h))
            .child(sheet(cfg, f.profile, f.area, t).scroll(rune::ScrollSpec { stick_bottom: false }).shrink().min_h(0.0).grow(1.0)))
}

fn overlay_view(f: &Float, cx: &mut Cx<Float>) -> El {
    let Some(cfg) = &f.cfg else { return col() };
    let t = theme(&cfg.ui, cx.env().system_dark);
    let name = cfg.profiles.get(f.profile).map_or(String::new(), |p| p.name.clone());
    let state = if f.captured { tr("Du steuerst", "In control") } else { tr("Frei", "Released") };
    row().w_full().h_full().px(14.0).gap(10.0).center_y().fill(t.bg).border(1.0, accent().alpha(0.5)).window_drag()
        .child(dot(if f.captured { green() } else { amber() }))
        .child(sized(name, 16.0, 750.0, t.text).grow(1.0))
        .child(label(state, t.text_secondary))
}

fn snapshot(s: &State) -> Float {
    Float { cfg: Some(s.cfg.clone()), profile: shown_profile(s), captured: s.capturing, area: (1000.0, 560.0) }
}

fn open(s: &State, key: &str, title: &'static str, size: (f32, f32), view: fn(&Float, &mut Cx<Float>) -> El, options: WindowOptions) -> (WindowHandle, AppHandle<Float>) {
    let app = App::new(AppSpec::new(title, size, Float::default, view));
    let handle = app.handle();
    let window = open_window(WindowSpec::from_app(key, app).options(options).state(snapshot(s)).inactive());
    (window, handle)
}

/// The cheat sheet in a window of its own, on top of the others (for a second screen).
pub(crate) fn open_sheet(s: &mut State) {
    if let Some((window, _)) = &s.floats.sheet && window.is_ready() {
        window.focus();
        return;
    }
    let options = WindowOptions { always_on_top: true, min_size: Some((640.0, 400.0)), ..Default::default() };
    s.floats.sheet = Some(open(s, "sheet", "Tast2Controller – Spickzettel", (1040.0, 640.0), sheet_view, options));
}

/// Opens or closes the overlay and brings the second windows up to date.
pub(crate) fn sync(s: &mut State) {
    let want = s.cfg.ui.overlay && s.runner.is_some();
    match (want, s.floats.overlay.is_some()) {
        (true, false) => {
            let options = WindowOptions { always_on_top: true, borderless: true, resizable: false, min_size: Some((0.0, 0.0)), position: Some((24, 24)), ..Default::default() };
            s.floats.overlay = Some(open(s, "overlay", "Tast2Controller Overlay", (280.0, 52.0), overlay_view, options));
        }
        (false, true) => {
            if let Some((window, _)) = s.floats.overlay.take() {
                window.close();
            }
        }
        _ => {}
    }
    let now = snapshot(s);
    for (_, handle) in [&s.floats.sheet, &s.floats.overlay].into_iter().flatten() {
        let now = now.clone();
        handle.update(move |f, _| *f = Float { area: f.area, ..now });
    }
}
