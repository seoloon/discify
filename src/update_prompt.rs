// SPDX-License-Identifier: GPL-3.0-only
//! What the UI does when an update check ends: refresh Settings > System and,
//! once a new version is installed, ask "Restart now" or "Next launch".
use std::cell::RefCell;
use std::time::Duration;

use slint::{CloseRequestResponse, ComponentHandle, PhysicalPosition, Timer};

use crate::ui::UpdatePrompt;
use crate::{settings_window, update, win32};

thread_local! {
    static PROMPT: RefCell<Option<UpdatePrompt>> = const { RefCell::new(None) };
}

/// Runs on the UI thread. A check never runs again once an update is
/// installed, so the prompt appears once.
pub fn finished() {
    settings_window::refresh();
    if let update::Status::Ready(version) = update::status()
        && let Err(e) = show(&version)
    {
        eprintln!("update: cannot show the restart prompt: {e}");
    }
}

fn show(version: &str) -> Result<(), slint::PlatformError> {
    let ui = UpdatePrompt::new()?;
    ui.set_version(version.into());
    ui.on_restart(update::restart);
    ui.on_later(close);
    ui.window().on_close_requested(|| {
        close();
        CloseRequestResponse::HideWindow
    });
    if let Some((x, y)) = win32::centred_on_primary(380.0, 148.0) {
        ui.window().set_position(PhysicalPosition::new(x, y));
    }
    ui.show()?;
    PROMPT.with_borrow_mut(|p| *p = Some(ui));
    Ok(())
}

/// Hide, then drop outside the window's own callback.
fn close() {
    if let Some(ui) = PROMPT.with_borrow_mut(Option::take) {
        let _ = ui.hide();
        Timer::single_shot(Duration::ZERO, move || drop(ui));
    }
}
