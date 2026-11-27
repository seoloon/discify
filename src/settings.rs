// SPDX-License-Identifier: GPL-3.0-only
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
    #[serde(default)]
    pub sources: Sources,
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
            sources: Sources::default(),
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
    /// Overlay look: `"neon"` (glowing border) or `"led"` (segment chase),
    /// docs/design/funky.md.
    #[serde(default = "default_funky_style")]
    pub funky_mode_style: String,
    /// Small "FUNKY · BPM · beats" pill at the top of the overlay.
    #[serde(default)]
    pub funky_mode_tempo_indicator: bool,
    /// Hardware presets (turntable, cassette, ticket) colours: `"aluminium"`
    /// or `"graphite"` (tokens.json > hardware).
    #[serde(default = "default_finish")]
    pub finish: String,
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
    "#E2A355".to_string()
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
fn default_funky_style() -> String {
    "neon".to_string()
}
fn default_finish() -> String {
    "aluminium".to_string()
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
            funky_mode_style: default_funky_style(),
            funky_mode_tempo_indicator: false,
            finish: default_finish(),
        }
    }
}

const COVER_SHAPES: &[&str] = &["square", "canvas", "vinyl", "none"];
const THEME_MODES: &[&str] = &["dark", "light"];
const FUNKY_COLOR_SOURCES: &[&str] = &["cover", "random", "solid"];
const FUNKY_STYLES: &[&str] = &["neon", "led"];
const FINISHES: &[&str] = &["aluminium", "graphite"];
const PRIORITIES: &[&str] = &["latest_started", "list_order"];
/// Opacity slider bounds (legacy `set_opacity`).
pub const OPACITY_RANGE: (f32, f32) = (0.2, 1.0);
/// Legacy `set_hide_on_pause_delay` clamp; the UI slider stops at 300 s.
pub const HIDE_ON_PAUSE_DELAY_MAX: u32 = 3600;

/// Validation ported from legacy `appearance.rs` / `window/widget.rs`:
/// invalid values are rejected (nothing stored), numbers are clamped.
fn one_of(value: &str, allowed: &[&str], field: &str) -> Result<String> {
    if allowed.contains(&value) {
        Ok(value.to_string())
    } else {
        Err(Error::Settings(format!("Valeur invalide pour {field} : \"{value}\" (attendu : {})", allowed.join(", "))))
    }
}

fn hex_color(value: &str) -> Result<String> {
    let ok = value.starts_with('#') && matches!(value.len(), 4 | 7) && value[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok { Ok(value.to_string()) } else { Err(Error::Settings(format!("Couleur invalide : \"{value}\""))) }
}

fn clamped<T: PartialOrd + Copy + Into<f64>>(value: T, (lo, hi): (T, T)) -> Result<T> {
    if !value.into().is_finite() {
        return Err(Error::Settings("invalid number".into()));
    }
    Ok(if value < lo { lo } else if value > hi { hi } else { value })
}

impl AppearanceSettings {
    pub fn set_player_layout(&mut self, id: &str) -> Result<()> {
        // `find` falls back to compact for unknown ids.
        if crate::layouts::find(id) != id {
            return Err(Error::Settings(format!("Valeur invalide pour player_layout : \"{id}\"")));
        }
        self.player_layout = id.to_string();
        Ok(())
    }
    pub fn set_cover_shape(&mut self, v: &str) -> Result<()> {
        self.cover_shape = one_of(v, COVER_SHAPES, "cover_shape")?;
        Ok(())
    }
    pub fn set_theme_mode(&mut self, v: &str) -> Result<()> {
        self.theme_mode = one_of(v, THEME_MODES, "theme_mode")?;
        Ok(())
    }
    pub fn set_tint_color(&mut self, v: &str) -> Result<()> {
        self.tint_color = hex_color(v)?;
        Ok(())
    }
    pub fn set_opacity(&mut self, v: f32) -> Result<()> {
        self.opacity = clamped(v, OPACITY_RANGE)?;
        Ok(())
    }
    pub fn set_funky_color_source(&mut self, v: &str) -> Result<()> {
        self.funky_mode_color_source = one_of(v, FUNKY_COLOR_SOURCES, "funky_mode_color_source")?;
        Ok(())
    }
    pub fn set_funky_custom_color(&mut self, v: &str) -> Result<()> {
        self.funky_mode_custom_color = hex_color(v)?;
        Ok(())
    }
    pub fn set_funky_style(&mut self, v: &str) -> Result<()> {
        self.funky_mode_style = one_of(v, FUNKY_STYLES, "funky_mode_style")?;
        Ok(())
    }
    pub fn set_finish(&mut self, v: &str) -> Result<()> {
        self.finish = one_of(v, FINISHES, "finish")?;
        Ok(())
    }
    pub fn set_funky_intensity(&mut self, v: f32) -> Result<()> {
        self.funky_mode_intensity = clamped(v, FUNKY_INTENSITY_RANGE)?;
        Ok(())
    }
    pub fn set_funky_speed(&mut self, v: f32) -> Result<()> {
        self.funky_mode_speed = clamped(v, FUNKY_SPEED_RANGE)?;
        Ok(())
    }
    pub fn set_funky_beat_emphasis(&mut self, v: f32) -> Result<()> {
        self.funky_mode_beat_emphasis = clamped(v, FUNKY_BEAT_EMPHASIS_RANGE)?;
        Ok(())
    }
}

/// Which allowed players Discify may show, and who wins when several play.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sources {
    #[serde(default)]
    pub enabled: EnabledSources,
    /// `"latest_started"` (the most recently started player wins) or
    /// `"list_order"` (Spotify > Deezer > Apple Music > YouTube Music).
    #[serde(default = "default_priority")]
    pub priority: String,
}

