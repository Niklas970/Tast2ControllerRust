//! The window: sidebar, start and settings page; the other pages have their own modules.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rune::tok::{TextStyle, Theme};
use rune::{App, AppSpec, Color, Cx, El, LineCap, Shape, TextEdit, canvas, col, row, text};
use tast2controller::config::Config;
use tast2controller::{templates, update};

use crate::i18n::{english, set_language, tr};
use crate::logic::*;
use crate::theme::*;
use crate::widgets::*;
use crate::{keys, live, mouse, sheet};

/// The live page is visible, so the controller state is polled quickly.
static LIVE: AtomicBool = AtomicBool::new(false);

// ---------------------------------------------------------------------------------- icons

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
        Tab::Live => s.stroke_with(vec![[2.0, 10.0], [6.0, 10.0], [8.5, 4.0], [11.5, 16.0], [14.0, 10.0], [18.0, 10.0]], false, 1.6, LineCap::Round, color),
        Tab::Sheet => [6.0, 10.0, 14.0].iter().fold(
            s.stroke_with(vec![[3.0, 2.0], [17.0, 2.0], [17.0, 18.0], [3.0, 18.0]], true, 1.6, LineCap::Round, color),
            |s, y| s.stroke(vec![[6.0, *y], [14.0, *y]], 1.6, color),
        ),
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
        (Some(_), true) => (tr("Du steuerst die PS5", "You control the PS5"), format!("{} {}", s.cfg.input.capture_toggle, tr("gibt Maus und Tastatur frei", "releases mouse and keyboard")), green()),
        (Some(r), false) if r.is_streaming() => (tr("Verbunden", "Connected"), tr("Maus und Tastatur sind frei", "Mouse and keyboard are free").into(), accent()),
        (Some(_), false) => (tr("Verbindet …", "Connecting …"), s.status.clone(), amber()),
        (None, _) if s.cfg.credentials().is_err() => (tr("PS5 koppeln", "Pair your PS5"), tr("In drei Schritten eingerichtet", "Set up in three steps").into(), amber()),
        (None, _) => {
            let name = if s.cfg.console.nickname.is_empty() { tr("deiner PS5", "your PS5").to_string() } else { s.cfg.console.nickname.clone() };
            (tr("Bereit", "Ready"), format!("{} {name}", tr("Gekoppelt mit", "Paired with")), accent())
        }
    }
}

