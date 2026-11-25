# Discify Slint + SMTC + Waveform Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace Tauri+Svelte+Spotify API with a Rust+Slint app fed by Windows SMTC and a real per-process audio waveform, with zero visual/feature loss (except volume, devices, OAuth login, Client ID, Premium).

**Architecture:** One Cargo package at the repo root. Old code moves to `legacy/` as the visual/behavioural reference until the last task deletes it. A `media` thread (SMTC) and an `audio` thread (WASAPI process loopback + FFT) publish into a shared `AppState`; Slint windows (widget, settings, one funky overlay per monitor) are updated through `slint::invoke_from_event_loop`. Settings keep the existing `settings.json` schema.

**Tech Stack:** Rust 2024, `slint` (winit backend; renderer chosen by RAM measurement in Task 4), `windows` crate (SMTC `GlobalSystemMediaTransportControlsSessionManager`, WASAPI `ActivateAudioInterfaceAsync` process loopback), `rustfft`, `tray-icon`, `global-hotkey`, `image`, `serde`.

**Spec:** `docs/superpowers/specs/2026-11-25-slint-smtc-waveform-design.md`

## Global Constraints

- Windows 10 2004+ only (process loopback requirement).
- Settings file stays `%APPDATA%\com.seoloon.discify\settings.json`, same JSON field names (`appearance.player_layout`, `window.size_scale`, ...); an existing file must load unchanged. `spotify_client_id` is ignored if present.
- Shortcuts unchanged: `Ctrl+Alt+D` toggle widget, `Ctrl+Alt+F` toggle Funky Mode.
- Allowed sources (AUMID substring, case-insensitive): `spotify`, `deezer`, `applemusic`, `youtubemusic` (YouTube Music desktop app). Any other SMTC session is ignored.
- Layout window sizes, slider ranges (`FUNKY_*_RANGE`, `SIZE_SCALE_RANGE = (0.75, 1.75)`), defaults and French UI strings are copied from `legacy/` verbatim.
- Visual parity is judged by running the legacy build (`git worktree add ../discify-legacy master`) next to the new one, same track, same settings.
- Idle RAM of the new build must be below the legacy build (measured in Task 4 and Task 9).
- Commit after each task; branch `slint`.

## Review Focus

- No allowed session running / session closes mid-play: widget shows the existing "nothing playing" state, no panic.
- Two allowed apps playing: the most recently playing one wins; switching must not leave a stale cover/waveform.
- Track without cover or with a tiny/corrupt thumbnail: palette falls back to tint colour, shapes still render.
- Process loopback target exits/restarts (Spotify relaunch changes PID): capture re-attaches, waveform decays to flat instead of freezing.
- Monitor unplugged while Funky/widget is on it, or saved position off-screen: widget falls back onto a visible monitor (existing `position.rs` behaviour).

---

### Task 1: Scaffold Slint crate, archive legacy

**Files:**
- Move: `src-tauri/`, `src/`, `index.html`, `funky.html`, `settings.html`, `package*.json`, `vite.config.js`, `svelte.config.js`, `tsconfig.json`, `public/` → `legacy/` (same relative layout)
- Create: `Cargo.toml`, `build.rs`, `src/main.rs`, `ui/widget.slint`, `assets/icon.png` (copy of `legacy/src-tauri/icons/128x128.png`)

**Interfaces:**
- Produces: binary `discify`; `ui/widget.slint` exports `component WidgetWindow inherits Window`; `slint::include_modules!()` in `main.rs`.

- [ ] **Step 1:** `git mv` the listed paths into `legacy/`; create the package (`edition = "2024"`, release profile copied from `legacy/src-tauri/Cargo.toml`: `lto`, `codegen-units = 1`, `strip`, plus `panic = "abort"`).
- [ ] **Step 2:** `build.rs` calls `slint_build::compile("ui/widget.slint")`; `main.rs` opens an empty frameless transparent `WidgetWindow` (`no-frame: true; background: transparent;`).
- [ ] **Step 3:** Run `cargo run` — a transparent frameless window appears and closes cleanly.
- [ ] **Step 4:** Commit `Scaffold Slint crate, archive legacy app`.

### Task 2: Core data layer (settings, palette, errors)

