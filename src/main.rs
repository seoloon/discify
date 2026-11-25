#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use discify::{app, autostart, hotkeys, settings, tray, ui, widget_window};
use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        // No taskbar button from the first frame (applies to every window).
        .with_winit_window_attributes_hook(|attrs| attrs.with_skip_taskbar(true))
        .select()?;

    let ui = ui::WidgetWindow::new()?;
    widget_window::init(ui)?;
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
