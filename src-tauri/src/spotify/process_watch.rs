//! Watches the OS process list for the Spotify desktop app itself (not its
//! playback state — see `spotify::playback` for that) and shows/hides the
//! widget window in step with it, gated behind
//! `WindowSettings::launch_with_spotify`.

use std::time::Duration;

use sysinfo::{ProcessRefreshKind, RefreshKind, System};
use tauri::{AppHandle, Manager};

use crate::spotify::playback::WidgetVisibility;
use crate::storage::settings;

const POLL_INTERVAL: Duration = Duration::from_secs(3);

#[cfg(target_os = "windows")]
const SPOTIFY_PROCESS_NAME: &str = "Spotify.exe";
#[cfg(not(target_os = "windows"))]
const SPOTIFY_PROCESS_NAME: &str = "Spotify";

fn is_process_running_named(system: &mut System, name: &str) -> bool {
    system.refresh_specifics(RefreshKind::new().with_processes(ProcessRefreshKind::new()));
    system.processes_by_name(std::ffi::OsStr::new(name)).next().is_some()
}

fn is_spotify_running(system: &mut System) -> bool {
    is_process_running_named(system, SPOTIFY_PROCESS_NAME)
}

pub fn spawn(app: AppHandle, widget_visible: WidgetVisibility) {
    tauri::async_runtime::spawn(async move {
        let mut system = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::new()),
        );
        // Baseline read at startup so enabling the feature mid-session (or
        // just starting the app while Spotify already happens to be open)
        // doesn't misfire a spurious "just launched" transition on the
        // very first tick.
        let mut was_running = is_spotify_running(&mut system);

        loop {
            tokio::time::sleep(POLL_INTERVAL).await;

            let enabled = settings::load(&app)
                .map(|s| s.window.launch_with_spotify)
                .unwrap_or(false);
            if !enabled {
                // Keep the baseline fresh while disabled so re-enabling the
                // toggle later doesn't immediately fire a stale transition.
                was_running = is_spotify_running(&mut system);
                continue;
            }

            let is_running = is_spotify_running(&mut system);
            if is_running && !was_running {
                if let Some(w) = app.get_webview_window(crate::WIDGET_LABEL) {
                    let _ = w.show();
                    let _ = w.set_focus();
                    widget_visible.set(true);
                }
            } else if !is_running && was_running {
                if let Some(w) = app.get_webview_window(crate::WIDGET_LABEL) {
                    let _ = w.hide();
                    widget_visible.set(false);
                }
            }
            was_running = is_running;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sanity check that the underlying `sysinfo` process scan actually
    /// finds a running process by image name on this OS/environment —
    /// spawns and kills its own throwaway child rather than depending on
    /// (or touching) any real application like Spotify.
    #[test]
    #[cfg(target_os = "windows")]
    fn detects_a_running_process_by_name() {
        let mut child = std::process::Command::new("ping")
            .args(["-n", "5", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("failed to spawn throwaway test process");

        // Give the process table a moment to reflect the new process.
        std::thread::sleep(Duration::from_millis(300));

        let mut system = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::new()),
        );
        assert!(
            is_process_running_named(&mut system, "PING.EXE"),
            "expected to detect the throwaway ping.exe process while it was running"
        );

        let _ = child.kill();
        let _ = child.wait();
    }
}
