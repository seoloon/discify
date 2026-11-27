// SPDX-License-Identifier: GPL-3.0-only
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use discify::{app, autostart, funky, hotkeys, settings, settings_window, tray, update, widget_window};

fn main() -> Result<(), slint::PlatformError> {
    update::wait_for_previous();
    widget_window::select_backend()?;
    widget_window::init(widget_window::create()?)?;
    app::apply_theme();
    app::start();

    if let Err(e) = autostart::set(settings::load().window.launch_with_session) {
        eprintln!("autostart: cannot update: {e}");
    }
    if let Err(e) = tray::init() {
        eprintln!("tray: {e}");
    }
    hotkeys::init();
    update::cleanup();
    if settings::load().window.auto_check_updates {
        update::check();
    }
    funky::sync(settings::load().appearance.funky_mode);
    // `discify --settings` opens the settings window at launch (dev/testing;
    // normally it is opened from the tray).
    if std::env::args().any(|a| a == "--settings") {
        settings_window::show();
    }

    let ran = slint::run_event_loop_until_quit();
    // A slider value still waiting for its debounced write (its timer died with the loop).
    if let Err(e) = settings::flush() {
        eprintln!("settings: not saved: {e}");
    }
    update::relaunch();
    ran
}