fn hero(s: &State, t: Theme) -> El {
    let (title, detail, color) = status(s);
    let mut actions = row().gap(10.0).center_y();
    if s.runner.is_some() {
        if !s.capturing {
            actions = actions.child(big_button(tr("Steuerung übernehmen", "Take control"), "capture", true, t, take_input));
        }
        actions = actions.child(big_button(tr("Trennen", "Disconnect"), "stop", false, t, stop));
    } else if s.cfg.credentials().is_ok() {
        actions = actions.child(big_button(tr("▶  Verbinden", "▶  Connect"), "start", true, t, start));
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
        .child(heading(tr("Konsole", "Console"), t))
        .child(row().gap(8.0).center_y().child(dot(color)).child(label(s.power.label(), t.text)))
        .child(row().gap(8.0).flex_wrap()
            .child(button(tr("Einschalten", "Wake"), "wake", t, s.power == PowerView::Rest, wake))
            .child(button(tr("Ruhemodus", "Rest mode"), "rest", t, false, rest))
            .child(button(if busy { tr("Prüfe …", "Checking …") } else { tr("Prüfen", "Check") }, "power-check", t, false, check_power)))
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
        .child(heading(tr("Startprofil", "Start profile"), t))
        .child(chips)
        .child(row().gap(8.0).center_y()
            .child(keycap(&s.cfg.input.capture_toggle, t)).child(label(tr("frei / zurück", "release / take"), t.text_secondary))
            .child(keycap(&s.cfg.input.quit, t).ml(8.0)).child(label(tr("trennen", "disconnect"), t.text_secondary)))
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
        .child(row().gap(10.0).child(button(tr("Sony-Anmeldung öffnen", "Open Sony sign-in"), "open-login", t, true, open_login)))
        .child(row().gap(10.0).center_y()
            .child(field("redirect", &s.redirect, tr("Adresse der Seite „redirect“ hier einfügen", "Paste the address of the “redirect” page"), t, |s| &mut s.redirect))
            .child(button(tr("Weiter", "Next"), "get-account", t, false, fetch_account)));
    let mut consoles = row().gap(8.0).flex_wrap().center_y();
    for c in &s.found {
        let ip = c.ip.to_string();
        let selected = s.host.text.trim() == ip;
        consoles = consoles.child(chip(&console_label(c), format!("console-{ip}"), selected, t,
            move |s: &mut State| s.host = TextEdit::new(ip.clone())));
    }
    consoles = consoles.child(button(if s.searching { tr("Suche läuft …", "Searching …") } else { tr("PS5 suchen", "Find PS5") }, "search", t, s.found.is_empty(), search));
    let console = col().gap(10.0)
        .child(consoles)
        .child(row().gap(10.0).center_y()
            .child(label(tr("oder IP", "or IP"), t.text_secondary))
            .child(field("host", &s.host, tr("z. B. 192.168.1.50", "e.g. 192.168.1.50"), t, |s| &mut s.host)));
    let code = col().gap(10.0)
        .child(label(tr("PS5 › Einstellungen › System › Remote-Wiedergabe › Gerät verknüpfen", "PS5 › Settings › System › Remote Play › Link Device"), t.text_secondary))
        .child(row().gap(10.0).center_y()
            .child(field("pin", &s.pin, tr("8-stelliger Code", "8-digit code"), t, |s| &mut s.pin))
            .child(button(tr("Koppeln", "Pair"), "pair", t, true, pair)));
    // the console can be picked while signing in: the search runs by itself
    let mut out = col().key("pairing").gap(10.0)
        .child(step(1, tr("Bei Sony anmelden", "Sign in at Sony"), has_account, !has_account, t, login))
        .child(step(2, tr("PS5 auswählen", "Pick the PS5"), has_console, has_account, t, console))
        .child(step(3, tr("Code eingeben", "Enter the code"), false, has_account && has_console, t, code));
    if s.cfg.credentials().is_ok() {
        out = out.child(row().child(button(tr("Abbrechen", "Cancel"), "pair-close", t, false, |s: &mut State| s.pairing_open = false)));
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
        .child(row().child(button(tr("Neu koppeln", "Pair again"), "pair-open", t, false, |s: &mut State| s.pairing_open = true)))
}

// ---------------------------------------------------------------------------------- settings page

fn settings_page(s: &State, t: Theme) -> El {
    let ui = &s.cfg.ui;
    let line = |name: &str, value: El| row().gap(10.0).center_y().min_h(30.0).child(label(name, t.text_secondary).w(180.0)).child(value);
    let mut languages = row().gap(8.0);
    for (code, name) in [("de", "Deutsch"), ("en", "English")] {
        languages = languages.child(chip(name, format!("lang-{code}"), (code == "en") == english(), t, move |s: &mut State| {
            s.cfg.ui.language = code.into();
            set_language(code);
            s.status = tr("Nicht verbunden", "Not connected").into();
        }));
    }
    let mut themes = row().gap(8.0);
    for (value, de, en) in [("", "Wie Windows", "Like Windows"), ("dark", "Dunkel", "Dark"), ("light", "Hell", "Light")] {
        themes = themes.child(chip(tr(de, en), format!("theme-{value}"), ui.theme == value, t, move |s: &mut State| s.cfg.ui.theme = value.into()));
    }
    let mut colors = row().gap(10.0).center_y();
    for (n, &(value, de, en, _, _)) in ACCENTS.iter().enumerate() {
        let on = ui.accent.eq_ignore_ascii_case(value);
        colors = colors.child(row().key(format!("accent-{n}")).gap(7.0).h(30.0).px(10.0).radius(15.0).center_y()
            .fill(t.control_off).border(2.0, if on { accent_of(n) } else { accent_of(n).alpha(0.0) })
            .child(row().w(12.0).h(12.0).radius(6.0).fill(accent_of(n)))
            .child(label(tr(de, en), t.text))
            .on_press(move |s: &mut State| s.cfg.ui.accent = value.into()));
    }
    let look = card("settings-look", t)
        .child(heading(tr("Aussehen", "Appearance"), t))
        .child(line(tr("Sprache", "Language"), languages))
        .child(line(tr("Design", "Theme"), themes))
        .child(line(tr("Farbe", "Colour"), colors));
    let play = card("settings-play", t)
        .child(heading(tr("Beim Spielen", "While playing"), t))
        .child(switch(tr("Kleines Overlay mit aktivem Profil", "Small overlay with the active profile"), "ui-overlay", ui.overlay, t, |s: &mut State| s.cfg.ui.overlay = !s.cfg.ui.overlay))
        .child(switch(tr("Spickzettel zeigen, sobald ich steuere", "Show the cheat sheet once I take control"), "ui-sheet", ui.sheet_on_play, t, |s: &mut State| s.cfg.ui.sheet_on_play = !s.cfg.ui.sheet_on_play));
    let start = card("settings-start", t)
        .child(heading(tr("Beim Start", "On start"), t))
        .child(switch(tr("Mit Windows starten", "Start with Windows"), "ui-autostart", s.autostart, t, set_autostart))
        .child(switch(tr("Im Tray starten", "Start in the tray"), "ui-tray", ui.start_in_tray, t, |s: &mut State| s.cfg.ui.start_in_tray = !s.cfg.ui.start_in_tray))
        .child(switch(tr("Sofort verbinden", "Connect at once"), "ui-autoconnect", ui.connect_on_launch, t, |s: &mut State| s.cfg.ui.connect_on_launch = !s.cfg.ui.connect_on_launch))
        .child(switch(tr("Steuerung sofort übernehmen", "Take control at once"), "ui-capture", s.cfg.input.capture_on_start, t, |s: &mut State| s.cfg.input.capture_on_start = !s.cfg.input.capture_on_start));
    let keys = card("settings-keys", t)
        .child(heading(tr("Tastenkürzel", "Shortcuts"), t))
        .child(line(tr("Freigeben / übernehmen", "Release / take"), keycap(&s.cfg.input.capture_toggle, t)))
        .child(line(tr("Trennen", "Disconnect"), keycap(&s.cfg.input.quit, t)));
    let about = card("settings-about", t)
        .child(heading(tr("Programm", "Program"), t))
        .child(line("Version", label(update::current_version(), t.text)))
        .child(line("Config", label(s.path.display().to_string(), t.text).truncate_middle().grow(1.0)))
        .child(row().child(button(if s.checking { tr("Prüfe …", "Checking …") } else { tr("Nach Updates suchen", "Check for updates") }, "update-check", t, false, check_update)));
    col().gap(16.0).child(look).child(play).child(start).child(keys).child(about)
}

// ---------------------------------------------------------------------------------- frame

fn sidebar(s: &State, t: Theme) -> El {
    let brand = row().gap(10.0).center_y().px(8.0).h(44.0)
        .child(gamepad(40.0, 1.8, accent()))
        .child(text("Tast2Controller").font(TextStyle::new(14.0, 700.0)).color(t.text));
    let mut nav = col().w(208.0).padding(14.0).gap(4.0).fill(t.card).child(brand).child(row().h(12.0));
    for tab in [Tab::Start, Tab::Keys, Tab::Mouse, Tab::Sheet, Tab::Live, Tab::Settings] {
        let on = s.tab == tab;
        nav = nav.child(row().key(format!("nav-{}", tab as u8)).h(38.0).px(12.0).gap(12.0).radius(10.0).center_y()
            .fill(if on { accent().alpha(0.16) } else { Color::WHITE.alpha(0.0) })
            .child(nav_icon(tab, if on { accent() } else { t.text_secondary }))
            .child(label(tab_name(tab), if on { t.text } else { t.text_secondary }))
            .on_press(move |s: &mut State| s.tab = tab));
    }
    let (title, _, color) = status(s);
    nav.child(row().grow(1.0))
        .child(row().gap(8.0).center_y().px(8.0).child(dot(color)).child(label(title, t.text)))
        .child(row().px(8.0).child(label(format!("Version {}", update::current_version()), t.text_secondary)))
}

fn tab_name(tab: Tab) -> &'static str {
    match tab {
        Tab::Start => "Start",
        Tab::Keys => tr("Tasten", "Keys"),
        Tab::Mouse => tr("Maus", "Mouse"),
        Tab::Sheet => tr("Spickzettel", "Cheat sheet"),
        Tab::Live => "Live",
        Tab::Settings => tr("Einstellungen", "Settings"),
    }
}

fn update_banner(s: &State, t: Theme) -> Option<El> {
    let rel = s.update.as_ref()?;
    let caption = if s.updating { tr("Aktualisiere …", "Updating …") } else { tr("Aktualisieren", "Update") };
    Some(row().key("update").gap(12.0).padding(12.0).radius(12.0).center_y().fill(accent().alpha(0.14)).border(1.0, accent().alpha(0.5))
        .child(label(format!("Version {} {}", rel.tag, tr("ist da", "is out")), t.text).grow(1.0))
        .child(button(caption, "update-install", t, true, install_update)))
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    set_language(&s.cfg.ui.language);
    let t = theme(&s.cfg.ui, cx.env().system_dark);
    LIVE.store(s.tab == Tab::Live && s.runner.is_some(), Ordering::Relaxed);
    if s.tab == Tab::Sheet {
        return row().w_full().h_full().fill(t.bg).child(sheet::page(s, t));
    }
    let body = match s.tab {
        Tab::Start => start_page(s, t),
        Tab::Keys => keys::page(s, t),
        Tab::Mouse => mouse::page(s, t),
        Tab::Live => live::page(s, t),
        Tab::Settings | Tab::Sheet => settings_page(s, t),
    };
    let mut main = col().grow(1.0).h_full().padding(24.0).gap(14.0)
        .child(text(tab_name(s.tab)).font(TextStyle::new(22.0, 700.0)).color(t.text));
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
    ("sheet", |s| demo(s, Tab::Sheet)),
    ("live", |s| {
        demo(s, Tab::Live);
        #[cfg(not(windows))]
        {
            let r = crate::platform::Runner::demo();
            s.live = r.controller_state();
            s.runner = Some(r);
        }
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
    // closing the main window also ends the overlay and the cheat sheet window
    let app = App::new(spec).on_close(|_, tx| tx.quit());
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
    // The live page follows the controller while it is shown.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_millis(33));
            if !LIVE.load(Ordering::Relaxed) {
                continue;
            }
            later(|s| {
                if let Some(r) = &s.runner {
                    s.live = r.controller_state();
                }
            });
        }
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
                        s.live_profile = r.active_profile();
                        let captured = r.is_capturing();
                        if captured && !s.capturing && s.cfg.ui.sheet_on_play {
                            s.tab = Tab::Sheet;
                        }
                        s.capturing = captured;
                        if r.is_finished() {
                            s.runner = None;
                            s.capturing = false;
                            s.live = Default::default();
                        }
                    }
                    sheet::sync(s);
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
