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
    use tast2controller::controller::{ControllerState, button};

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
        /// A running session for the screenshot scenes.
        pub(crate) fn demo() -> Runner {
            Runner
        }
        pub(crate) fn active_profile(&self) -> String {
            "shooter".into()
        }
        /// A made-up state for the screenshot of the live page.
        pub(crate) fn controller_state(&self) -> ControllerState {
            ControllerState {
                buttons: button::CROSS | button::L1,
                r2: 255,
                l2: 90,
                left_y: -30000,
                right_x: 18000,
                right_y: -9000,
                ..ControllerState::default()
            }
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
