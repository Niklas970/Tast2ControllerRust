//! The Windows parts the window uses; inert stand-ins elsewhere (screenshot preview only).

#[cfg(windows)]
pub(crate) use tast2controller::{
    input::windows,
    runner::{CaptureIn, Runner},
    tray,
};

#[cfg(not(windows))]
pub(crate) use stub::*;

#[cfg(not(windows))]
#[allow(dead_code)]
mod stub {
    use anyhow::{Result, bail};
    use tast2controller::config::Config;

    pub(crate) enum CaptureIn {
        Window(isize),
        OwnWindow,
    }

    pub(crate) struct Phase;
    impl Phase {
        pub(crate) fn label(&self) -> String {
            "Verbunden".into()
        }
    }

    pub(crate) struct RunState {
        pub(crate) phase: Phase,
    }

    pub(crate) struct Runner;
    impl Runner {
        pub(crate) fn start(_: &Config, _: CaptureIn) -> Result<Runner> {
            bail!("only on Windows")
        }
        pub(crate) fn set_capture(&self, _: bool) {}
        pub(crate) fn request_stop(&self) {}
        pub(crate) fn stop_and_wait(self) -> Result<()> {
            Ok(())
        }
        pub(crate) fn is_streaming(&self) -> bool {
            true
        }
        pub(crate) fn is_capturing(&self) -> bool {
            false
        }
        pub(crate) fn is_finished(&self) -> bool {
            false
        }
        pub(crate) fn run_state(&self) -> RunState {
            RunState { phase: Phase }
        }
    }

    pub(crate) mod windows {
        pub(crate) fn window_of_current_thread() -> Option<isize> {
            None
        }
        pub(crate) fn install_in_window(_: isize) -> anyhow::Result<()> {
            Ok(())
        }
    }

    pub(crate) mod tray {
        pub(crate) enum TrayEvent {
            Open,
            ToggleConnection,
            Quit,
        }
        pub(crate) struct Tray;
        impl Tray {
            pub(crate) fn spawn(_: &str, _: impl Fn(TrayEvent) + Send + 'static) -> anyhow::Result<Tray> {
                Ok(Tray)
            }
            pub(crate) fn set_status(&self, _: &str, _: bool) {}
        }
        pub(crate) fn hide_on_minimize(_: isize) -> anyhow::Result<()> {
            Ok(())
        }
        pub(crate) fn hide_window(_: isize) {}
        pub(crate) fn show_window(_: isize) {}
    }
}
