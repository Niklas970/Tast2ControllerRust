//! tast2controller: keyboard and mouse as a DualSense for a PS5 (Remote Play, input only).
//! One program: without arguments it opens the window (Rune, like the Schmidhome desktop app);
//! with arguments it is the command line (`tast2controller --help`).
//!
//! On other systems than Windows the window only exists as a preview with demo data, to render
//! screenshots: `cargo run --release -- --scene start --snap start.png --theme dark`.

mod i18n;
mod keyboard;
mod keys;
mod live;
mod logic;
mod mouse;
mod platform;
mod sheet;
mod theme;
mod view;
mod widgets;

fn main() {
    #[cfg(windows)]
    {
        if std::env::args().len() > 1 && !rune::is_headless() {
            tast2controller::cli::main();
            return;
        }
        tast2controller::cli::detach_own_console();
        // one window only: a second start shows the running one and quits
        let Some(_lock) = platform::tray::claim_single_instance() else {
            platform::tray::activate_running();
            return;
        };
        tast2controller::update::cleanup_old();
        view::run();
    }
    #[cfg(not(windows))]
    {
        if rune::is_headless() {
            view::run();
        } else if std::env::args().len() > 1 {
            tast2controller::cli::main();
        } else {
            eprintln!("the window is only available on Windows; try `tast2controller --help`");
        }
    }
}
