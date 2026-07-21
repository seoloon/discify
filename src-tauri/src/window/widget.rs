use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, WebviewWindow, WindowEvent};

use crate::errors::{AppError, AppResult};
use crate::storage::settings::{self, WindowSettings};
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
    window.set_resizable(loaded.window.resizable).map_err(to_err)?;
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

pub fn set_resizable(app: &AppHandle, window: &WebviewWindow, enabled: bool) -> AppResult<()> {
    window.set_resizable(enabled).map_err(to_err)?;
    let mut current = settings::load(app)?;
    current.window.resizable = enabled;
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
