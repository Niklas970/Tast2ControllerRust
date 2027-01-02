//! Starting with Windows, through the current user's `Run` registry key.

use anyhow::Result;

#[cfg(windows)]
mod imp {
    use anyhow::{bail, Result};
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE: &str = "Tast2Controller";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn enabled() -> bool {
        let (key, value) = (wide(KEY), wide(VALUE));
        let mut size = 0u32;
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        };
        r == ERROR_SUCCESS
    }

    pub fn set(on: bool) -> Result<()> {
        let (key, value) = (wide(KEY), wide(VALUE));
        let r = if on {
            let exe = std::env::current_exe()?;
            let command = wide(&format!("\"{}\"", exe.display()));
            unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    value.as_ptr(),
                    REG_SZ,
                    command.as_ptr().cast(),
                    (command.len() * 2) as u32,
                )
            }
        } else {
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) }
        };
        if r != ERROR_SUCCESS && !(r == ERROR_FILE_NOT_FOUND && !on) {
            bail!("the registry answered error {r}");
        }
        Ok(())
    }
}

/// Whether the program starts with Windows.
pub fn enabled() -> bool {
    #[cfg(windows)]
    return imp::enabled();
    #[cfg(not(windows))]
    false
}

/// Turns starting with Windows on or off.
pub fn set(on: bool) -> Result<()> {
    #[cfg(windows)]
    return imp::set(on);
    #[cfg(not(windows))]
    {
        let _ = on;
        anyhow::bail!("only on Windows")
    }
}