fn default_priority() -> String {
    "latest_started".to_string()
}

impl Default for Sources {
    fn default() -> Self {
        Self { enabled: EnabledSources::default(), priority: default_priority() }
    }
}

impl Sources {
    pub fn set_priority(&mut self, v: &str) -> Result<()> {
        self.priority = one_of(v, PRIORITIES, "sources.priority")?;
        Ok(())
    }
}

/// Per-app switch, in list order (same order as `media::Source`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EnabledSources {
    #[serde(default = "default_true")]
    pub spotify: bool,
    #[serde(default = "default_true")]
    pub deezer: bool,
    #[serde(default = "default_true")]
    pub applemusic: bool,
    #[serde(default = "default_true")]
    pub youtubemusic: bool,
}

impl Default for EnabledSources {
    fn default() -> Self {
        Self { spotify: true, deezer: true, applemusic: true, youtubemusic: true }
    }
}

impl EnabledSources {
    pub fn as_array(&self) -> [bool; 4] {
        [self.spotify, self.deezer, self.applemusic, self.youtubemusic]
    }
    /// `index` in list order; out of range is ignored.
    pub fn set(&mut self, index: usize, enabled: bool) {
        let slot = match index {
            0 => &mut self.spotify,
            1 => &mut self.deezer,
            2 => &mut self.applemusic,
            3 => &mut self.youtubemusic,
            _ => return,
        };
        *slot = enabled;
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
    /// Look for a new release at startup and install it silently.
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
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
            auto_check_updates: true,
        }
    }
}

impl WindowSettings {
    pub fn set_size_scale(&mut self, v: f64) -> Result<()> {
        self.size_scale = clamped(v, SIZE_SCALE_RANGE)?;
        Ok(())
    }
    pub fn set_hide_on_pause_delay(&mut self, seconds: u32) {
        self.hide_on_pause_delay_seconds = seconds.min(HIDE_ON_PAUSE_DELAY_MAX);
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
#[derive(Default)]
struct Cache {
    settings: Option<Settings>,
    /// `update_deferred` changed `settings` without writing the file yet.
    dirty: bool,
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cache::default()))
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
    try_update(|s| {
        f(s);
        Ok(())
    })
}

/// `update` for validating setters: an `Err` from `f` writes nothing.
pub fn try_update(f: impl FnOnce(&mut Settings) -> Result<()>) -> Result<()> {
    update_at(&settings_path()?, cache(), true, f)
}

