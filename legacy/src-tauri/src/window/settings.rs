//! The settings window is created lazily, the first time the user actually
//! opens it (tray menu "Ouvrir les paramètres"), instead of unconditionally
//! at startup like the widget window. Every `WebviewWindow` is backed by its
//! own WebView2 renderer process — tens of MB each — so declaring settings
//! statically in `tauri.conf.json` meant every single run paid for a whole
//! idle renderer that most sessions never actually use.
//!
//! Unlike the widget (and Funky Mode's overlays), closing it fully destroys
//! the window rather than just hiding it: settings is typically opened for a
//! few seconds at a time and then left alone for the rest of the day, so
//! keeping its renderer resident "just in case" is pure waste — a few
//! hundred ms to rebuild the webview on the next open is a trade worth
//! making to give that RAM back immediately instead of hoarding it.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::SETTINGS_LABEL;

/// Shows the settings window, creating it (or re-creating it, if a previous
/// open was since closed) on demand.
pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let builder = WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
        .title("Discify — Paramètres")
        .inner_size(720.0, 560.0)
        .min_inner_size(560.0, 420.0)
        .resizable(true)
        .decorations(true)
        .transparent(false);

    match builder.build() {
        Ok(window) => {
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(e) => eprintln!("Impossible de créer la fenêtre des paramètres : {e}"),
    }
}