**Files:**
- Create: `src/settings.rs`, `src/palette.rs`, `src/error.rs`
- Source: `legacy/src-tauri/src/storage/settings.rs`, `palette.rs`, `errors.rs`

**Interfaces:**
- Produces: `settings::{Settings, WindowSettings, AppearanceSettings, WindowPosition, load() -> Settings, update(impl FnOnce(&mut Settings)) -> Result<(), Error>}` (process-wide cached, no Tauri `AppHandle`), consts `FUNKY_*_RANGE`, `SIZE_SCALE_RANGE`; `palette::{Palette, extract(&[u8]) -> Option<Palette>}`; `error::Error`.

- [ ] **Step 1:** Port the five existing settings tests (replace the `AppHandle`/path plumbing). Add `legacy_file_with_spotify_client_id_still_loads`.
- [ ] **Step 2:** Run `cargo test settings` — fails (module missing). Port the module: `settings_path()` resolves `dirs::config_dir()/com.seoloon.discify`; drop `spotify_client_id` from the struct (serde ignores unknown fields; do not add `deny_unknown_fields`).
- [ ] **Step 3:** Port `palette.rs` with its tests untouched. Add `extract_returns_none_on_garbage_bytes`.
- [ ] **Step 4:** `cargo test` passes. Commit.

### Task 3: SMTC media backend

**Files:**
- Create: `src/media/mod.rs`, `src/media/smtc.rs`, `src/media/filter.rs`, `examples/smtc_dump.rs`

**Interfaces:**
- Produces:
  - `media::Track { title: String, artist: String, album: String, cover: Option<Vec<u8>>, duration: Duration }`
  - `media::Snapshot { track: Option<Track>, playing: bool, position: Duration, position_at: Instant, source_pid: Option<u32>, source: Option<Source> }`; `enum Source { Spotify, Deezer, AppleMusic, YouTubeMusic }`
  - `media::filter::source_of(aumid: &str) -> Option<Source>`
  - `media::spawn(tx: std::sync::mpsc::Sender<Snapshot>)` (own thread, WinRT MTA); `media::Command { Play, Pause, Next, Previous, Seek(Duration) }` and `media::send(Command)`.
- Consumes: Task 2 `Error`.

- [ ] **Step 1:** Write `filter` tests: `"Spotify.exe"`, `"SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"`, `"AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"`, a Deezer AUMID and a YouTube Music AUMID map to the right `Source`; `"chrome.exe"` and `"Microsoft.ZuneMusic..."` → `None`. Run, fail, implement `source_of`.
- [ ] **Step 2:** Implement `smtc.rs`: on `SessionsChanged` / `CurrentSessionChanged` / `MediaPropertiesChanged` / `PlaybackInfoChanged` / `TimelinePropertiesChanged`, rebuild a `Snapshot` from the allowed session that is playing (else the last allowed one, else empty) and send it. Position is extrapolated by consumers from `position_at`, so there is no 1 s polling. Cover from `Thumbnail` stream → bytes. `source_pid` resolved from the AUMID's executable via `CreateToolhelp32Snapshot`.
- [ ] **Step 3:** `cargo run --example smtc_dump` prints snapshots. Manual check with Spotify (and Deezer/YouTube Music if installed), then Chrome (must print nothing). Expected: updates within ~100 ms of pressing next.
- [ ] **Step 4:** Commit.

### Task 4: Widget window with Compact layout

**Files:**
- Create: `src/app.rs` (shared state, snapshot → Slint property binding), `src/widget_window.rs`, `src/win32.rs` (click-through, always-on-top, hide from Alt-Tab), `src/tray.rs`, `src/hotkeys.rs`, `src/autostart.rs`, `ui/theme.slint`, `ui/layouts/compact.slint`, `ui/components/{album_art,progress,icons}.slint`
- Modify: `ui/widget.slint`, `src/main.rs`
- Visual source of truth: `legacy/src/features/appearance/layouts/CompactLayout.svelte`, `AlbumArt.svelte`, `legacy/src/widget/App.svelte`; behaviour: `legacy/src-tauri/src/window/{widget,position}.rs`, `legacy/src-tauri/src/lib.rs`

