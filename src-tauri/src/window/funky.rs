//! "Funky Mode": a purely cosmetic light show. When enabled, every connected
//! monitor gets its own borderless, click-through, always-on-top overlay
//! window (`funky.html`) that glows around its edges in time with playback —
//! the frontend drives the actual color/pulse (see `src/funky/App.svelte`),
//! this module only owns creating and tearing down the overlay windows
//! themselves.

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

/// Every Funky Mode overlay window is labeled `funky-<monitor index>` so
/// `teardown` can find them all again without keeping a separate registry.
const LABEL_PREFIX: &str = "funky-";

/// Creates one overlay per monitor when turning on, tears every overlay down
/// when turning off (also called on toggle-off, so stale windows never linger
/// after a monitor is unplugged mid-session). Best-effort throughout: a
/// window that fails to create/close shouldn't crash the toggle or app
/// startup, just skip that monitor.
pub fn sync(app: &AppHandle, enabled: bool) {
    teardown(app);
    if !enabled {
        return;
    }

    let Some(widget) = app.get_webview_window(crate::WIDGET_LABEL) else {
        return;
    };
    let Ok(monitors) = widget.available_monitors() else {
        return;
    };

    for (index, monitor) in monitors.iter().enumerate() {
        let label = format!("{LABEL_PREFIX}{index}");
        let position = *monitor.position();
        let size = *monitor.size();

        // Built hidden and positioned/sized in *physical* pixels via the
        // post-build setters below rather than the builder's own
        // `.position()`/`.inner_size()` (which take logical units) — passing
        // physical monitor coordinates straight through those would be
        // silently rescaled again on any monitor that isn't at 100% DPI.
        // Staying hidden until the physical geometry is applied also avoids
        // a visible flash at the wrong spot/size.
        let builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("funky.html".into()))
            .title("Discify — Funky Mode")
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .shadow(false)
            .resizable(false)
            .focused(false)
            .visible(false);

        match builder.build() {
            Ok(window) => {
                let _ = window.set_ignore_cursor_events(true);
                let _ = window.set_position(PhysicalPosition::new(position.x, position.y));
                let _ = window.set_size(PhysicalSize::new(size.width, size.height));
                let _ = window.show();
            }
            Err(e) => eprintln!("Impossible de créer l'overlay Funky Mode pour un écran : {e}"),
        }
    }
}

fn teardown(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX) {
            let _ = window.close();
        }
    }
}
