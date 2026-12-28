//! What the window does: state, connecting, pairing, power, profiles, updates.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use rune::{AppHandle, TextEdit};
use tast2controller::config::{Binding, Config};
use tast2controller::input::keys;
use tast2controller::input::mapper::Mapper;
use tast2controller::power::{self, Power};
use tast2controller::regist::FoundConsole;
use tast2controller::{DISCOVER_WAIT, cli, pick_for_pairing, psn, regist, resolve_host, templates, update};
use tast2controller_input::MouseConfig;

use crate::platform::{CaptureIn, Runner, tray, windows};

pub(crate) static HANDLE: OnceLock<AppHandle<State>> = OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tab {
    Start,
    Keys,
    Mouse,
    Settings,
}

/// What the settings window knows about the paired PS5's power.
#[derive(Clone, PartialEq)]
pub(crate) enum PowerView {
    Unknown,
    On,
    Rest,
    Waking,
    Unreachable(String),
}

impl PowerView {
    pub(crate) fn label(&self) -> String {
        match self {
            PowerView::Unknown => "Zustand unbekannt".into(),
            PowerView::On => "Eingeschaltet".into(),
            PowerView::Rest => "Im Ruhemodus".into(),
            PowerView::Waking => "Wird eingeschaltet …".into(),
            PowerView::Unreachable(e) => format!("Nicht erreichbar: {e}"),
        }
    }
}

pub(crate) struct State {
    /// The config as last loaded or saved; the window saves by itself when `cfg` differs.
    pub(crate) saved: String,
    /// Whether the pairing card is open (always when not paired yet).
    pub(crate) pairing_open: bool,
    pub(crate) checking: bool,
    /// The message on screen and since when; it disappears after a few seconds.
    pub(crate) shown_message: (String, Option<std::time::Instant>),
    pub(crate) path: PathBuf,
    pub(crate) cfg: Config,
    pub(crate) runner: Option<Runner>,
    pub(crate) status: String,
    pub(crate) message: String,
    pub(crate) tab: Tab,
    /// Profile shown on the Keys and Mouse tabs.
    pub(crate) sel: usize,
    // pairing
    pub(crate) redirect: TextEdit,
    pub(crate) account: Option<u64>,
    /// Manual IP address, only needed when the search finds nothing.
    pub(crate) host: TextEdit,
    pub(crate) pin: TextEdit,
    pub(crate) busy: bool,
    /// Consoles found by the last network search.
    pub(crate) found: Vec<FoundConsole>,
    pub(crate) searching: bool,
    /// The key picked on the drawn keyboard (its config name).
    pub(crate) key: Option<&'static str>,
    pub(crate) templates_open: bool,
    // self-update
    pub(crate) update: Option<update::Release>,
    pub(crate) updating: bool,
    /// Whether this window feeds the capture host (subclassed once, on first connect).
    pub(crate) capture_ready: bool,
    /// Whether keyboard and mouse go to the PS5 right now.
    pub(crate) capturing: bool,
    // power of the paired PS5
    pub(crate) power: PowerView,
    pub(crate) power_busy: bool,
    /// The settings window, once found (for the tray and for capturing).
    pub(crate) hwnd: Option<isize>,
    pub(crate) tray: Option<tray::Tray>,
}

impl Default for State {
    fn default() -> Self {
        let path = cli::default_config_path();
        let (cfg, message) = if path.exists() {
            match Config::load(&path) {
                Ok(c) => (c, String::new()),
                Err(e) => (Config::default_config(), format!("Config nicht geladen: {e:#}")),
            }
        } else {
            (Config::default_config(), "Noch keine Config: zuerst die PS5 koppeln.".into())
        };
        let host = TextEdit::new(cfg.console.host.clone());
        State {
            saved: cfg.to_text().unwrap_or_default(),
            pairing_open: false,
            checking: false,
            shown_message: (String::new(), None),
            path,
            cfg,
            runner: None,
            status: "Nicht verbunden".into(),
            message,
            tab: Tab::Start,
            sel: 0,
            redirect: TextEdit::new(""),
            account: None,
            host,
            pin: TextEdit::new(""),
            busy: false,
            found: Vec::new(),
            searching: false,
            key: None,
            templates_open: false,
            update: None,
            updating: false,
            capture_ready: false,
            capturing: false,
            power: PowerView::Unknown,
            power_busy: false,
            hwnd: None,
            tray: None,
        }
    }
}

