use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::errors::AppResult;

const CURRENT_SCHEMA_VERSION: u32 = 1;
const SETTINGS_FILE: &str = "settings.json";

/// Non-secret, persisted app configuration. Grows across later phases
/// (theme, performance prefs); Phase 5 adds widget window behavior
/// (position, lock, click-through, resizable) on top of Phase 3's
/// Spotify Client ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "current_version")]
    pub schema_version: u32,
    pub spotify_client_id: Option<String>,
    #[serde(default)]
    pub window: WindowSettings,
    #[serde(default)]
    pub presets: PresetsState,
}

fn current_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            spotify_client_id: None,
            window: WindowSettings::default(),
            presets: PresetsState::default(),
        }
    }
}

/// Rust only owns persistence and light structural validation for presets —
/// the actual theme schema (colors, layout, effects, ...) is defined and
/// interpreted entirely in the frontend, so it's stored here as opaque JSON
/// rather than duplicated as a second typed schema in Rust.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetsState {
    #[serde(default = "default_active_preset")]
    pub active_preset_id: String,
    #[serde(default)]
    pub custom_presets: Vec<serde_json::Value>,
}

fn default_active_preset() -> String {
    "minimal".to_string()
}

impl Default for PresetsState {
    fn default() -> Self {
        Self {
            active_preset_id: default_active_preset(),
            custom_presets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WindowPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    #[serde(default)]
    pub position: Option<WindowPosition>,
    /// Dragging the widget (via its drag region) is disabled while locked.
    #[serde(default)]
    pub locked: bool,
    /// Mouse events pass through the widget to whatever is behind it.
    #[serde(default)]
    pub click_through: bool,
    #[serde(default = "default_resizable")]
    pub resizable: bool,
}

fn default_resizable() -> bool {
    true
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            position: None,
            locked: false,
            click_through: false,
            resizable: true,
        }
    }
}

fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app.path().app_config_dir().map_err(|e| {
        crate::errors::AppError::Settings(format!("Dossier de config introuvable : {e}"))
    })?;
    fs::create_dir_all(&dir)?;
    Ok(dir.join(SETTINGS_FILE))
}

pub fn load(app: &AppHandle) -> AppResult<Settings> {
    load_from_path(&settings_path(app)?)
}

pub fn save(app: &AppHandle, settings: &Settings) -> AppResult<()> {
    save_to_path(&settings_path(app)?, settings)
}

/// Pure file-based load, kept separate from `load()` so it can be unit
/// tested against real temp files without a running Tauri app.
fn load_from_path(path: &Path) -> AppResult<Settings> {
    if !path.exists() {
        return Ok(Settings::default());
    }

    let raw = fs::read_to_string(path)?;
    // Defensive against a stray UTF-8 BOM (e.g. a file re-saved by an editor
    // that adds one) — serde_json otherwise rejects it as invalid JSON.
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(&raw);

    match serde_json::from_str(raw) {
        Ok(settings) => Ok(migrate(settings)),
        Err(e) => {
            // A corrupted or unreadable settings file must never prevent the
            // app from starting — fall back to defaults, but preserve the
            // broken file for troubleshooting instead of silently losing it.
            eprintln!("settings.json illisible ({e}), retour aux valeurs par défaut");
            let _ = fs::rename(path, path.with_extension("json.invalid"));
            Ok(Settings::default())
        }
    }
}

fn save_to_path(path: &Path, settings: &Settings) -> AppResult<()> {
    let raw = serde_json::to_string_pretty(settings)?;
    fs::write(path, raw)?;
    Ok(())
}

/// Placeholder for forward migrations between schema versions. No-op today
/// since CURRENT_SCHEMA_VERSION is 1, but kept so later phases don't have to
/// invent the migration entry point from scratch.
fn migrate(settings: Settings) -> Settings {
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("discify-settings-test-{}-{name}", std::process::id()));
        p
    }

    #[test]
    fn missing_file_returns_defaults() {
        let path = temp_path("missing.json");
        let _ = fs::remove_file(&path);
        let settings = load_from_path(&path).unwrap();
        assert_eq!(settings.spotify_client_id, None);
        assert_eq!(settings.presets.active_preset_id, "minimal");
        assert!(settings.window.resizable);
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("roundtrip.json");
        let mut settings = Settings::default();
        settings.spotify_client_id = Some("abc123".into());
        settings.window.locked = true;
        settings.presets.active_preset_id = "neon".into();

        save_to_path(&path, &settings).unwrap();
        let loaded = load_from_path(&path).unwrap();

        assert_eq!(loaded.spotify_client_id, Some("abc123".into()));
        assert!(loaded.window.locked);
        assert_eq!(loaded.presets.active_preset_id, "neon");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupted_json_falls_back_to_defaults_and_preserves_the_file() {
        let path = temp_path("corrupt.json");
        fs::write(&path, "{ this is not valid json").unwrap();

        let settings = load_from_path(&path).unwrap();
        assert_eq!(settings.spotify_client_id, None);

        let invalid_path = path.with_extension("json.invalid");
        assert!(invalid_path.exists(), "corrupted file should be preserved, not deleted");
        let _ = fs::remove_file(&invalid_path);
    }

    #[test]
    fn bom_prefixed_json_still_parses() {
        let path = temp_path("bom.json");
        let mut content = String::from('\u{feff}');
        content.push_str(&serde_json::to_string(&Settings::default()).unwrap());
        fs::write(&path, content).unwrap();

        let settings = load_from_path(&path);
        assert!(settings.is_ok());
        let _ = fs::remove_file(&path);
    }

    /// Simulates a settings.json written by an earlier phase (before
    /// `window`/`presets` existed) to make sure old files still load with
    /// sane defaults instead of failing.
    #[test]
    fn legacy_settings_without_newer_fields_load_with_defaults() {
        let path = temp_path("legacy.json");
        fs::write(&path, r#"{"schema_version":1,"spotify_client_id":"legacy-id"}"#).unwrap();

        let settings = load_from_path(&path).unwrap();
        assert_eq!(settings.spotify_client_id, Some("legacy-id".into()));
        assert!(settings.window.resizable);
        assert_eq!(settings.presets.active_preset_id, "minimal");
        let _ = fs::remove_file(&path);
    }
}
