use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::errors::AppResult;

const CURRENT_SCHEMA_VERSION: u32 = 1;
const SETTINGS_FILE: &str = "settings.json";

/// Non-secret, persisted app configuration. Grows across later phases
/// (theme, window state, performance prefs); Phase 3 only needs the
/// Spotify Client ID, which the user provides themselves (see the
/// settings window's connection screen).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "current_version")]
    pub schema_version: u32,
    pub spotify_client_id: Option<String>,
}

fn current_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            spotify_client_id: None,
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
    let path = settings_path(app)?;
    if !path.exists() {
        return Ok(Settings::default());
    }
    let raw = fs::read_to_string(path)?;
    let settings: Settings = serde_json::from_str(&raw)?;
    Ok(migrate(settings))
}

pub fn save(app: &AppHandle, settings: &Settings) -> AppResult<()> {
    let path = settings_path(app)?;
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
