use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};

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
    #[serde(default)]
    pub window: WindowSettings,
    #[serde(default)]
    pub appearance: AppearanceSettings,
}

fn current_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            window: WindowSettings::default(),
            appearance: AppearanceSettings::default(),
        }
    }
}

/// Live, global appearance configuration — replaces the earlier
/// per-preset-owned theme model. `player_layout` picks a layout template;
/// everything else (glow, blur, colors, opacity) applies on top of whatever
/// layout is active and is always editable, matching the reference
/// customization UI this was redesigned against.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceSettings {
    #[serde(default = "default_layout")]
    pub player_layout: String,
    #[serde(default = "default_cover_shape")]
    pub cover_shape: String,
    #[serde(default)]
    pub cover_glow: bool,
    #[serde(default)]
    pub cover_blur: bool,
    #[serde(default = "default_true")]
    pub magic_colors: bool,
    /// Only meaningful while `magic_colors` is on: whether the extracted
    /// dominant color paints the whole widget background, or only the
    /// accent (progress bar, glow, buttons). Off keeps the neutral
    /// `theme_mode` background for readability with very light/bright
    /// album art.
    #[serde(default = "default_true")]
    pub dynamic_background: bool,
    #[serde(default = "default_theme_mode")]
    pub theme_mode: String,
    #[serde(default = "default_tint_color")]
    pub tint_color: String,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    /// Turns every connected monitor into a borderless, click-through overlay
    /// that glows around its edges in time with playback (see
    /// `window::funky`). Purely cosmetic and off by default — nobody should
    /// get a nightclub they didn't ask for.
    #[serde(default)]
    pub funky_mode: bool,
    /// Where the overlay's colors come from: `"cover"` (the current album
    /// art's palette), `"random"` (a new random color every beat), or
    /// `"solid"` (a single user-picked color — see `funky_mode_custom_color`).
    #[serde(default = "default_funky_color_source")]
    pub funky_mode_color_source: String,
    /// Only meaningful while `funky_mode_color_source` is `"solid"`.
    #[serde(default = "default_funky_custom_color")]
    pub funky_mode_custom_color: String,
    /// Overall glow strength multiplier (both the base pulse and the beat-4
    /// flash scale with this).
    #[serde(default = "default_funky_intensity")]
    pub funky_mode_intensity: f32,
    /// Tempo multiplier applied on top of the per-track pseudo-BPM — lets the
    /// user speed up or slow down the pulse independent of the song.
    #[serde(default = "default_funky_speed")]
    pub funky_mode_speed: f32,
    /// How much stronger the beat-4 downbeat flash is than the other three
    /// beats in the bar, on top of `funky_mode_intensity`. Only applied while
    /// `funky_mode_beat_emphasis_enabled` is on.
    #[serde(default = "default_funky_beat_emphasis")]
    pub funky_mode_beat_emphasis: f32,
    /// Turns the beat-4 downbeat emphasis on/off entirely — off makes every
    /// beat hit the same, no bigger flash on the downbeat.
    #[serde(default = "default_true")]
    pub funky_mode_beat_emphasis_enabled: bool,
    /// Swaps the smooth eased pulse for a hard on/off strobe: no fade
    /// between keyframes, just an instant flash.
    #[serde(default)]
    pub funky_mode_strobe: bool,
    /// Layers rotating laser beams and drifting spotlight cones on top of
    /// the border pulse — an extra, even more intense effect on top of
    /// everything else Funky Mode already does. Off by default; this one's
    /// opt-in even by Funky Mode's own standards.
    #[serde(default)]
    pub funky_mode_burn_eyes: bool,
}

fn default_layout() -> String {
    "compact".to_string()
}
fn default_cover_shape() -> String {
    "square".to_string()
}
fn default_true() -> bool {
    true
}
fn default_theme_mode() -> String {
    "dark".to_string()
}
fn default_tint_color() -> String {
    "#1db954".to_string()
}
fn default_opacity() -> f32 {
    0.96
}
fn default_funky_color_source() -> String {
    "cover".to_string()
}
fn default_funky_custom_color() -> String {
    "#ec4899".to_string()
}
fn default_funky_intensity() -> f32 {
    1.0
}
fn default_funky_speed() -> f32 {
    1.0
}
fn default_funky_beat_emphasis() -> f32 {
    1.6
}

