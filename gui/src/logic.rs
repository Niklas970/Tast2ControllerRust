//! What the window does: state, connecting, pairing, power, profiles, updates.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use rune::{AppHandle, FileDialogOptions, TextEdit, Tx};
use tast2controller::config::{Binding, BindingDetail, Config};
use tast2controller::input::mapper::Mapper;
use tast2controller::power::{self, Power};
use tast2controller::regist::FoundConsole;
use tast2controller::controller::ControllerState;
use tast2controller::{DISCOVER_WAIT, autostart, cli, pick_for_pairing, profiles, psn, regist, resolve_host, templates, update};
use tast2controller_input::MouseConfig;

use crate::i18n::{set_language, tr};
use crate::keyboard::{bound_in};
use crate::platform::{CaptureIn, Runner, tray, windows};

pub(crate) static HANDLE: OnceLock<AppHandle<State>> = OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tab {
    Start,
    Keys,
    Mouse,
    Live,
    Sheet,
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
            PowerView::Unknown => tr("Zustand unbekannt", "State unknown").into(),
            PowerView::On => tr("Eingeschaltet", "On").into(),
            PowerView::Rest => tr("Im Ruhemodus", "In rest mode").into(),
            PowerView::Waking => tr("Wird eingeschaltet …", "Waking up …").into(),
            PowerView::Unreachable(e) => format!("{}: {e}", tr("Nicht erreichbar", "Not reachable")),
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
    /// Name typed for a new or renamed profile.
    pub(crate) profile_name: TextEdit,
    /// The open question of the mouse assistant.
    pub(crate) assistant: Option<usize>,
    /// What the virtual controller sends right now.
    pub(crate) live: ControllerState,
    /// The profile active in the running session.
    pub(crate) live_profile: String,
    /// Size of the area the cheat sheet can fill.
    pub(crate) sheet_area: (f32, f32),
    pub(crate) autostart: bool,
    /// The cheat sheet window and the overlay.
    pub(crate) floats: crate::sheet::Floats,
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
            (Config::default_config(), tr("Noch keine Config: zuerst die PS5 koppeln.", "No config yet: pair the PS5 first.").into())
        };
        set_language(&cfg.ui.language);
        let host = TextEdit::new(cfg.console.host.clone());
        State {
            saved: cfg.to_text().unwrap_or_default(),
            pairing_open: false,
            checking: false,
            shown_message: (String::new(), None),
            path,
            cfg,
            runner: None,
            status: tr("Nicht verbunden", "Not connected").into(),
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
            profile_name: TextEdit::new(""),
            assistant: None,
            live: ControllerState::default(),
            live_profile: String::new(),
            sheet_area: (800.0, 500.0),
            autostart: autostart::enabled(),
            floats: Default::default(),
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
            s.message = format!("{}: {e:#}", tr("Speichern fehlgeschlagen", "Saving failed"));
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
                "{} {} {} {} {}.",
                tr("Verbindung wird aufgebaut.", "Connecting."),
                s.cfg.input.capture_toggle,
                tr("gibt Maus und Tastatur frei,", "releases mouse and keyboard,"),
                s.cfg.input.quit,
                tr("trennt", "disconnects")
            );
        }
        Err(e) => s.message = format!("{}: {e:#}", tr("Start fehlgeschlagen", "Could not start")),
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
    match tray::Tray::spawn("Tast2ControllerRust", on_tray) {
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
        if s.cfg.ui.sheet_on_play {
            s.tab = Tab::Sheet;
        }
    }
}

pub(crate) fn stop(s: &mut State) {
    if let Some(r) = s.runner.take() {
        r.request_stop();
        let _ = r.stop_and_wait();
    }
    s.status = tr("Nicht verbunden", "Not connected").into();
    s.capturing = false;
}

pub(crate) fn later(f: impl FnOnce(&mut State) + Send + 'static) {
    if let Some(h) = HANDLE.get() {
        h.update(move |s, _| f(s));
    }
}