pub(crate) fn sel_index(s: &State) -> usize {
    s.sel.min(s.cfg.profiles.len().saturating_sub(1))
}

pub(crate) fn nudge(s: &mut State, f: impl Fn(&mut MouseConfig)) {
    let i = sel_index(s);
    if let Some(p) = s.cfg.profiles.get_mut(i) {
        f(&mut p.mouse.engine);
        p.mouse.engine = p.mouse.engine.clone().sanitized();
    }
}

/// Hides a message 6 seconds after it appeared.
pub(crate) fn fade_message(s: &mut State) {
    if s.message.is_empty() {
        s.shown_message = (String::new(), None);
    } else if s.shown_message.0 != s.message {
        s.shown_message = (s.message.clone(), Some(std::time::Instant::now()));
    } else if s.shown_message.1.is_some_and(|t| t.elapsed() > Duration::from_secs(6)) {
        s.message.clear();
    }
}

/// Saves the config when it changed since the last save (called twice a second).
pub(crate) fn autosave(s: &mut State) {
    let Ok(text) = s.cfg.to_text() else { return };
    if text == s.saved {
        return;
    }
    match s.cfg.save(&s.path) {
        Ok(()) => s.saved = text,
        Err(e) => {
            s.saved = text; // don't retry every half second; the next change tries again
            s.message = format!("Speichern fehlgeschlagen: {e:#}");
        }
    }
}

pub(crate) fn start(s: &mut State) {
    if s.runner.is_some() {
        return;
    }
    if let Err(e) = s.cfg.credentials() {
        s.message = format!("{e:#}");
        return;
    }
    // Capture in this window; fall back to the small capture window if that fails.
    let capture_in = match capture_target(s) {
        Ok(hwnd) => CaptureIn::Window(hwnd),
        Err(e) => {
            log::warn!("capturing in the settings window failed, using an own window: {e:#}");
            CaptureIn::OwnWindow
        }
    };
    match Runner::start(&s.cfg, capture_in) {
        Ok(r) => {
            s.runner = Some(r);
            s.message = format!(
                "Verbindung wird aufgebaut. {} gibt Maus und Tastatur frei oder holt sie zurück, {} trennt.",
                s.cfg.input.capture_toggle, s.cfg.input.quit
            );
        }
        Err(e) => s.message = format!("Start fehlgeschlagen: {e:#}"),
    }
}

/// This window's handle, prepared for capturing. Runs on the UI thread, which owns the window.
pub(crate) fn capture_target(s: &mut State) -> anyhow::Result<isize> {
    let hwnd = s.hwnd.or_else(windows::window_of_current_thread)
        .ok_or_else(|| anyhow::anyhow!("settings window not found"))?;
    if !s.capture_ready {
        windows::install_in_window(hwnd)?;
        s.capture_ready = true;
    }
    Ok(hwnd)
}

/// Finds the settings window, makes minimizing hide it to the tray and shows the tray icon.
/// Runs on the UI thread; retries a few times while the window isn't visible yet.
pub(crate) fn init_window(s: &mut State, tries: u32) {
    let Some(hwnd) = windows::window_of_current_thread() else {
        if tries > 0 {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                later(move |s| init_window(s, tries - 1));
            });
        }
        return;
    };
    s.hwnd = Some(hwnd);
    if let Err(e) = tray::hide_on_minimize(hwnd) {
        log::warn!("minimize to tray: {e:#}");
    }
    match tray::Tray::spawn("Tast2ControllerRust: nicht verbunden", on_tray) {
        Ok(t) => s.tray = Some(t),
        Err(e) => log::warn!("tray icon: {e:#}"),
    }
    if s.cfg.ui.start_in_tray && s.tray.is_some() {
        tray::hide_window(hwnd);
    }
    if s.cfg.ui.connect_on_launch && s.cfg.credentials().is_ok() {
        start(s);
    }
}

