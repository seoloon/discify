mod commands;
mod errors;
mod spotify;
mod storage;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Manager, WindowEvent};

use spotify::playback::WidgetVisibility;

const WIDGET_LABEL: &str = "widget";
const SETTINGS_LABEL: &str = "settings";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_spotify_client_id,
            commands::set_spotify_client_id,
            commands::get_spotify_redirect_uri,
            commands::spotify_login,
            commands::spotify_logout,
            commands::spotify_is_authenticated,
            commands::player_get_state,
            commands::player_play,
            commands::player_pause,
            commands::player_next,
            commands::player_previous,
            commands::player_seek,
            commands::player_set_volume,
            commands::player_set_shuffle,
            commands::player_set_repeat,
            commands::player_get_devices,
            commands::player_transfer_device,
        ])
        .setup(|app| {
            let widget_visible = WidgetVisibility::new(true);
            app.manage(widget_visible.clone());
            spotify::playback::spawn(app.handle().clone(), widget_visible.clone());

            let show_widget = MenuItem::with_id(app, "show_widget", "Afficher le widget", true, None::<&str>)?;
            let hide_widget = MenuItem::with_id(app, "hide_widget", "Masquer le widget", true, None::<&str>)?;
            let open_settings = MenuItem::with_id(app, "open_settings", "Ouvrir les paramètres", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;

            let menu = Menu::with_items(
                app,
                &[&show_widget, &hide_widget, &open_settings, &separator, &quit],
            )?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show_widget" => {
                        if let Some(w) = app.get_webview_window(WIDGET_LABEL) {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                        app.state::<WidgetVisibility>().set(true);
                    }
                    "hide_widget" => {
                        if let Some(w) = app.get_webview_window(WIDGET_LABEL) {
                            let _ = w.hide();
                        }
                        app.state::<WidgetVisibility>().set(false);
                    }
                    "open_settings" => {
                        if let Some(w) = app.get_webview_window(SETTINGS_LABEL) {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Closing the settings window should hide it, not tear down the app —
            // the tray + widget window must keep running headless.
            if let Some(settings) = app.get_webview_window(SETTINGS_LABEL) {
                let settings_handle = settings.clone();
                settings.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = settings_handle.hide();
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