pub(crate) fn open_login(s: &mut State) {
    match psn::open_login_page() {
        Ok(()) => s.message = tr("Melde dich im Browser bei Sony an, kopiere danach die Adresse der Seite „redirect“.", "Sign in at Sony in your browser, then copy the address of the “redirect” page.").into(),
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
    s.message = tr("Frage Sony nach der Account-ID …", "Asking Sony for the account ID …").into();
    std::thread::spawn(move || {
        let res = psn::account_id_from_code(&code);
        later(move |s| {
            s.busy = false;
            match res {
                Ok(id) => {
                    s.account = Some(id.number);
                    s.redirect = TextEdit::new("");
                    s.message = tr("Account-ID geholt. Jetzt den Code der PS5 eintragen.", "Got the account ID. Now enter the PS5 code.").into();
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
        s.message = tr("Erst die Account-ID holen (Schritt 1).", "Get the account ID first (step 1).").into();
        return;
    };
    let Ok(pin) = s.pin.text.trim().parse::<u32>() else {
        s.message = tr("Der Code besteht aus den 8 Ziffern, die die PS5 anzeigt.", "The code is the 8 digits the PS5 shows.").into();
        return;
    };
    let host = s.host.text.trim().to_string();
    if host.is_empty() {
        s.message = match pick_for_pairing(&s.found) {
            Ok(_) => tr("Bitte die PS5 oben auswählen.", "Please pick the PS5 above.").into(),
            Err(_) if s.found.is_empty() => {
                tr("Keine PS5 gefunden: „PS5 suchen“ drücken oder die IP-Adresse eintragen.", "No PS5 found: press “Find PS5” or enter its IP address.").into()
            }
            Err(_) => tr("Bitte die PS5 oben auswählen (sie muss eingeschaltet sein).", "Please pick the PS5 above (it must be on).").into(),
        };
        return;
    }
    let path = s.path.clone();
    s.busy = true;
    s.message = tr("Koppeln …", "Pairing …").into();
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
                    s.message = tr("Gekoppelt. Du kannst jetzt verbinden.", "Paired. You can connect now.").into();
                    check_power(s);
                }
                Err(e) => s.message = format!("{}: {e:#}", tr("Koppeln fehlgeschlagen", "Pairing failed")),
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
                        s.message = tr("Keine PS5 im Netzwerk gefunden. Ist sie an und im selben Netz? Sonst die IP eintragen.", "No PS5 found on the network. Is it on and on the same network? Otherwise enter its IP.").into();
                    }
                    s.found = found;
                }
                Err(e) => s.message = format!("{}: {e:#}", tr("Suche fehlgeschlagen", "Search failed")),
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
            anyhow::bail!(tr("die PS5 ist nicht aufgewacht (Einstellungen › System › Energiesparen › „Einschalten der PS5 über das Netzwerk aktivieren“ an?)", "the PS5 did not wake (is Settings › System › Power Saving › “Enable Turning On PS5 from Network” on?)"))
        })();
        later(move |s| {
            s.power_busy = false;
            match res {
                Ok(p) => s.power = p,
                Err(e) => {
                    s.power = PowerView::Unknown;
                    s.message = format!("{}: {e:#}", tr("Einschalten fehlgeschlagen", "Waking failed"));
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
                Err(e) => s.message = format!("{}: {e:#}", tr("Ruhemodus fehlgeschlagen", "Rest mode failed")),
            }
        });
    });
}

pub(crate) fn console_label(c: &FoundConsole) -> String {
    format!("{} · {} · {}", c.name, c.ip, if c.awake { tr("an", "on") } else { tr("Ruhemodus", "rest mode") })
}

pub(crate) fn install_update(s: &mut State) {
    let Some(rel) = s.update.clone() else { return };
    if s.updating {
        return;
    }
    stop(s);
    s.updating = true;
    s.message = format!("{} {} …", tr("Lade", "Downloading"), rel.tag);
    std::thread::spawn(move || {
        let res = update::install(&rel).and_then(|exe| update::restart(&exe));
        match res {
            // the new version is running now
            Ok(()) => std::process::exit(0),
            Err(e) => later(move |s| {
                s.updating = false;
                s.message = format!("{}: {e:#}", tr("Update fehlgeschlagen", "Update failed"));
            }),
        }
    });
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
                format!("{} „{}“", tr("Vorlage hinzugefügt:", "Template added:"), tp.label)
            } else {
                format!("{} „{}“ ({} {})", tr("Vorlage übernommen:", "Template applied:"), tp.label, tr("ersetzt:", "replaced:"), replaced.join(", "))
            };
        }
        Err(e) => {
            s.cfg.profiles = before;
            s.message = format!("{}: {e:#}", tr("Vorlage passt nicht zur Config", "Template does not fit the config"));
        }
    }
}

