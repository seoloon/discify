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
- Layout window sizes (seven original presets unchanged), slider ranges (`FUNKY_*_RANGE`, `SIZE_SCALE_RANGE = (0.75, 1.75)`) and defaults stay as in `legacy/`; UI copy follows `docs/design` (French).
- Visual source of truth is `docs/design/` (README.md first; HTML in `reference/` is authoritative; tokens via `docs/design/tokens.slint`, fonts in `assets/fonts`, brand in `assets/brand`). `legacy/` is the reference for BEHAVIOUR only. [NOUVEAU] items are approved by the user and in scope (Tasks 6, 7, 9). Widget runs on the Slint software renderer (5.5 MB idle).
- Idle RAM of the new build must be below the legacy build (measured in Task 4 and Task 10).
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
- Modify: `ui/widget.slint`, `src/widget_window.rs`, `src/settings.rs` (default `tint_color` already `#E2A355`)
- Visual source: `docs/design/presets.md` + `docs/design/reference/presets/<id>.html` (HTML is authoritative) + PNGs; behaviour source: `legacy/src/features/appearance/{AlbumArt,BlurBackdrop}.svelte`, `layouts.ts`, `applyAppearance.ts`

**Interfaces:**
- Produces: `cover_fx::blurred(&[u8]) -> Option<slint::Image>`; `layouts::window_size(id: &str) -> (f64, f64)` (sizes from `layouts.ts`; unknown id → compact); layout ids unchanged (`compact boxy gallery minimal macos shell discord`); the `discord` preset is displayed as "Statut". Slint `cover-shape` (`square | canvas | vinyl | none`), glow, theme (`sombre | clair | magic`).

- [ ] **Step 1:** Test `window_size` for all seven ids (e.g. `"minimal" == (300.0, 54.0)`) and the fallback. Implement.
- [ ] **Step 2:** One layout at a time (commit each), built from `docs/design` with tokens/fonts only; compare via the `examples/design_shot` helper from Task 4 against `reference/presets/<id>-{sombre,clair,magic}.png`.
- [ ] **Step 3:** Cover shapes (vinyl rotates only while playing), glow, blur backdrop, magic colours/dynamic background. The widget uses the Slint **software renderer** (5.5 MB idle, chosen in Task 4): if a visual effect (glow/blur/shadow) is unavailable there, do it in Rust (pre-rendered images) rather than switching renderer. Test `blurred` returns `None` on garbage bytes and doesn't panic on a 1×1 image.
- [ ] **Step 4:** Equalizer boxes keep the legacy animation until Task 8. Corner-drag uniform resize bounded by `SIZE_SCALE_RANGE`, gated by `resizable`, persisting `size_scale`.
- [ ] **Step 5:** Commit.

### Task 6: Settings window (4 sections incl. Sources)

**Files:**
- Create: `ui/settings.slint`, `ui/components/*` as `docs/design/reglages.md` lists, `src/settings_window.rs`
- Modify: `src/settings.rs` (new `sources` settings + clamped setters), `src/media/*` (source policy)
- Visual source: `docs/design/reglages.md` + `reference/settings/*.{html,png}`; behaviour source: `legacy/src/features/settings/*`, `widget/WindowBehaviorPanel.svelte`

**Interfaces:**
- Consumes: `settings::update`, `widget_window::*`, `media::Snapshot`.
- Produces: `settings_window::show()` — created on demand, dropped on close; (Task 4 hides every window from the taskbar via a global hook: the settings window must opt back in); `settings::Sources { enabled: {spotify, deezer, applemusic, youtubemusic: bool} (default all true), priority: "latest_started" | "list_order" (default "latest_started") }` under `Settings.sources`; `media::set_policy(Policy { enabled: [bool; 4], priority: Priority })` applied live; `media::Snapshot` extended so the UI can show each app's status (`En lecture` / `Inactif` / `Non détecté` / `Ignorée`) — add a `media::SourceStatus` list as needed.