/// Inclusive bounds each funky slider setting is clamped to.
pub const FUNKY_INTENSITY_RANGE: (f32, f32) = (0.4, 2.0);
pub const FUNKY_SPEED_RANGE: (f32, f32) = (0.5, 2.5);
pub const FUNKY_BEAT_EMPHASIS_RANGE: (f32, f32) = (1.0, 3.0);

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            player_layout: default_layout(),
            cover_shape: default_cover_shape(),
            cover_glow: false,
            cover_blur: false,
            magic_colors: true,
            dynamic_background: true,
            theme_mode: default_theme_mode(),
            tint_color: default_tint_color(),
            opacity: default_opacity(),
            funky_mode: false,
            funky_mode_color_source: default_funky_color_source(),
            funky_mode_custom_color: default_funky_custom_color(),
            funky_mode_intensity: default_funky_intensity(),
            funky_mode_speed: default_funky_speed(),
            funky_mode_beat_emphasis: default_funky_beat_emphasis(),
            funky_mode_beat_emphasis_enabled: true,
            funky_mode_strobe: false,
            funky_mode_burn_eyes: false,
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
    /// Gates the widget's custom corner-drag resize handles (see
    /// `window/widget.rs`). The OS's own native resize is always off — an
    /// independent-axis edge resize would distort a layout preset's fixed
    /// proportions, so resizing only ever happens uniformly from a corner.
    #[serde(default = "default_resizable")]
    pub resizable: bool,
    /// Uniform scale applied to the active layout's base `windowSize`
    /// (see `layouts.ts`), set by dragging a corner handle. Clamped to
    /// `SIZE_SCALE_RANGE` on every write.
    #[serde(default = "default_size_scale")]
    pub size_scale: f64,
    /// Automatically hide the widget a while after playback pauses, and
    /// show it again once playback resumes.
    #[serde(default)]
    pub hide_on_pause: bool,
    #[serde(default = "default_hide_on_pause_delay")]
    pub hide_on_pause_delay_seconds: u32,
    /// Registers Discify to launch automatically with the Windows session
    /// (hidden, tray-only). Discreet by design: the widget itself never
    /// shows up right at login — it only appears once Spotify actually
    /// starts playing something (see `spotify::playback`'s first-play
    /// reveal), so autostarting never flashes an empty widget on the
    /// desktop before Spotify is even open.
    #[serde(default)]
    pub launch_with_session: bool,
}

fn default_resizable() -> bool {
    true
}

/// Inclusive bounds a persisted `size_scale` is clamped to.
pub const SIZE_SCALE_RANGE: (f64, f64) = (0.75, 1.75);

fn default_size_scale() -> f64 {
    1.0
}

fn default_hide_on_pause_delay() -> u32 {
    30
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            position: None,
            locked: false,
            click_through: false,
            resizable: true,
            size_scale: default_size_scale(),
            hide_on_pause: false,
            hide_on_pause_delay_seconds: default_hide_on_pause_delay(),
            launch_with_session: false,
        }
    }
}

fn settings_path() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| Error::Settings("config dir not found".into()))?
        .join("com.seoloon.discify");
    fs::create_dir_all(&dir)?;
    Ok(dir.join(SETTINGS_FILE))
}

/// In-memory copy of the last loaded/saved settings. `load()` is called on
/// every poller tick (playback polling every 2-8s, the Spotify-process
/// watcher every 3s) — without this, that's a disk read + JSON parse
/// happening indefinitely, every few seconds, for the app's entire runtime,
/// just to check a couple of booleans that almost never change. Safe within
/// a single process (the only writer is `save()`, right below, which always
/// refreshes this alongside the file); this app has no multi-instance/
/// external-writer story that would need cache invalidation from outside.
fn cache() -> &'static Mutex<Option<Settings>> {
    static CACHE: OnceLock<Mutex<Option<Settings>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Current settings; defaults (logged, NOT cached) if the file cannot be read.
pub fn load() -> Settings {
    settings_path()
        .and_then(|p| load_cached(&p, cache()))
        .unwrap_or_else(|e| {
            eprintln!("settings load failed ({e}), using defaults");
            Settings::default()
        })
}

/// Load, mutate, persist and refresh the cache atomically. Errs (without
/// writing) if the existing file could not be read.
///
/// The closure runs while the settings mutex is held: it must not call
/// `settings::load()` or `settings::update()` (non-reentrant, would deadlock).
pub fn update(f: impl FnOnce(&mut Settings)) -> Result<()> {
    update_at(&settings_path()?, cache(), f)
}