pub(crate) fn remove_profile(s: &mut State) {
    let i = sel_index(s);
    if s.cfg.profiles.len() <= 1 {
        s.message = tr("Das letzte Profil bleibt stehen.", "The last profile stays.").into();
        return;
    }
    let removed = s.cfg.profiles.remove(i);
    if let Err(e) = Mapper::new(&s.cfg) {
        s.cfg.profiles.insert(i, removed);
        s.message = format!("{}: {e:#}", tr("Profil wird noch gebraucht", "Profile is still in use"));
        return;
    }
    if s.cfg.input.start_profile.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(&removed.name)) {
        s.cfg.input.start_profile = None;
    }
    s.sel = i.saturating_sub(1);
    s.message = format!("{} „{}“", tr("Profil gelöscht:", "Profile deleted:"), removed.name);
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
                Ok(None) => s.message = tr("Du hast die neueste Version.", "You have the latest version.").into(),
                Err(e) => s.message = format!("{}: {e:#}", tr("Update-Prüfung fehlgeschlagen", "Update check failed")),
            }
        });
    });
}

/// The binding of `key` in the shown profile.
pub(crate) fn bound<'a>(s: &'a State, key: &str) -> Option<(&'a String, &'a Binding)> {
    bound_in(s.cfg.profiles.get(sel_index(s))?, key)
}

/// Changes the binding of `key`; keeps the old one when the result would be invalid.
fn change_binding(s: &mut State, key: &str, new: Option<Binding>) {
    let old_name = bound(s, key).map(|(n, _)| n.clone());
    let i = sel_index(s);
    let Some(p) = s.cfg.profiles.get_mut(i) else { return };
    let before = p.bind.clone();
    if let Some(n) = old_name {
        p.bind.remove(&n);
    }
    if let Some(b) = new {
        p.bind.insert(key.to_string(), b);
    }
    match Mapper::new(&s.cfg) {
        Ok(_) => s.message = tr("Gespeichert, gilt ab der nächsten Verbindung.", "Saved, applies from the next connection.").into(),
        Err(e) => {
            if let Some(p) = s.cfg.profiles.get_mut(i) {
                p.bind = before;
            }
            s.message = format!("{}: {e:#}", tr("Ungültig", "Invalid"));
        }
    }
}

/// Binds `key` to `action` (`None` removes it).
pub(crate) fn bind(s: &mut State, key: &str, action: Option<String>) {
    change_binding(s, key, action.map(Binding::Simple));
}

fn detail_of(b: &Binding) -> BindingDetail {
    match b {
        Binding::Detailed(d) => d.clone(),
        Binding::Simple(a) => BindingDetail { action: a.clone(), value: None, toggle: false, turbo_hz: None, x: None, y: None, profile: None },
    }
}

/// Toggle (press once to hold) or turbo (repeat while held) of a bound key.
pub(crate) fn set_mode(s: &mut State, key: &str, toggle: bool, turbo: bool) {
    let Some(mut d) = bound(s, key).map(|(_, b)| detail_of(b)) else { return };
    d.toggle = toggle;
    d.turbo_hz = turbo.then_some(d.turbo_hz.unwrap_or(12.0));
    let simple = !d.toggle && d.turbo_hz.is_none() && d.value.is_none() && d.x.is_none() && d.y.is_none() && d.profile.is_none();
    let b = if simple { Binding::Simple(d.action) } else { Binding::Detailed(d) };
    change_binding(s, key, Some(b));
}

// ------------------------------------------------------------------------------------ profiles

fn added(s: &mut State, result: anyhow::Result<usize>) {
    match result {
        Ok(i) => {
            s.sel = i;
            s.profile_name = TextEdit::new("");
            let name = s.cfg.profiles[i].name.clone();
            s.message = format!("{} „{name}“", tr("Neues Profil:", "New profile:"));
        }
        Err(e) => s.message = format!("{e:#}"),
    }
}