**Interfaces:**
- Consumes: `media::Snapshot`, `settings`, `palette::extract`.
- Produces: `WidgetWindow` properties `title, artist, cover: image, progress: float, playing: bool, layout: string, accent: color, background: color, opacity: float`; callbacks `play-pause()`, `next()`, `previous()`, `seek(float)`, `drag-started()`; Rust fns `widget_window::{show, hide, set_locked(bool), set_click_through(bool), set_scale(f64), apply_layout(&str)}`; `format_duration(Duration) -> String`.

- [ ] **Step 1:** Test `format_duration(65s) == "1:05"` (port `legacy/src/features/player/format.test.ts`). Implement.
- [ ] **Step 2:** Build Compact in Slint to match `CompactLayout.svelte` pixel for pixel (window 360×110, fonts/colours copied). Marquee for long titles via an animated `x`. Progress interpolated by a 16 ms timer only while `playing` and visible.
- [ ] **Step 3:** Window behaviour: always-on-top, drag unless locked, click-through, restore/save position with off-screen fallback, auto-hide after the pause delay with an opacity fade, hidden from taskbar, visible from launch.
- [ ] **Step 4:** Tray (`tray-icon`) with the same entries and French labels as `legacy/src-tauri/src/lib.rs`; global hotkeys (`global-hotkey`) for both shortcuts; autostart via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, reconciled on every startup.
- [ ] **Step 5:** Measure idle RAM (private working set, 60 s after launch, paused) for Slint renderers `femtovg`, `skia`, `software`; keep the lowest that renders transparency and rounded clipping correctly; record the numbers, and the legacy figure, in the commit message.
- [ ] **Step 6:** Side-by-side visual check against legacy Compact; commit.

### Task 5: Remaining six layouts and appearance options

**Files:**
- Create: `ui/layouts/{boxy,gallery,minimal,macos,shell,discord}.slint`, `src/cover_fx.rs`, `src/layouts.rs`
- Modify: `ui/widget.slint`, `src/widget_window.rs`
- Source: matching `legacy/src/features/appearance/layouts/*.svelte`, `BlurBackdrop.svelte`, `EqualizerBars.svelte`, `layouts.ts`, `applyAppearance.ts`

**Interfaces:**
- Produces: `cover_fx::blurred(&[u8]) -> Option<slint::Image>` (pre-blurred backdrop, computed once per track off the UI thread); `layouts::window_size(id: &str) -> (f64, f64)` (values from `layouts.ts`, unknown id → compact); Slint `cover-shape` (`square | canvas | vinyl | none`), glow, `theme-mode`, `magic-colors`, `dynamic-background`, `tint-color`.

- [ ] **Step 1:** Test `window_size` for all seven ids (e.g. `"minimal" == (300.0, 54.0)`) and the fallback. Implement.
- [ ] **Step 2:** One layout at a time (commit each): build, compare side-by-side with legacy on the same track, fix until indistinguishable. Equalizer bars keep their legacy animation until Task 8.
- [ ] **Step 3:** Cover shapes (vinyl rotates only while playing), glow, blur backdrop, magic colours / dynamic background, theme/tint, opacity. Test `blurred` returns `None` on garbage bytes and doesn't panic on a 1×1 image.
- [ ] **Step 4:** Corner-drag uniform resize bounded by `SIZE_SCALE_RANGE`, gated by `resizable`; persists `size_scale`.
- [ ] **Step 5:** Commit.

### Task 6: Settings window

**Files:**
- Create: `ui/settings.slint`, `ui/components/{toggle,slider,layout_thumbnail,cover_shape_thumbnail}.slint`, `src/settings_window.rs`
- Source: `legacy/src/features/settings/*`, `appearance/CustomizationPanel.svelte`, `LayoutThumbnail.svelte`, `CoverShapeThumbnail.svelte`, `widget/WindowBehaviorPanel.svelte`

**Interfaces:**
- Consumes: `settings::update`, `widget_window::*`.
- Produces: `settings_window::show()` — created on demand and dropped on close (keeps idle RAM low); every control writes through `settings::update` and applies live. No Spotify/auth/devices panels.

