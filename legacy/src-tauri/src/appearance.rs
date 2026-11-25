use tauri::{AppHandle, Emitter};

use crate::errors::{AppError, AppResult};
use crate::storage::settings::{
    self, AppearanceSettings, FUNKY_BEAT_EMPHASIS_RANGE, FUNKY_INTENSITY_RANGE, FUNKY_SPEED_RANGE,
};

/// Broadcast whenever any appearance field changes, so both windows (widget
/// renders it, settings shows the current state) stay in sync without
/// polling each other — same pattern as `window::widget::BEHAVIOR_EVENT`.
pub const CHANGED_EVENT: &str = "appearance://changed";

const LAYOUTS: &[&str] = &["compact", "boxy", "gallery", "minimal", "macos", "shell", "discord"];
const COVER_SHAPES: &[&str] = &["square", "canvas", "vinyl", "none"];
const THEME_MODES: &[&str] = &["dark", "light"];
const FUNKY_COLOR_SOURCES: &[&str] = &["cover", "random", "solid"];

fn validate_enum(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::Settings(format!(
            "Valeur invalide pour {field} : \"{value}\" (attendu : {})",
            allowed.join(", ")
        )))
    }
}

fn validate_hex_color(value: &str) -> AppResult<()> {
    let ok = value.starts_with('#')
        && matches!(value.len(), 4 | 7)
        && value[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok {
        Ok(())
    } else {
        Err(AppError::Settings(format!("Couleur invalide : \"{value}\"")))
    }
}

fn update<F>(app: &AppHandle, mutate: F) -> AppResult<()>
where
    F: FnOnce(&mut AppearanceSettings) -> AppResult<()>,
{
    let mut current = settings::load(app)?;
    mutate(&mut current.appearance)?;
    settings::save(app, &current)?;
    let _ = app.emit(CHANGED_EVENT, &current.appearance);
    Ok(())
}

pub fn get(app: &AppHandle) -> AppResult<AppearanceSettings> {
    Ok(settings::load(app)?.appearance)
}

pub fn set_player_layout(app: &AppHandle, value: String) -> AppResult<()> {
    validate_enum(&value, LAYOUTS, "player_layout")?;
    update(app, |a| {
        a.player_layout = value;
        Ok(())
    })
}

pub fn set_cover_shape(app: &AppHandle, value: String) -> AppResult<()> {
    validate_enum(&value, COVER_SHAPES, "cover_shape")?;
    update(app, |a| {
        a.cover_shape = value;
        Ok(())
    })
}

pub fn set_cover_glow(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.cover_glow = value;
        Ok(())
    })
}

pub fn set_cover_blur(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.cover_blur = value;
        Ok(())
    })
}

pub fn set_magic_colors(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.magic_colors = value;
        Ok(())
    })
}

pub fn set_dynamic_background(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.dynamic_background = value;
        Ok(())
    })
}

pub fn set_theme_mode(app: &AppHandle, value: String) -> AppResult<()> {
    validate_enum(&value, THEME_MODES, "theme_mode")?;
    update(app, |a| {
        a.theme_mode = value;
        Ok(())
    })
}

pub fn set_tint_color(app: &AppHandle, value: String) -> AppResult<()> {
    validate_hex_color(&value)?;
    update(app, |a| {
        a.tint_color = value;
        Ok(())
    })
}

pub fn set_opacity(app: &AppHandle, value: f32) -> AppResult<()> {
    let clamped = value.clamp(0.2, 1.0);
    update(app, |a| {
        a.opacity = clamped;
        Ok(())
    })
}

/// Toggles Funky Mode and (re)creates or tears down the per-monitor overlay
/// windows to match (see `window::funky::sync`). Window creation is
/// best-effort and never fails this command — a monitor whose overlay
/// couldn't be created just doesn't get to join the party.
pub fn set_funky_mode(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.funky_mode = value;
        Ok(())
    })?;
    crate::window::funky::sync(app, value);
    Ok(())
}

pub fn set_funky_color_source(app: &AppHandle, value: String) -> AppResult<()> {
    validate_enum(&value, FUNKY_COLOR_SOURCES, "funky_mode_color_source")?;
    update(app, |a| {
        a.funky_mode_color_source = value;
        Ok(())
    })
}

pub fn set_funky_custom_color(app: &AppHandle, value: String) -> AppResult<()> {
    validate_hex_color(&value)?;
    update(app, |a| {
        a.funky_mode_custom_color = value;
        Ok(())
    })
}

pub fn set_funky_intensity(app: &AppHandle, value: f32) -> AppResult<()> {
    let clamped = value.clamp(FUNKY_INTENSITY_RANGE.0, FUNKY_INTENSITY_RANGE.1);
    update(app, |a| {
        a.funky_mode_intensity = clamped;
        Ok(())
    })
}

pub fn set_funky_speed(app: &AppHandle, value: f32) -> AppResult<()> {
    let clamped = value.clamp(FUNKY_SPEED_RANGE.0, FUNKY_SPEED_RANGE.1);
    update(app, |a| {
        a.funky_mode_speed = clamped;
        Ok(())
    })
}

pub fn set_funky_beat_emphasis(app: &AppHandle, value: f32) -> AppResult<()> {
    let clamped = value.clamp(FUNKY_BEAT_EMPHASIS_RANGE.0, FUNKY_BEAT_EMPHASIS_RANGE.1);
    update(app, |a| {
        a.funky_mode_beat_emphasis = clamped;
        Ok(())
    })
}

pub fn set_funky_beat_emphasis_enabled(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.funky_mode_beat_emphasis_enabled = value;
        Ok(())
    })
}

pub fn set_funky_strobe(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.funky_mode_strobe = value;
        Ok(())
    })
}

pub fn set_funky_burn_eyes(app: &AppHandle, value: bool) -> AppResult<()> {
    update(app, |a| {
        a.funky_mode_burn_eyes = value;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_layout() {
        assert!(validate_enum("not-a-layout", LAYOUTS, "player_layout").is_err());
    }

    #[test]
    fn accepts_known_layout() {
        assert!(validate_enum("boxy", LAYOUTS, "player_layout").is_ok());
    }

    #[test]
    fn rejects_unknown_cover_shape() {
        assert!(validate_enum("triangle", COVER_SHAPES, "cover_shape").is_err());
    }

    #[test]
    fn rejects_malformed_hex_colors() {
        assert!(validate_hex_color("red").is_err());
        assert!(validate_hex_color("#ff00").is_err());
        assert!(validate_hex_color("javascript:alert(1)").is_err());
    }

    #[test]
    fn accepts_3_and_6_digit_hex_colors() {
        assert!(validate_hex_color("#fff").is_ok());
        assert!(validate_hex_color("#1db954").is_ok());
    }

    #[test]
    fn rejects_unknown_funky_color_source() {
        assert!(validate_enum("audio-reactive", FUNKY_COLOR_SOURCES, "funky_mode_color_source").is_err());
    }

    #[test]
    fn accepts_known_funky_color_sources() {
        assert!(validate_enum("cover", FUNKY_COLOR_SOURCES, "funky_mode_color_source").is_ok());
        assert!(validate_enum("random", FUNKY_COLOR_SOURCES, "funky_mode_color_source").is_ok());
        assert!(validate_enum("solid", FUNKY_COLOR_SOURCES, "funky_mode_color_source").is_ok());
    }
}