pub(crate) fn new_profile(s: &mut State) {
    let typed = s.profile_name.text.clone();
    let name = if typed.trim().is_empty() { tr("profil", "profile").to_string() } else { typed };
    let r = profiles::create(&mut s.cfg, &name);
    added(s, r);
}

pub(crate) fn copy_profile(s: &mut State) {
    let i = sel_index(s);
    let r = profiles::duplicate(&mut s.cfg, i);
    added(s, r);
}

pub(crate) fn rename_profile(s: &mut State) {
    let (i, name) = (sel_index(s), s.profile_name.text.clone());
    match profiles::rename(&mut s.cfg, i, &name) {
        Ok(()) => s.profile_name = TextEdit::new(""),
        Err(e) => s.message = format!("{e:#}"),
    }
}

pub(crate) fn export_profile(s: &mut State, tx: &mut Tx) {
    let i = sel_index(s);
    let Some(name) = s.cfg.profiles.get(i).map(|p| p.name.clone()) else { return };
    let text = match profiles::export(&s.cfg, i) {
        Ok(t) => t,
        Err(e) => {
            s.message = format!("{e:#}");
            return;
        }
    };
    let options = FileDialogOptions { title: tr("Profil speichern", "Save profile").into(), file_name: Some(format!("{name}.toml")), ..Default::default() }
        .filter("TOML", &["toml"]);
    tx.save_file(options, move |s: &mut State, result, _| match result {
        Ok(Some(path)) => match std::fs::write(&path, &text) {
            Ok(()) => s.message = format!("{} {}", tr("Gespeichert:", "Saved:"), path.display()),
            Err(e) => s.message = format!("{}: {e}", tr("Speichern fehlgeschlagen", "Saving failed")),
        },
        Ok(None) => {}
        Err(e) => s.message = e.to_string(),
    });
}

pub(crate) fn import_profile(_: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions { title: tr("Profil laden", "Load profile").into(), ..Default::default() }.filter("TOML", &["toml"]);
    tx.open_file(options, |s: &mut State, result, _| match result {
        Ok(Some(path)) => {
            let r = std::fs::read_to_string(&path).map_err(anyhow::Error::from).and_then(|t| profiles::import(&mut s.cfg, &t));
            added(s, r);
        }
        Ok(None) => {}
        Err(e) => s.message = e.to_string(),
    });
}

// ------------------------------------------------------------------------------------ mouse assistant

/// (question, answer a, answer b); each answer nudges the mouse settings.
pub(crate) type Answer = (&'static str, &'static str, fn(&mut MouseConfig));

pub(crate) struct Question {
    pub(crate) de: &'static str,
    pub(crate) en: &'static str,
    pub(crate) answers: [Answer; 2],
}

pub(crate) const QUESTIONS: &[Question] = &[
    Question {
        de: "Bewege die Maus ganz langsam. Was macht die Kamera?",
        en: "Move the mouse very slowly. What does the camera do?",
        answers: [
            ("Sie bleibt stehen", "It does not move", |m| m.anti_deadzone += 0.03),
            ("Sie springt los", "It jumps", |m| m.anti_deadzone -= 0.03),
        ],
    },
    Question {
        de: "Wisch einmal über das Mauspad. Wie weit dreht sich die Kamera?",
        en: "Swipe once across the mouse pad. How far does the camera turn?",
        answers: [
            ("Zu wenig", "Too little", |m| m.sensitivity *= 1.2),
            ("Zu viel", "Too much", |m| m.sensitivity /= 1.2),
        ],
    },
    Question {
        de: "Ziele auf etwas Kleines. Wie fühlt es sich an?",
        en: "Aim at something small. How does it feel?",
        answers: [
            ("Zu zittrig", "Too jittery", |m| {
                m.smoothing_ms += 4.0;
                m.curve += 0.15;
            }),
            ("Zu träge", "Too sluggish", |m| {
                m.smoothing_ms -= 3.0;
                m.curve -= 0.15;
            }),
        ],
    },
];

// ------------------------------------------------------------------------------------ settings

pub(crate) fn set_autostart(s: &mut State) {
    let on = !s.autostart;
    match autostart::set(on) {
        Ok(()) => s.autostart = on,
        Err(e) => s.message = format!("Autostart: {e:#}"),
    }
}
