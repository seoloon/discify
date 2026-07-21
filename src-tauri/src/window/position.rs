use tauri::{AppHandle, PhysicalPosition, WebviewWindow};

use crate::errors::{AppError, AppResult};
use crate::storage::settings::{self, WindowPosition};

type MonitorRect = (i32, i32, u32, u32);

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
    let monitors: Vec<MonitorRect> = window
        .available_monitors()
        .map_err(to_err)?
        .iter()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height))
        .collect();
    let primary = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height));

    let (x, y) = compute_restore_position(&monitors, primary, saved.x, saved.y, size.width, size.height);
    window.set_position(PhysicalPosition::new(x, y)).map_err(to_err)?;
    Ok(())
}

/// Pure position math, kept separate from the Tauri monitor APIs above so it
/// can be unit tested without a live window/monitor setup.
fn compute_restore_position(
    monitors: &[MonitorRect],
    primary: Option<MonitorRect>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> (i32, i32) {
    let visible = monitors.iter().any(|&(mx, my, mw, mh)| {
        x + (width as i32) > mx && x < mx + mw as i32 && y + (height as i32) > my && y < my + mh as i32
    });

    if visible {
        return (x, y);
    }

    if let Some((mx, my, mw, mh)) = primary {
        let nx = mx + (mw as i32 - width as i32) / 2;
        let ny = my + (mh as i32 - height as i32) / 2;
        return (nx, ny);
    }

    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HD: MonitorRect = (0, 0, 1920, 1080);
    const WIDGET: (u32, u32) = (320, 100);

    #[test]
    fn position_within_a_monitor_is_kept_unchanged() {
        let result = compute_restore_position(&[HD], Some(HD), 600, 350, WIDGET.0, WIDGET.1);
        assert_eq!(result, (600, 350));
    }

    #[test]
    fn position_off_all_monitors_falls_back_to_centered_primary() {
        let result = compute_restore_position(&[HD], Some(HD), 9999, 9999, WIDGET.0, WIDGET.1);
        assert_eq!(result, (800, 490)); // (1920-320)/2, (1080-100)/2
    }

    #[test]
    fn position_on_a_secondary_monitor_is_kept() {
        let secondary: MonitorRect = (1920, 0, 1920, 1080);
        let result = compute_restore_position(&[HD, secondary], Some(HD), 2000, 100, WIDGET.0, WIDGET.1);
        assert_eq!(result, (2000, 100));
    }

    #[test]
    fn disconnected_monitor_falls_back_even_with_other_monitors_present() {
        // Position was saved on a monitor that's no longer connected;
        // only HD remains.
        let result = compute_restore_position(&[HD], Some(HD), 3000, 3000, WIDGET.0, WIDGET.1);
        assert_eq!(result, (800, 490));
    }

    #[test]
    fn no_primary_monitor_available_keeps_original_position() {
        let result = compute_restore_position(&[], None, 9999, 9999, WIDGET.0, WIDGET.1);
        assert_eq!(result, (9999, 9999));
    }
}