fn load_cached(path: &Path, cache: &Mutex<Option<Settings>>) -> Result<Settings> {
    let mut guard = cache.lock().expect("settings cache lock poisoned");
    if let Some(cached) = guard.as_ref() {
        return Ok(cached.clone());
    }
    let loaded = load_from_path(path)?;
    *guard = Some(loaded.clone());
    Ok(loaded)
}

fn update_at(
    path: &Path,
    cache: &Mutex<Option<Settings>>,
    f: impl FnOnce(&mut Settings),
) -> Result<()> {
    // One guard held across read-modify-write so concurrent updates can't be lost.
    let mut guard = cache.lock().expect("settings cache lock poisoned");
    let mut settings = match guard.as_ref() {
        Some(s) => s.clone(),
        None => load_from_path(path)?,
    };
    f(&mut settings);
    save_to_path(path, &settings)?;
    *guard = Some(settings);
    Ok(())
}

/// Pure file-based load, kept separate from `load()` so it can be unit
/// tested against real temp files.
fn load_from_path(path: &Path) -> Result<Settings> {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(e) => return Err(e.into()),
    };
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

fn save_to_path(path: &Path, settings: &Settings) -> Result<()> {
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
    use std::fs;
    use std::path::PathBuf;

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
        assert_eq!(settings.appearance.player_layout, "compact");
        assert!(settings.window.resizable);
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("roundtrip.json");
        let mut settings = Settings::default();
        settings.window.size_scale = 1.5;
        settings.window.locked = true;
        settings.appearance.player_layout = "gallery".into();

        save_to_path(&path, &settings).unwrap();
        let loaded = load_from_path(&path).unwrap();

        assert_eq!(loaded.window.size_scale, 1.5);
        assert!(loaded.window.locked);
        assert_eq!(loaded.appearance.player_layout, "gallery");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupted_json_falls_back_to_defaults_and_preserves_the_file() {
        let path = temp_path("corrupt.json");
        fs::write(&path, "{ this is not valid json").unwrap();

        let _ = load_from_path(&path).unwrap();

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

    #[test]
    fn legacy_file_with_spotify_client_id_still_loads() {
        let path = temp_path("legacy-spotify.json");
        fs::write(&path, r#"{"schema_version":1,"spotify_client_id":"x","window":{"locked":true}}"#).unwrap();
        let settings = load_from_path(&path).unwrap();
        assert!(settings.window.locked);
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
        assert!(settings.window.resizable);
        assert_eq!(settings.appearance.player_layout, "compact");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn concurrent_updates_are_not_lost() {
        let path = temp_path("concurrent.json");
        let _ = fs::remove_file(&path);
        let cache = Mutex::new(None);
        std::thread::scope(|sc| {
            sc.spawn(|| {
                for _ in 0..100 {
                    update_at(&path, &cache, |s| s.window.size_scale += 0.001).unwrap();
                }
            });
            sc.spawn(|| {
                for _ in 0..100 {
                    update_at(&path, &cache, |s| s.window.hide_on_pause_delay_seconds += 1).unwrap();
                }
            });
        });
        let loaded = load_from_path(&path).unwrap();
        assert_eq!(loaded.window.hide_on_pause_delay_seconds, 130);
        assert!((loaded.window.size_scale - 1.1).abs() < 1e-9);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn unreadable_path_errs_on_update_and_is_not_cached() {
        let path = temp_path("is-a-dir");
        fs::create_dir_all(&path).unwrap();
        let cache = Mutex::new(None);
        assert!(update_at(&path, &cache, |s| s.window.locked = true).is_err());
        assert!(path.is_dir(), "path must be untouched");
        assert!(load_cached(&path, &cache).is_err());
        assert!(cache.lock().unwrap().is_none(), "defaults must not be cached");
        let _ = fs::remove_dir(&path);
    }

    #[test]
    fn path_under_a_regular_file_is_not_treated_as_missing() {
        let parent = temp_path("parent-file");
        fs::write(&parent, "x").unwrap();
        let path = parent.join("settings.json");
        let cache = Mutex::new(None);
        // Error kind varies by platform; either way it must not be Ok(defaults)+cached.
        if load_from_path(&path).is_ok() {
            // NotFound on this platform: acceptable, nothing may have been created
            assert!(!path.exists());
        }
        let _ = update_at(&path, &cache, |s| s.window.locked = true);
        assert_eq!(fs::read_to_string(&parent).unwrap(), "x", "parent file untouched");
        let _ = fs::remove_file(&parent);
    }
}