/// `try_update` without the disk write (slider drags): `load()` sees the
/// value at once; `flush()`, or any later `update`, writes it.
pub fn try_update_deferred(f: impl FnOnce(&mut Settings) -> Result<()>) -> Result<()> {
    update_at(&settings_path()?, cache(), false, f)
}

/// Write pending `try_update_deferred` changes, if any.
pub fn flush() -> Result<()> {
    flush_at(&settings_path()?, cache())
}

fn load_cached(path: &Path, cache: &Mutex<Cache>) -> Result<Settings> {
    let mut guard = cache.lock().expect("settings cache lock poisoned");
    if let Some(cached) = guard.settings.as_ref() {
        return Ok(cached.clone());
    }
    let loaded = load_from_path(path)?;
    guard.settings = Some(loaded.clone());
    Ok(loaded)
}

fn update_at(path: &Path, cache: &Mutex<Cache>, persist: bool, f: impl FnOnce(&mut Settings) -> Result<()>) -> Result<()> {
    // One guard held across read-modify-write so concurrent updates can't be lost.
    let mut guard = cache.lock().expect("settings cache lock poisoned");
    let mut settings = match guard.settings.as_ref() {
        Some(s) => s.clone(),
        None => load_from_path(path)?,
    };
    f(&mut settings)?;
    if persist {
        save_to_path(path, &settings)?;
    }
    guard.dirty = !persist;
    guard.settings = Some(settings);
    Ok(())
}

fn flush_at(path: &Path, cache: &Mutex<Cache>) -> Result<()> {
    let mut guard = cache.lock().expect("settings cache lock poisoned");
    if let (true, Some(settings)) = (guard.dirty, guard.settings.as_ref()) {
        save_to_path(path, settings)?;
        guard.dirty = false;
    }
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
            eprintln!("settings.json unreadable ({e}), using defaults");
            let _ = fs::rename(path, path.with_extension("json.invalid"));
            Ok(Settings::default())
        }
    }
}