pub(crate) fn on_tray(ev: tray::TrayEvent) {
    match ev {
        tray::TrayEvent::Open => later(|s| {
            if let Some(h) = s.hwnd {
                tray::show_window(h);
            }
        }),
        tray::TrayEvent::ToggleConnection => later(|s| {
            if s.runner.is_some() {
                stop(s);
            } else {
                start(s);
            }
        }),
        tray::TrayEvent::Quit => later(|s| {
            stop(s);
            s.tray = None;
            std::process::exit(0);
        }),
    }
}

pub(crate) fn take_input(s: &mut State) {
    if let Some(r) = &s.runner {
        r.set_capture(true);
    }
}

pub(crate) fn stop(s: &mut State) {
    if let Some(r) = s.runner.take() {
        r.request_stop();
        let _ = r.stop_and_wait();
    }
    s.status = "Nicht verbunden".into();
    s.capturing = false;
}

pub(crate) fn later(f: impl FnOnce(&mut State) + Send + 'static) {
    if let Some(h) = HANDLE.get() {
        h.update(move |s, _| f(s));
    }
}

pub(crate) fn open_login(s: &mut State) {
    match psn::open_login_page() {
        Ok(()) => s.message = "Melde dich im Browser bei Sony an, kopiere danach die Adresse der Seite „redirect“.".into(),
        Err(e) => s.message = format!("{e:#}"),
    }
}

pub(crate) fn fetch_account(s: &mut State) {
    if s.busy {
        return;
    }
    let code = match psn::code_from_redirect(&s.redirect.text) {
        Ok(c) => c,
        Err(e) => {
            s.message = format!("{e:#}");
            return;
        }
    };
    s.busy = true;
    s.message = "Frage Sony nach der Account-ID …".into();
    std::thread::spawn(move || {
        let res = psn::account_id_from_code(&code);
        later(move |s| {
            s.busy = false;
            match res {
                Ok(id) => {
                    s.account = Some(id.number);
                    s.redirect = TextEdit::new("");
                    s.message = "Account-ID geholt. Jetzt den Code der PS5 eintragen.".into();
                }
                Err(e) => s.message = format!("{e:#}"),
            }
        });
    });
}

pub(crate) fn pair(s: &mut State) {
    if s.busy {
        return;
    }
    let Some(account) = s.account else {
        s.message = "Erst die Account-ID holen (Schritt 1).".into();
        return;
    };
    let Ok(pin) = s.pin.text.trim().parse::<u32>() else {
        s.message = "Der Code besteht aus den 8 Ziffern, die die PS5 anzeigt.".into();
        return;
    };
    let host = s.host.text.trim().to_string();
    if host.is_empty() {
        s.message = match pick_for_pairing(&s.found) {
            Ok(_) => "Bitte die PS5 oben auswählen.".into(),
            Err(_) if s.found.is_empty() => {
                "Keine PS5 gefunden: „PS5 suchen“ drücken oder die IP-Adresse eintragen.".into()
            }
            Err(_) => "Bitte die PS5 oben auswählen (sie muss eingeschaltet sein).".into(),
        };
        return;
    }
    let path = s.path.clone();
    s.busy = true;
    s.message = "Koppeln …".into();
    std::thread::spawn(move || {
        let res = (|| -> anyhow::Result<Config> {
            let ip = resolve_host(&host)?;
            let reg = regist::register(ip, pin, account.to_le_bytes())?;
            cli::save_registration(&path, &host, &reg)?;
            Config::load(&path)
        })();
        later(move |s| {
            s.busy = false;
            match res {
                Ok(cfg) => {
                    s.cfg = cfg;
                    s.pin = TextEdit::new("");
                    s.saved = s.cfg.to_text().unwrap_or_default();
                    s.pairing_open = false;
                    s.message = "Gekoppelt. Du kannst jetzt verbinden.".into();
                    check_power(s);
                }
                Err(e) => s.message = format!("Koppeln fehlgeschlagen: {e:#}"),
            }
        });
    });
}

