use tauri::{AppHandle, PhysicalPosition, WebviewWindow};

use crate::errors::{AppError, AppResult};
use crate::storage::settings::{self, WindowPosition};

fn to_err(e: tauri::Error) -> AppError {
    AppError::Settings(e.to_string())
}

pub fn save(app: &AppHandle, window: &WebviewWindow) -> AppResult<()> {
    let pos = window.outer_position().map_err(to_err)?;
    let mut current = settings::load(app)?;
    current.window.position = Some(WindowPosition { x: pos.x, y: pos.y });
    settings::save(app, &current)
}

/// Restores the widget to its last saved position, falling back to
/// centering it on the primary monitor if that position no longer lies on
/// any currently connected monitor (e.g. a second screen was unplugged).
pub fn restore(app: &AppHandle, window: &WebviewWindow) -> AppResult<()> {
    let current = settings::load(app)?;
    let Some(saved) = current.window.position else {
        return Ok(());
    };

    let size = window.outer_size().map_err(to_err)?;
    let (x, y) = clamp_to_visible_monitor(window, saved.x, saved.y, size.width, size.height)?;
    window.set_position(PhysicalPosition::new(x, y)).map_err(to_err)?;
    Ok(())
}

fn clamp_to_visible_monitor(
    window: &WebviewWindow,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> AppResult<(i32, i32)> {
    let monitors = window.available_monitors().map_err(to_err)?;
    let visible = monitors.iter().any(|m| {
        let mp = m.position();
        let ms = m.size();
        x + (width as i32) > mp.x
            && x < mp.x + ms.width as i32
            && y + (height as i32) > mp.y
            && y < mp.y + ms.height as i32
    });

    if visible {
        return Ok((x, y));
    }

    if let Ok(Some(primary)) = window.primary_monitor() {
        let mp = primary.position();
        let ms = primary.size();
        let nx = mp.x + (ms.width as i32 - width as i32) / 2;
        let ny = mp.y + (ms.height as i32 - height as i32) / 2;
        return Ok((nx, ny));
    }

    Ok((x, y))
}
