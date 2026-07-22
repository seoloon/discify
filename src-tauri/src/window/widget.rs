use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, WebviewWindow, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

use crate::errors::{AppError, AppResult};
use crate::storage::settings::{self, WindowSettings, SIZE_SCALE_RANGE};
use crate::window::position;

/// Emitted whenever lock/click-through/resizable changes, so both windows
/// (widget renders drag affordance, settings renders toggle state) stay in
/// sync without polling each other.
pub const BEHAVIOR_EVENT: &str = "window://behavior-changed";

const SAVE_THROTTLE: Duration = Duration::from_millis(500);

fn to_err(e: tauri::Error) -> AppError {
    AppError::Settings(e.to_string())
}

/// Restores the saved position, applies the saved resizable/click-through
/// state, and wires up throttled position/size persistence. Called once
/// from setup() on the widget window.
pub fn init(app: &AppHandle, window: &WebviewWindow) -> AppResult<()> {
    let _ = position::restore(app, window);

    let loaded = settings::load(app)?;
    // The OS's native resize is always off: an independent-axis edge
    // resize would distort a layout preset's fixed proportions. Resizing
    // only ever happens through our own corner-drag handles (App.svelte),
    // gated by `loaded.window.resizable` on the frontend side.
    window.set_resizable(false).map_err(to_err)?;
    window
        .set_ignore_cursor_events(loaded.window.click_through)
        .map_err(to_err)?;

    let last_save = Arc::new(Mutex::new(Instant::now() - SAVE_THROTTLE));
    let app_handle = app.clone();
    let window_handle = window.clone();

    window.on_window_event(move |event| match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            let mut last = last_save.lock().expect("position save lock poisoned");
            if last.elapsed() < SAVE_THROTTLE {
                return;
            }
            *last = Instant::now();
            let _ = position::save(&app_handle, &window_handle);
        }
        WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => {
            let _ = position::save(&app_handle, &window_handle);
        }
        _ => {}
    });

    Ok(())
}

fn emit_behavior(app: &AppHandle, updated: &WindowSettings) {
    let _ = app.emit(BEHAVIOR_EVENT, updated);
}

pub fn set_locked(app: &AppHandle, locked: bool) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.window.locked = locked;
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

pub fn set_click_through(app: &AppHandle, window: &WebviewWindow, enabled: bool) -> AppResult<()> {
    window.set_ignore_cursor_events(enabled).map_err(to_err)?;
    let mut current = settings::load(app)?;
    current.window.click_through = enabled;
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

/// Toggles the frontend's corner-drag resize handles. Does not touch the
/// OS-level `resizable` flag — that's permanently `false` (see `init`).
pub fn set_resizable(app: &AppHandle, enabled: bool) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.window.resizable = enabled;
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

/// Persists the uniform size scale set by dragging a corner handle. The
/// frontend applies the live size during the drag itself (see
/// `App.svelte`); this just clamps and saves the final value so it
/// survives layout switches and restarts.
pub fn set_size_scale(app: &AppHandle, scale: f64) -> AppResult<()> {
    let clamped = scale.clamp(SIZE_SCALE_RANGE.0, SIZE_SCALE_RANGE.1);
    let mut current = settings::load(app)?;
    current.window.size_scale = clamped;
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

pub fn set_hide_on_pause(app: &AppHandle, enabled: bool) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.window.hide_on_pause = enabled;
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

pub fn set_hide_on_pause_delay(app: &AppHandle, seconds: u32) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.window.hide_on_pause_delay_seconds = seconds.clamp(0, 3600);
    settings::save(app, &current)?;
    emit_behavior(app, &current.window);
    Ok(())
}

/// Keeps the OS-level "launch at login" registration in sync with the
/// setting. Best-effort: a failure here (e.g. no permission to write the
/// startup entry) shouldn't stop the widget-visibility side of the feature
/// from working, so it's logged rather than propagated. Also called once
/// from `setup()` on startup to reconcile a registration that could have
/// drifted (e.g. the user removed it via Task Manager's Startup tab).
///
/// Guarded by `is_enabled()` so this is idempotent: unconditionally calling
/// `disable()` when nothing was ever registered fails on Windows (deleting a
/// registry value that doesn't exist returns "file not found"), which
/// otherwise logs a spurious error on every single startup for anyone who's
/// never touched this toggle.
pub fn sync_autostart(app: &AppHandle, enabled: bool) {
    let autolaunch = app.autolaunch();
    let currently_enabled = autolaunch.is_enabled().unwrap_or(!enabled);
    if currently_enabled == enabled {
        return;
    }
    let result = if enabled { autolaunch.enable() } else { autolaunch.disable() };
    if let Err(e) = result {
        eprintln!("Impossible de mettre à jour le lancement au démarrage : {e}");
    }
}

/// Toggles the "show widget when Spotify opens / hide it when Spotify
/// closes" automation (see `spotify::process_watch`), and registers/
/// unregisters Discify's own login autostart so it's already resident to
/// catch the *next* Spotify launch, including after a reboot.
pub fn set_launch_with_spotify(app: &AppHandle, enabled: bool) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.window.launch_with_spotify = enabled;
    settings::save(app, &current)?;
    sync_autostart(app, enabled);
    emit_behavior(app, &current.window);
    Ok(())
}

/// Resizes the widget to fit the active layout's content. Called whenever
/// the layout (or an option affecting content size) changes, since the
/// window otherwise stays stuck at whatever size it happened to be —
/// e.g. a layout with a large cover would get clipped instead of the
/// window growing to fit it.
pub fn set_size(window: &WebviewWindow, width: f64, height: f64) -> AppResult<()> {
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize { width, height }))
        .map_err(to_err)
}

/// Manual recovery button for "the widget disappeared" — brings it back on
/// screen (falling back to a centered position if its last saved spot no
/// longer lies on any connected monitor, same as `init`), shows/focuses it,
/// and reloads the page in case it's stuck in a bad render state rather than
/// just hidden.
pub fn reload(app: &AppHandle, window: &WebviewWindow) -> AppResult<()> {
    let _ = position::restore(app, window);
    window.show().map_err(to_err)?;
    window.set_focus().map_err(to_err)?;
    window.eval("location.reload()").map_err(to_err)?;
    Ok(())
}