pub(crate) fn search(s: &mut State) {
    if s.searching {
        return;
    }
    s.searching = true;
    std::thread::spawn(move || {
        let res = regist::discover(DISCOVER_WAIT);
        later(move |s| {
            s.searching = false;
            match res {
                Ok(found) => {
                    // preselect the console when the choice is clear
                    if (s.host.text.trim().is_empty()
                        || !found.iter().any(|c| c.ip.to_string() == s.host.text.trim()))
                        && let Ok(c) = pick_for_pairing(&found)
                    {
                        s.host = TextEdit::new(c.ip.to_string());
                    }
                    if found.is_empty() {
                        s.message = "Keine PS5 im Netzwerk gefunden. Ist sie an und im selben Netz? Sonst die IP unten eintragen.".into();
                    }
                    s.found = found;
                }
                Err(e) => s.message = format!("Suche fehlgeschlagen: {e:#}"),
            }
        });
    });
}

/// Asks the paired PS5 whether it is on (in the background).
pub(crate) fn check_power(s: &mut State) {
    if s.power_busy || s.cfg.credentials().is_err() {
        return;
    }
    s.power_busy = true;
    let cfg = s.cfg.clone();
    std::thread::spawn(move || {
        let res = power::status(&cfg);
        later(move |s| {
            s.power_busy = false;
            s.power = match res {
                Ok((_, Power::On)) => PowerView::On,
                Ok((_, Power::Rest)) => PowerView::Rest,
                Err(e) => PowerView::Unreachable(format!("{e:#}")),
            };
        });
    });
}

pub(crate) fn wake(s: &mut State) {
    if s.power_busy {
        return;
    }
    s.power_busy = true;
    s.power = PowerView::Waking;
    let cfg = s.cfg.clone();
    std::thread::spawn(move || {
        let res = (|| -> anyhow::Result<PowerView> {
            power::wake(&cfg)?;
            // the PS5 takes a while; ask until it is on (wakeups are UDP: repeat them)
            for i in 0..20 {
                std::thread::sleep(Duration::from_secs(2));
                if let Ok((_, Power::On)) = power::status(&cfg) {
                    return Ok(PowerView::On);
                }
                if i % 5 == 4 {
                    let _ = power::wake(&cfg);
                }
            }
            anyhow::bail!("die PS5 ist nicht aufgewacht (Einstellungen › System › Energiesparen › „Einschalten der PS5 über das Netzwerk aktivieren“ an?)")
        })();
        later(move |s| {
            s.power_busy = false;
            match res {
                Ok(p) => s.power = p,
                Err(e) => {
                    s.power = PowerView::Unknown;
                    s.message = format!("Einschalten fehlgeschlagen: {e:#}");
                }
            }
        });
    });
}

pub(crate) fn rest(s: &mut State) {
    if s.power_busy {
        return;
    }
    // rest mode needs its own control connection: end ours first
    stop(s);
    s.power_busy = true;
    let cfg = s.cfg.clone();
    std::thread::spawn(move || {
        let res = power::sleep(&cfg);
        later(move |s| {
            s.power_busy = false;
            match res {
                Ok(_) => s.power = PowerView::Rest,
                Err(e) => s.message = format!("Ruhemodus fehlgeschlagen: {e:#}"),
            }
        });
    });
}

pub(crate) fn console_label(c: &FoundConsole) -> String {
    format!("{} · {} · {}", c.name, c.ip, if c.awake { "an" } else { "Ruhemodus" })
}

pub(crate) fn install_update(s: &mut State) {
    let Some(rel) = s.update.clone() else { return };
    if s.updating {
        return;
    }
    stop(s);
    s.updating = true;
    s.message = format!("Lade {} …", rel.tag);
    std::thread::spawn(move || {
        let res = update::install(&rel).and_then(|exe| update::restart(&exe));
        match res {
            // the new version is running now
            Ok(()) => std::process::exit(0),
            Err(e) => later(move |s| {
                s.updating = false;
                s.message = format!("Update fehlgeschlagen: {e:#}");
            }),
        }
    });
}

