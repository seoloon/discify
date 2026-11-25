#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use discify::{app, autostart, hotkeys, settings, tray, widget_window};

fn main() -> Result<(), slint::PlatformError> {
    widget_window::select_backend()?;
    widget_window::init(widget_window::create()?)?;
    app::apply_theme();
    app::start();

    if let Err(e) = autostart::set(settings::load().window.launch_with_session) {
        eprintln!("Impossible de mettre à jour le lancement au démarrage : {e}");
    }
    if let Err(e) = tray::init() {
        eprintln!("tray: {e}");
    }
    hotkeys::init();

    slint::run_event_loop_until_quit()
}
