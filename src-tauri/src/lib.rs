mod appearance;
mod commands;
mod errors;
mod palette;
mod spotify;
mod storage;
mod window;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use spotify::playback::WidgetVisibility;
use storage::settings;

pub(crate) const WIDGET_LABEL: &str = "widget";
const SETTINGS_LABEL: &str = "settings";
const TOGGLE_WIDGET_SHORTCUT: &str = "CmdOrCtrl+Alt+D";

fn toggle_widget_visibility(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window(WIDGET_LABEL) else {
        return;
    };
    let now_visible = !window.is_visible().unwrap_or(true);
    if now_visible {
        let _ = window.show();
        let _ = window.set_focus();
    } else {
        let _ = window.hide();
    }
    app.state::<WidgetVisibility>().set(now_visible);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_widget_visibility(app);
                    }
                })
                .build(),
        )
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
            commands::get_window_behavior,
            commands::set_widget_locked,
            commands::set_widget_click_through,
            commands::set_widget_resizable,
            commands::set_widget_size_scale,
            commands::set_widget_hide_on_pause,
            commands::set_widget_hide_on_pause_delay,
            commands::set_widget_launch_with_session,
            commands::set_widget_size,
            commands::reload_widget,
            commands::get_album_palette,
            commands::get_appearance,
            commands::set_player_layout,
            commands::set_cover_shape,
            commands::set_cover_glow,
            commands::set_cover_blur,
            commands::set_magic_colors,
            commands::set_dynamic_background,
            commands::set_theme_mode,
            commands::set_tint_color,
            commands::set_opacity,
        ])
        .setup(|app| {
            // Widget starts hidden (see tauri.conf.json) regardless of how
            // the app was launched — `spotify::playback`'s first-play
            // reveal is what shows it, so autostarting with the session
            // never flashes an empty widget before Spotify is even open.
            let widget_visible = WidgetVisibility::new(false);
            app.manage(widget_visible.clone());
            spotify::playback::spawn(app.handle().clone(), widget_visible.clone());

            let loaded_settings = settings::load(app.handle())?;
            // Reconcile the OS "launch at login" registration with the
            // persisted setting on every startup — it can drift out of sync
            // if the user removes the entry via Task Manager's Startup tab.
            window::widget::sync_autostart(app.handle(), loaded_settings.window.launch_with_session);

            if let Some(widget_window) = app.get_webview_window(WIDGET_LABEL) {
                window::widget::init(app.handle(), &widget_window)?;
            }

            if let Err(e) = app.global_shortcut().register(TOGGLE_WIDGET_SHORTCUT) {
                eprintln!("Impossible d'enregistrer le raccourci global {TOGGLE_WIDGET_SHORTCUT} : {e}");
            }

            let show_widget = MenuItem::with_id(app, "show_widget", "Afficher le widget", true, None::<&str>)?;
            let hide_widget = MenuItem::with_id(app, "hide_widget", "Masquer le widget", true, None::<&str>)?;
            let open_settings = MenuItem::with_id(app, "open_settings", "Ouvrir les paramètres", true, None::<&str>)?;
            let toggle_lock = CheckMenuItem::with_id(
                app,
                "toggle_lock",
                "Verrouiller le widget",
                true,
                loaded_settings.window.locked,
                None::<&str>,
            )?;
            let toggle_click_through = CheckMenuItem::with_id(
                app,
                "toggle_click_through",
                "Click-through",
                true,
                loaded_settings.window.click_through,
                None::<&str>,
            )?;
            let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let separator2 = PredefinedMenuItem::separator(app)?;

            let menu = Menu::with_items(
                app,
                &[
                    &show_widget,
                    &hide_widget,
                    &open_settings,
                    &separator,
                    &toggle_lock,
                    &toggle_click_through,
                    &separator2,
                    &quit,
                ],
            )?;

            let toggle_lock_handle = toggle_lock.clone();
            let toggle_click_through_handle = toggle_click_through.clone();

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| match event.id().as_ref() {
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
                    "toggle_lock" => {
                        let next = toggle_lock_handle.is_checked().unwrap_or(false);
                        if window::widget::set_locked(app, next).is_err() {
                            let _ = toggle_lock_handle.set_checked(!next);
                        }
                    }
                    "toggle_click_through" => {
                        let next = toggle_click_through_handle.is_checked().unwrap_or(false);
                        let Some(widget_window) = app.get_webview_window(WIDGET_LABEL) else {
                            return;
                        };
                        if window::widget::set_click_through(app, &widget_window, next).is_err() {
                            let _ = toggle_click_through_handle.set_checked(!next);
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
            if let Some(settings_window) = app.get_webview_window(SETTINGS_LABEL) {
                let settings_handle = settings_window.clone();
                settings_window.on_window_event(move |event| {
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