pub(crate) fn action_label(b: &Binding) -> String {
    match b {
        Binding::Simple(a) => a.clone(),
        Binding::Detailed(d) => d.action.clone(),
    }
}

pub(crate) fn apply_template(s: &mut State, n: usize) {
    let Some(tp) = templates::TEMPLATES.get(n) else { return };
    let before = s.cfg.profiles.clone();
    let res = templates::apply(&mut s.cfg, tp).and_then(|replaced| Mapper::new(&s.cfg).map(|_| replaced));
    match res {
        Ok(replaced) => {
            let first = tp.profiles().ok().and_then(|p| p.first().map(|p| p.name.clone()));
            if let Some(i) = first.and_then(|f| s.cfg.profiles.iter().position(|p| p.name.eq_ignore_ascii_case(&f))) {
                s.sel = i;
            }
            s.message = if replaced.is_empty() {
                format!("Vorlage „{}“ hinzugefügt.", tp.label)
            } else {
                format!("Vorlage „{}“ übernommen, ersetzt: {}.", tp.label, replaced.join(", "))
            };
        }
        Err(e) => {
            s.cfg.profiles = before;
            s.message = format!("Vorlage passt nicht zur Config: {e:#}");
        }
    }
}

pub(crate) fn remove_profile(s: &mut State) {
    let i = sel_index(s);
    if s.cfg.profiles.len() <= 1 {
        s.message = "Das letzte Profil bleibt stehen.".into();
        return;
    }
    let removed = s.cfg.profiles.remove(i);
    if let Err(e) = Mapper::new(&s.cfg) {
        s.cfg.profiles.insert(i, removed);
        s.message = format!("Profil wird noch gebraucht: {e:#}");
        return;
    }
    if s.cfg.input.start_profile.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&removed.name)) {
        s.cfg.input.start_profile = None;
    }
    s.sel = i.saturating_sub(1);
    s.message = format!("Profil „{}“ gelöscht.", removed.name);
}

pub(crate) fn check_update(s: &mut State) {
    if s.checking {
        return;
    }
    s.checking = true;
    std::thread::spawn(|| {
        let res = update::check();
        later(move |s| {
            s.checking = false;
            match res {
                Ok(Some(rel)) => s.update = Some(rel),
                Ok(None) => s.message = "Du hast die neueste Version.".into(),
                Err(e) => s.message = format!("Update-Prüfung fehlgeschlagen: {e:#}"),
            }
        });
    });
}

/// The binding of `key` in the shown profile, under whatever spelling the config uses.
pub(crate) fn bound<'a>(s: &'a State, key: &str) -> Option<(&'a String, &'a Binding)> {
    let p = s.cfg.profiles.get(sel_index(s))?;
    let want = keys::parse(key)?;
    p.bind.iter().find(|(input, _)| keys::parse(input) == Some(want))
}

/// Binds `key` to `action` (`None` removes it); keeps the old binding when the result is invalid.
pub(crate) fn bind(s: &mut State, key: &str, action: Option<String>) {
    let old_name = bound(s, key).map(|(n, _)| n.clone());
    let i = sel_index(s);
    let Some(p) = s.cfg.profiles.get_mut(i) else { return };
    let before = p.bind.clone();
    if let Some(n) = old_name {
        p.bind.remove(&n);
    }
    if let Some(a) = action {
        p.bind.insert(key.to_string(), Binding::Simple(a));
    }
    match Mapper::new(&s.cfg) {
        Ok(_) => s.message = "Gespeichert, gilt ab der nächsten Verbindung.".into(),
        Err(e) => {
            if let Some(p) = s.cfg.profiles.get_mut(i) {
                p.bind = before;
            }
            s.message = format!("Ungültig: {e:#}");
        }
    }
}