/// Write to `settings.json.tmp`, then rename over the file (replaces it on
/// Windows), so a crash mid-write never leaves a truncated settings.json.
fn save_to_path(path: &Path, settings: &Settings) -> Result<()> {
    let raw = serde_json::to_string_pretty(settings)?;
    let tmp = path.with_extension("json.tmp");
    let written = fs::write(&tmp, raw).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(written?)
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
    fn legacy_file_without_sources_loads_with_defaults() {
        let path = temp_path("no-sources.json");
        fs::write(&path, r#"{"schema_version":1,"appearance":{"player_layout":"boxy"}}"#).unwrap();
        let s = load_from_path(&path).unwrap();
        assert_eq!(s.sources.enabled.as_array(), [true; 4]);
        assert_eq!(s.sources.priority, "latest_started");
        assert_eq!(s.appearance.funky_mode_style, "neon");
        assert!(!s.appearance.funky_mode_tempo_indicator);
        assert_eq!(s.appearance.player_layout, "boxy");
        assert_eq!(s.appearance.finish, "aluminium");
        assert!(s.window.auto_check_updates, "on by default for existing files");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn finish_round_trips_and_rejects_unknown_values() {
        let path = temp_path("finish.json");
        let mut s = Settings::default();
        assert_eq!(s.appearance.finish, "aluminium");
        assert!(s.appearance.set_finish("chrome").is_err());
        assert_eq!(s.appearance.finish, "aluminium");
        s.appearance.set_finish("graphite").unwrap();
        s.appearance.set_player_layout("cassette").unwrap();
        save_to_path(&path, &s).unwrap();
        let loaded = load_from_path(&path).unwrap();
        assert_eq!((loaded.appearance.finish.as_str(), loaded.appearance.player_layout.as_str()), ("graphite", "cassette"));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn partial_sources_keep_defaults_for_missing_apps() {
        let s: Settings = serde_json::from_str(r#"{"sources":{"enabled":{"deezer":false}}}"#).unwrap();
        assert_eq!(s.sources.enabled.as_array(), [true, false, true, true]);
        assert_eq!(s.sources.priority, "latest_started");
    }

    #[test]
    fn numeric_setters_clamp_to_their_ranges() {
        let mut a = AppearanceSettings::default();
        a.set_funky_intensity(99.0).unwrap();
        assert_eq!(a.funky_mode_intensity, 2.0);
        a.set_funky_intensity(0.0).unwrap();
        assert_eq!(a.funky_mode_intensity, 0.4);
        a.set_funky_speed(99.0).unwrap();
        assert_eq!(a.funky_mode_speed, 2.5);
        a.set_funky_beat_emphasis(99.0).unwrap();
        assert_eq!(a.funky_mode_beat_emphasis, 3.0);
        a.set_opacity(5.0).unwrap();
        assert_eq!(a.opacity, 1.0);
        a.set_opacity(0.0).unwrap();
        assert_eq!(a.opacity, 0.2);
        let mut w = WindowSettings::default();
        w.set_size_scale(99.0).unwrap();
        assert_eq!(w.size_scale, 1.75);
        w.set_size_scale(0.1).unwrap();
        assert_eq!(w.size_scale, 0.75);
        w.set_hide_on_pause_delay(99_999);
        assert_eq!(w.hide_on_pause_delay_seconds, 3600);
    }

    #[test]
    fn non_finite_numbers_are_rejected_and_not_stored() {
        let mut a = AppearanceSettings::default();
        assert!(a.set_funky_speed(f32::NAN).is_err());
        assert!(a.set_opacity(f32::INFINITY).is_err());
        assert_eq!(a.funky_mode_speed, 1.0);
        assert_eq!(a.opacity, 0.96);
        let mut w = WindowSettings::default();
        assert!(w.set_size_scale(f64::NAN).is_err());
        assert_eq!(w.size_scale, 1.0);
    }

    #[test]
    fn enum_setters_reject_unknown_values() {
        let mut a = AppearanceSettings::default();
        assert!(a.set_player_layout("not-a-layout").is_err());
        assert!(a.set_player_layout("Statut").is_err()); // display name, not the id
        a.set_player_layout("discord").unwrap();
        assert!(a.set_cover_shape("triangle").is_err());
        a.set_cover_shape("vinyl").unwrap();
        assert!(a.set_theme_mode("sepia").is_err());
        a.set_theme_mode("light").unwrap();
        assert!(a.set_funky_color_source("audio-reactive").is_err());
        a.set_funky_color_source("solid").unwrap();
        assert!(a.set_funky_style("laser").is_err());
        a.set_funky_style("led").unwrap();
        assert_eq!(
            (a.player_layout.as_str(), a.cover_shape.as_str(), a.theme_mode.as_str()),
            ("discord", "vinyl", "light")
        );
        assert_eq!((a.funky_mode_color_source.as_str(), a.funky_mode_style.as_str()), ("solid", "led"));
        let mut s = Sources::default();
        assert!(s.set_priority("random").is_err());
        s.set_priority("list_order").unwrap();
        assert_eq!(s.priority, "list_order");
    }

    #[test]
    fn colour_setters_accept_only_3_or_6_digit_hex() {
        let mut a = AppearanceSettings::default();
        for bad in ["red", "#ff00", "javascript:alert(1)", "#ggg", "#ééé", "#1234567"] {
            assert!(a.set_tint_color(bad).is_err(), "{bad}");
            assert!(a.set_funky_custom_color(bad).is_err(), "{bad}");
        }
        assert_eq!(a.tint_color, "#E2A355");
        a.set_tint_color("#fff").unwrap();
        a.set_funky_custom_color("#1db954").unwrap();
        assert_eq!((a.tint_color.as_str(), a.funky_mode_custom_color.as_str()), ("#fff", "#1db954"));
    }

    #[test]
    fn source_toggles_map_to_list_order() {
        let mut e = EnabledSources::default();
        e.set(0, false);
        e.set(3, false);
        e.set(9, false); // out of range: ignored
        assert_eq!(e.as_array(), [false, true, true, false]);
        assert!(!e.spotify && !e.youtubemusic);
    }

    #[test]
    fn rejected_try_update_writes_nothing() {
        let path = temp_path("rejected.json");
        let _ = fs::remove_file(&path);
        let cache = Mutex::new(Cache::default());
        let r = update_at(&path, &cache, true, |s| s.appearance.set_player_layout("nope"));
        assert!(r.is_err());
        assert!(!path.exists(), "nothing saved");
        assert!(cache.lock().unwrap().settings.is_none());
    }

    #[test]
    fn atomic_save_leaves_no_tmp_and_round_trips() {
        let path = temp_path("atomic.json");
        let mut s = Settings::default();
        s.appearance.player_layout = "shell".into();
        save_to_path(&path, &s).unwrap();
        s.appearance.player_layout = "gallery".into();
        save_to_path(&path, &s).unwrap(); // replaces an existing file
        assert!(!path.with_extension("json.tmp").exists(), "no .tmp left behind");
        assert_eq!(load_from_path(&path).unwrap().appearance.player_layout, "gallery");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn failed_rename_keeps_the_original_and_removes_the_tmp() {
        let path = temp_path("readonly.json");
        fs::write(&path, "original").unwrap();
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&path, perms.clone()).unwrap();
        // Windows refuses to replace a read-only file.
        assert!(save_to_path(&path, &Settings::default()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        assert!(!path.with_extension("json.tmp").exists());
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&path, perms).unwrap();
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn deferred_update_is_visible_at_once_and_written_on_flush() {
        let path = temp_path("deferred.json");
        let _ = fs::remove_file(&path);
        let cache = Mutex::new(Cache::default());
        update_at(&path, &cache, false, |s| s.appearance.set_opacity(0.5)).unwrap();
        assert!(!path.exists(), "not written yet");
        assert_eq!(load_cached(&path, &cache).unwrap().appearance.opacity, 0.5);
        flush_at(&path, &cache).unwrap();
        assert_eq!(load_from_path(&path).unwrap().appearance.opacity, 0.5);
        // A later persisted update carries the pending value too and clears it.
        update_at(&path, &cache, false, |s| s.appearance.set_opacity(0.3)).unwrap();
        update_at(&path, &cache, true, |s| Ok(s.window.locked = true)).unwrap();
        let saved = load_from_path(&path).unwrap();
        assert_eq!((saved.appearance.opacity, saved.window.locked), (0.3, true));
        assert!(!cache.lock().unwrap().dirty);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn concurrent_updates_are_not_lost() {
        let path = temp_path("concurrent.json");
        let _ = fs::remove_file(&path);
        let cache = Mutex::new(Cache::default());
        std::thread::scope(|sc| {
            sc.spawn(|| {
                for _ in 0..100 {
                    update_at(&path, &cache, true, |s| Ok(s.window.size_scale += 0.001)).unwrap();
                }
            });
            sc.spawn(|| {
                for _ in 0..100 {
                    update_at(&path, &cache, true, |s| Ok(s.window.hide_on_pause_delay_seconds += 1)).unwrap();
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
        let cache = Mutex::new(Cache::default());
        assert!(update_at(&path, &cache, true, |s| Ok(s.window.locked = true)).is_err());
        assert!(path.is_dir(), "path must be untouched");
        assert!(load_cached(&path, &cache).is_err());
        assert!(cache.lock().unwrap().settings.is_none(), "defaults must not be cached");
        let _ = fs::remove_dir(&path);
    }

    #[test]
    fn path_under_a_regular_file_is_not_treated_as_missing() {
        let parent = temp_path("parent-file");
        fs::write(&parent, "x").unwrap();
        let path = parent.join("settings.json");
        let cache = Mutex::new(Cache::default());
        // Error kind varies by platform; either way it must not be Ok(defaults)+cached.
        if load_from_path(&path).is_ok() {
            // NotFound on this platform: acceptable, nothing may have been created
            assert!(!path.exists());
        }
        let _ = update_at(&path, &cache, true, |s| Ok(s.window.locked = true));
        assert_eq!(fs::read_to_string(&parent).unwrap(), "x", "parent file untouched");
        let _ = fs::remove_file(&parent);
    }
}