- [ ] **Step 1:** Tests: clamping (`set_funky_intensity(99.0)` stores `2.0`, same for speed, beat emphasis, `size_scale`); `pick_session` honours `enabled` (a disabled app is never picked and is reported `Ignorée`) and `priority = list_order` (Spotify > Deezer > Apple Music > YouTube Music when several play); legacy settings file without `sources` loads with defaults.
- [ ] **Step 2:** Sections Apparence, Funky Mode, Comportement, Sources, exactly per `reglages.md`: sidebar with "en cours" card (source app name via SMTC), toggles/sliders/segmented controls, `Ctrl+Alt+D/F` key caps, « Taille d'origine » (`size_scale = 1`), « Recharger le widget » (rebuilds the widget window and restarts the media thread). No auth/devices.
- [ ] **Step 3:** Funky Mode section includes the Style (Néon / LED) and tempo-indicator controls from Task 7's settings (`funky_mode_style: "neon" | "led"` default `"neon"`, `funky_mode_tempo_indicator: bool` default false); add the fields to `AppearanceSettings` with serde defaults here.
- [ ] **Step 4:** Compare each section against `reference/settings/<section>.png`; commit.

### Task 7: Funky Mode overlays

**Files:**
- Create: `ui/funky.slint`, `src/funky.rs`
- Source: `docs/design/funky.md` + `reference/funky/*` (visual, incl. the NOUVEAU "LED" style and tempo indicator); behaviour/maths: `legacy/src/funky/App.svelte`, `legacy/src-tauri/src/window/funky.rs`

**Interfaces:**
- Produces: `funky::sync(enabled: bool)` creating/destroying one transparent, click-through, always-on-top, borderless window per monitor (same phase on all); pure fns for beat phase/pulse/strobe (signatures fixed when porting, reported by the implementer); colour sources `cover | random | solid`; style `neon | led`; optional tempo indicator.

- [ ] **Step 1:** Port pseudo-BPM and beat/pulse maths as pure functions with tests (beat index cycles 1–4, beat-4 multiplier only when `beat_emphasis_enabled`, strobe gives only on/off values, sliders clamped, same phase for any monitor count).
- [ ] **Step 2:** Rendering per `funky.md` (edge ring, conic gradient rotating one turn per 4 bars, halo, lasers/spotlights, LED style, tempo indicator). The widget is on the software renderer; for the overlays measure and choose per window whether a GPU renderer is needed for the 26 px halo blur, otherwise pre-render the ring/halo into images; overlays are created only while Funky Mode is on.
- [ ] **Step 3:** Toggle from tray, settings and `Ctrl+Alt+F` (tray checkbox via `tray::set_funky_checked`). Unplugging a monitor mid-run must not crash. Compare with `reference/funky/*.png` and the animated `.html`. Commit.

### Task 8: Real waveform

**Files:**
- Create: `src/audio/mod.rs`, `src/audio/capture.rs`, `src/audio/analysis.rs`, `ui/components/waveform.slint`
- Modify: layouts per the placement table in `docs/design/presets.md` § « Où brancher la waveform »

**Interfaces:**
- Consumes: `Snapshot.source_pid` (root process of the app; capture uses INCLUDE_TARGET_PROCESS_TREE).
- Produces: `audio::spawn(pid_rx: Receiver<Option<u32>>, out: Sender<Waveform>)`; `Waveform { bands: [f32; 48], rms: f32 }` at ~60 Hz, values `0.0..=1.0`; `analysis::bands(samples: &[f32], sample_rate: u32) -> [f32; 48]`; `ui/components/waveform.slint` `Waveform { bands: [float]; color: color; ... }`.

- [ ] **Step 1:** Tests for `analysis::bands`: silence → all `0.0`; a full-scale 1 kHz sine → the band containing 1 kHz is the maximum and every other band is below half of it; output within `0.0..=1.0`; downmix helper `reduce(bands: &[f32; 48], n: usize) -> Vec<f32>` returns n averaged groups (4, 9, 3).
- [ ] **Step 2:** Implement `analysis`; run the tests.
- [ ] **Step 3:** `capture.rs`: `ActivateAudioInterfaceAsync` with `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`, `PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE`, event-driven, float32. Re-attach when the pid changes; on failure or no pid emit decaying zero bands, never panic.
- [ ] **Step 4:** Capture runs only while the widget is visible and playing. Manual check: pausing the app flattens the waveform within ~200 ms; Chrome audio does not move it.
- [ ] **Step 5:** Wire the waveform in place of the equalizer box (user-confirmed, per the design table): Compact, Gallery, macOS, Statut = 4 bands; Boxy = 9; Minimal = 3; Shell = none. Bar height `max(0.15, band) × box`. Commit.

