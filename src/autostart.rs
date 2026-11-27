// SPDX-License-Identifier: GPL-3.0-only
//! Launch with the Windows session via `HKCU\...\CurrentVersion\Run\Discify`.
use std::path::Path;

use windows::Win32::Foundation::{E_FAIL, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_BINARY, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW};
use windows::core::{HSTRING, w};

const RUN_KEY: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
/// Task Manager's Startup tab "enabled" flag for a Run entry (as legacy `auto-launch`).
const APPROVED_KEY: windows::core::PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
const APPROVED_ENABLED: [u8; 12] = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const VALUE: windows::core::PCWSTR = w!("Discify");

/// Run-key command line: the exe path, quoted so paths with spaces work.
pub fn run_command(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

/// Register or unregister autostart. Called on every startup with
/// `settings.window.launch_with_session`, so a removed, moved or
/// Task-Manager-disabled entry is reconciled.
pub fn set(enabled: bool) -> windows::core::Result<()> {
    unsafe {
        if !enabled {
            let deleted = |key| match RegDeleteKeyValueW(HKEY_CURRENT_USER, key, VALUE) {
                ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
                e => e.ok(),
            };
            return deleted(RUN_KEY).and(deleted(APPROVED_KEY));
        }
        let exe = std::env::current_exe().map_err(|e| windows::core::Error::new(E_FAIL, e.to_string()))?;
        let cmd = HSTRING::from(run_command(&exe));
        let bytes = (cmd.len() + 1) * 2; // UTF-16 incl. NUL
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE, REG_SZ.0, Some(cmd.as_ptr().cast()), bytes as u32).ok()?;
        let approved: WIN32_ERROR = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            APPROVED_KEY,
            VALUE,
            REG_BINARY.0,
            Some(APPROVED_ENABLED.as_ptr().cast()),
            APPROVED_ENABLED.len() as u32,
        );
        approved.ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_command_quotes_paths_with_spaces() {
        let exe = Path::new(r"C:\Program Files\Discify\discify.exe");
        assert_eq!(run_command(exe), r#""C:\Program Files\Discify\discify.exe""#);
    }
}