- [ ] **Step 1:** Test that clamping holds: `settings::set_funky_intensity(99.0)` stores `2.0`; same for speed, beat emphasis and `size_scale`. Implement clamped setters in `settings.rs`.
- [ ] **Step 2:** Port every control and French label from the legacy panels (layout picker with thumbnails, cover shape, glow/blur/magic/dynamic background, theme, tint, opacity, lock, click-through, resizable, hide-on-pause + delay, launch with session, all Funky settings).
- [ ] **Step 3:** Compare with legacy settings window side by side; commit.

### Task 7: Funky Mode overlays

**Files:**
- Create: `ui/funky.slint`, `src/funky.rs`
- Source: `legacy/src/funky/App.svelte`, `legacy/src-tauri/src/window/funky.rs`

**Interfaces:**
- Produces: `funky::sync(enabled: bool)` creating/destroying one transparent, click-through, always-on-top, borderless window per monitor; pure fns `funky::beat_phase(t: f64, bpm: f64, speed: f32) -> (u32, f32)` and `funky::pulse(...)` (signatures fixed when porting the Svelte maths); per-track pseudo-BPM, beat-4 emphasis, strobe, "Brûle mes yeux" lasers/spotlights, colour sources `cover | random | solid`, exactly as legacy.

- [ ] **Step 1:** Port the pseudo-BPM and beat/pulse maths as pure functions with tests (beat index cycles 1–4, beat-4 multiplier applied only when `beat_emphasis_enabled`, strobe gives only on/off values, sliders clamped).
- [ ] **Step 2:** Build the overlay rendering in Slint (edge glow, lasers as rotated rectangles). Compare with legacy on a real track.
- [ ] **Step 3:** Toggle from tray, settings and `Ctrl+Alt+F` (tray checkbox stays in sync); unplugging a monitor mid-run must not crash. Commit.

### Task 8: Real waveform

**Files:**
- Create: `src/audio/mod.rs`, `src/audio/capture.rs`, `src/audio/analysis.rs`, `ui/components/waveform.slint`

**Interfaces:**
- Consumes: `Snapshot.source_pid`.
- Produces: `audio::spawn(pid_rx: Receiver<Option<u32>>, out: Sender<Waveform>)`; `Waveform { bands: [f32; 48], rms: f32 }` at ~60 Hz, values `0.0..=1.0`; `analysis::bands(samples: &[f32], sample_rate: u32) -> [f32; 48]` (Hann window, `rustfft`, log-spaced bands, smoothed attack/release).

- [ ] **Step 1:** Tests for `analysis::bands`: silence → all `0.0`; a full-scale 1 kHz sine → the band containing 1 kHz is the maximum and every other band is below half of it; output always within `0.0..=1.0`.
- [ ] **Step 2:** Implement `analysis`; run the tests.
- [ ] **Step 3:** `capture.rs`: `ActivateAudioInterfaceAsync` with `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`, `PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE`, event-driven, float32. Re-attach when the pid changes; on failure or no pid emit decaying zero bands, never panic.
- [ ] **Step 4:** Capture runs only while the widget is visible and playing. Manual check: pausing the app flattens the waveform within ~200 ms; Chrome audio does not move it.
- [ ] **Step 5:** Do NOT wire the waveform into the existing layouts (user ruling: only some presets of the upcoming Claude Design redesign will host it). Deliver the pipeline plus a reusable `Waveform` Slint component (`bands: [float]`, `color: color`) and expose `Waveform` data on `AppState`; the legacy equalizer animation and progress bars stay untouched. Show the component in a throwaway example only (`examples/waveform_demo.rs`) to prove it moves. Commit.

### Task 9: Remove legacy, docs, release

**Files:**
- Delete: `legacy/`, `docs/SPOTIFY_SETUP.md`
- Modify: `README.md`, `docs/BUILDING.md`, `docs/MANUAL_TESTING.md`

- [ ] **Step 1:** Rewrite `docs/MANUAL_TESTING.md` for the new app and run it end to end (each layout, each toggle, tray, shortcuts, Funky, restart persistence, off-screen position, source app closed/open, non-allowed app playing).
- [ ] **Step 2:** Final idle/playing RAM and CPU comparison against the legacy release build; record in the README.
- [ ] **Step 3:** `git rm -r legacy`, update docs, bump version to `0.3.0`, `cargo build --release`, commit.