### Task 8b: Audio-reactive Funky Mode

**Files:**
- Create: `src/audio/onset.rs`
- Modify: `src/funky.rs` (the `drive()` seam), `src/audio/*`

**Interfaces:**
- Consumes: Task 8 capture/analysis; `funky::drive(..) -> Drive`, `FlashCap`.
- Produces: pure onset/tempo functions (signatures reported by the implementer).

- [ ] **Step 1:** Pure, tested functions: bass onset detection, loudness envelope, tempo estimate from onset intervals.
- [ ] **Step 2:** Drive Funky from them: onsets trigger impacts and flashes; loudness drives ring brightness and halo; estimated tempo drives rotation, lasers, LED chase and the tempo indicator. Intensity/speed/emphasis sliders still apply; if bar position is unknown, "accent 4th beat" applies to the strongest onsets.
- [ ] **Step 3:** Capture also runs while Funky Mode is on and playing, even with the widget hidden. Capture unavailable → current pseudo-BPM. Silence → fade out.
- [ ] **Step 4:** The 3/s ceiling (all flashes, impacts and hue jumps, including slider-drag phase jumps) and the animations-off behaviour hold for audio-driven input; tested. Commit.

### Task 9: Hardware presets (Platine, Cassette, Billet)

**Files:**
- Create: `ui/layouts/{turntable,cassette,ticket}.slint`
- Modify: `src/layouts.rs`, `src/settings.rs`, `src/widget_window.rs`, `ui/settings.slint`
- Source: `docs/design/presets-materiels.md` + `reference/hardware/*.{html,png}` (HTML authoritative, animated)

**Interfaces:**
- Produces: layout ids `turntable` (380×200), `cassette` (380×220), `ticket` (420×160); setting `appearance.finish: "aluminium" | "graphite"` (default `"aluminium"`), shown in the Apparence section only when a hardware preset is selected; hardware presets ignore light/dark and the user tint (accent fixed `#FF5A1F`); with `magic_colors` on, the cassette label and ticket paper take the cover palette; Cassette VU needles = waveform `rms`.

- [ ] **Step 1:** Extend `layouts::window_size` tests (`turntable == (380.0, 200.0)`, `cassette == (380.0, 220.0)`, `ticket == (420.0, 160.0)`) and unknown-id fallback still compact; settings round-trip with `finish`.
- [ ] **Step 2:** One preset at a time (commit each): build, compare against the `-aluminium` and `-graphite` PNGs at 46 % progress. Fonts IBM Plex Mono / Barlow Condensed from `assets/fonts`.
- [ ] **Step 3:** Animations (disc, reels, needles) run only while playing and are disabled when Windows client-area animations are off (`SystemParametersInfo(SPI_GETCLIENTAREAANIMATION)`); idle CPU while paused must be ~0.
- [ ] **Step 4:** Commit.

### Task 10: Remove legacy, docs, release

**Files:**
- Delete: `legacy/`, `docs/SPOTIFY_SETUP.md`
- Modify: `README.md`, `docs/BUILDING.md`, `docs/MANUAL_TESTING.md`; ship `assets/fonts/OFL-*.txt` with the app; app/exe icon from `assets/brand/app-icon.ico`

- [ ] **Step 1:** Rewrite `docs/MANUAL_TESTING.md` for the new app and run it end to end (each of the 10 layouts in 3 themes, each toggle, tray, shortcuts, Funky styles, restart persistence, off-screen position, source app closed/open, non-allowed app playing, Sources toggles).
- [ ] **Step 2:** Final idle/playing RAM and CPU comparison against the legacy release build; record in the README.
- [ ] **Step 3:** `git rm -r legacy`, update docs, bump version to `0.3.0`, `cargo build --release`, commit.
