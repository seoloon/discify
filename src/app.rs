// SPDX-License-Identifier: GPL-3.0-only
//! Shared playback state and its binding onto the widget's Slint properties.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use slint::{Color, Image, Model, ModelRc, SharedPixelBuffer, Timer, TimerMode, VecModel};

use crate::audio::{self, Waveform, analysis};
use crate::cover_fx::{self, Buffer};
use crate::media::{self, Snapshot};
use crate::palette::{self, Palette};
use crate::settings::{self, AppearanceSettings};
use crate::ui::{Look, Now, Theme, Tokens, WidgetWindow};
use crate::widget_window::{self, with_ui};
use crate::{layouts, settings_window};
use slint::ComponentHandle;

const TICK: Duration = Duration::from_millis(16);
/// Legacy `discify-spin`: one turn every 4 s.
const VINYL_TURN: Duration = Duration::from_secs(4);
/// Turntable label: 33⅓ rpm.
const TURNTABLE_TURN: Duration = Duration::from_millis(1800);
/// Turntable: the disc slows to a stop this long after a pause.
const SPIN_DOWN: Duration = Duration::from_millis(600);
/// Vinyl frames are rotated from a copy this size (the largest cover is
/// 216 logical px; Slint downscales).
const VINYL_PX: u32 = 256;

/// Everything derived from one cover, built off the UI thread.
struct Cover {
    image: Buffer,
    palette: Option<Palette>,
    blurred: Option<Buffer>,
    vinyl: Buffer,
}

#[derive(Default)]
struct State {
    snapshot: Option<Snapshot>,
    palette: Option<Palette>,
    vinyl: Option<Buffer>,
    /// `vinyl` at the shown cover's physical size: rotating the 256px
    /// master costs ~1 ms per frame (6 % of a core at 60 fps).
    spin_src: Option<Buffer>,
    /// Kept so a rebuilt widget window (and the settings window) get them back.
    cover: Option<Image>,
    blurred: Option<Image>,
    /// `cover_shape == "vinyl"`, cached so the ticker doesn't read settings.
    spin: bool,
    /// Windows animations on (`win32::animations_enabled`), cached likewise.
    motion: bool,
    /// Vinyl / label rotation in turns, and when it last advanced.
    turns: f32,
    turned_at: Option<Instant>,
    /// When playback last went from playing to paused (turntable spin-down).
    paused_at: Option<Instant>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static TICKER: Timer = Timer::default();
    /// `Now.wave4/9/3`: the waveform reduced for each preset family.
    static WAVES: [Rc<VecModel<f32>>; 3] = [4, 9, 3].map(|n| Rc::new(VecModel::from(vec![0.0; n])));
    /// Capture target channel and the last target sent.
    static CAPTURE: RefCell<Option<(mpsc::Sender<Option<u32>>, Option<u32>)>> = const { RefCell::new(None) };
    /// Cassette VU: the last `VU_LAG` levels (the R needle reads the oldest).
    static VU: RefCell<([f32; VU_LAG], usize)> = const { RefCell::new(([0.0; VU_LAG], 0)) };
    static VU_TIMER: Timer = Timer::default();
}

/// Start the media backend and forward its snapshots to the UI thread.
/// Covers are decoded (and their palette extracted) here, off the UI thread,
/// only when the cover bytes change.
pub fn start() {
    let (tx, rx) = mpsc::channel::<Snapshot>();
    media::spawn(tx);
    apply_sources();
    start_audio();
    let spawned = std::thread::Builder::new().name("media-ui".into()).spawn(move || {
        let mut last_cover: Option<Vec<u8>> = None;
        for snap in rx {
            let bytes = snap.track.as_ref().and_then(|t| t.cover.clone());
            let cover = (bytes != last_cover).then(|| bytes.as_deref().and_then(decode_cover));
            last_cover = bytes;
            if slint::invoke_from_event_loop(move || on_snapshot(snap, cover)).is_err() {
                break; // event loop gone
            }
        }
    });
    if let Err(e) = spawned {
        eprintln!("app: cannot start media bridge: {e}");
    }
}

/// Start the audio capture (driven by `sync_capture`) and forward its frames
/// to the UI thread.
fn start_audio() {
    let (pid_tx, pid_rx) = mpsc::channel();
    let (tx, rx) = mpsc::channel::<Waveform>();
    audio::spawn(pid_rx, tx);
    CAPTURE.set(Some((pid_tx, None)));
    let spawned = std::thread::Builder::new().name("audio-ui".into()).spawn(move || {
        for wave in rx {
            if slint::invoke_from_event_loop(move || on_waveform(wave)).is_err() {
                break; // event loop gone
            }
        }
    });
    if let Err(e) = spawned {
        eprintln!("app: cannot start audio bridge: {e}");
    }
}

/// Cassette R needle lag, in frames. shortcut: counts ~60 Hz frames, not
/// time (~0.4 s); fine while the capture runs at its usual rate.
const VU_LAG: usize = 24;
/// Frames stop in silence and on pause: needles fall back to rest after this.
const VU_REST: Duration = Duration::from_millis(250);

fn on_waveform(wave: Waveform) {
    crate::funky::hear(&wave);
    let l = layouts::vu_level(wave.rms);
    let r = VU.with_borrow_mut(|(ring, i)| {
        let r = std::mem::replace(&mut ring[*i], l);
        *i = (*i + 1) % VU_LAG;
        r
    });
    set_levels(l, r);
    VU_TIMER.with(|t| {
        t.start(TimerMode::SingleShot, VU_REST, || {
            VU.set(([0.0; VU_LAG], 0));
            set_levels(0.0, 0.0);
        })
    });
    WAVES.with(|models| {
        for m in models {
            for (i, v) in analysis::reduce(&wave.bands, m.row_count()).into_iter().enumerate() {
                m.set_row_data(i, v);
            }
        }
    });
}

fn set_levels(l: f32, r: f32) {
    with_ui(|ui| {
        let now = ui.global::<Now>();
        now.set_level_l(l);
        now.set_level_r(r);
    });
}

/// Capture the playing app's audio only while it plays and either the widget
/// shows audio (visible, `layouts::shows_audio`) or Funky Mode is on; a new source
/// pid re-attaches.
pub fn sync_capture() {
    let widget = widget_window::is_visible() && with_ui(|ui| layouts::shows_audio(&ui.get_layout())).unwrap_or(false);
    let pid = STATE
        .with_borrow(|s| s.snapshot.as_ref().filter(|s| s.playing).and_then(|s| s.source_pid))
        .filter(|_| widget || crate::funky::is_on());
    CAPTURE.with_borrow_mut(|c| {
        if let Some((tx, sent)) = c
            && *sent != pid
        {
            *sent = pid;
            let _ = tx.send(pid); // a dead capture thread just leaves the bars flat
        }
    });
}

/// Push `Settings.sources` to the media thread (live).
pub fn apply_sources() {
    let s = settings::load().sources;
    let priority = if s.priority == "list_order" { media::Priority::ListOrder } else { media::Priority::LatestStarted };
    media::set_policy(media::Policy { enabled: s.enabled.as_array(), priority });
}

fn decode_cover(bytes: &[u8]) -> Option<Cover> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    Some(Cover {
        image: SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height()),
        palette: palette::extract(bytes),
        blurred: cover_fx::blurred(bytes),
        vinyl: cover_fx::vinyl_source(&img, VINYL_PX),
    })
}

/// `cover`: `None` = unchanged, `Some(None)` = no/undecodable cover.
fn on_snapshot(snap: Snapshot, cover: Option<Option<Cover>>) {
    STATE.with_borrow_mut(|s| {
        if s.snapshot.as_ref().is_some_and(|p| p.playing) && !snap.playing {
            s.paused_at = Some(Instant::now());
        }
        if let Some(cover) = cover {
            s.spin_src = None;
            s.turns = 0.0; // the label shows the new cover as is until it spins
            (s.cover, s.palette, s.blurred, s.vinyl) = match cover {
                Some(c) => (Some(Image::from_rgba8(c.image)), c.palette, c.blurred.map(Image::from_rgba8), Some(c.vinyl)),
                None => (None, None, None, None),
            };
        }
        s.snapshot = Some(snap);
    });
    rebind();
    widget_window::reevaluate_auto_hide();
    settings_window::refresh();
    crate::funky::refresh();
}

/// Push the current track, cover and theme to the widget window; also after
/// `widget_window::rebuild` replaced it.
pub fn rebind() {
    STATE.with_borrow(|s| {
        with_ui(|ui| {
            let now = ui.global::<Now>();
            let track = s.snapshot.as_ref().and_then(|s| s.track.as_ref());
            now.set_has_track(track.is_some());
            now.set_title(track.map_or("", |t| t.title.as_str()).into());
            now.set_artist(track.map_or("", |t| t.artist.as_str()).into());
            now.set_duration_text(format_duration(track.map_or(Duration::ZERO, |t| t.duration)).into());
            now.set_playing(s.snapshot.as_ref().is_some_and(|s| s.playing));
            now.set_has_cover(s.cover.is_some());
            now.set_cover(s.cover.clone().unwrap_or_default());
            now.set_album(track.map_or("", |t| t.album.as_str()).into());
            now.set_track_text(track.map_or(String::new(), |t| track_text(t.number, t.count)).into());
            let look = ui.global::<Look>();
            look.set_spin_turns(s.turns);
            look.set_has_blurred(s.blurred.is_some());
            look.set_blurred(s.blurred.clone().unwrap_or_default());
            WAVES.with(|[w4, w9, w3]| {
                now.set_wave4(ModelRc::from(w4.clone()));
                now.set_wave9(ModelRc::from(w9.clone()));
                now.set_wave3(ModelRc::from(w3.clone()));
            });
        });
    });
    apply_theme();
    visibility_changed();
}

/// What the settings window's « en cours » card and Sources rows show.
pub struct NowPlaying {
    pub title: Option<String>,
    pub source: Option<media::Source>,
    pub cover: Option<Image>,
    pub sources: [media::SourceStatus; 4],
}

pub fn now_playing() -> NowPlaying {
    STATE.with_borrow(|s| {
        let snap = s.snapshot.as_ref();
        NowPlaying {
            title: snap.and_then(|s| s.track.as_ref()).map(|t| t.title.clone()),
            source: snap.and_then(|s| s.source),
            cover: s.cover.clone(),
            sources: snap.map(|s| s.sources).unwrap_or_default(),
        }
    })
}

/// What Funky Mode follows.
pub struct Playback {
    /// Identifies the track (seed of the pseudo-BPM); `None` without one.
    pub key: Option<String>,
    pub playing: bool,
    /// Extrapolated to now while playing.
    pub position: Duration,
    pub palette: Option<Palette>,
}

pub fn playback() -> Playback {
    STATE.with_borrow(|s| {
        let snap = s.snapshot.as_ref();
        let track = snap.and_then(|s| s.track.as_ref());
        let playing = snap.is_some_and(|s| s.playing);
        Playback {
            key: track.map(|t| format!("{}\u{1f}{}\u{1f}{}", t.title, t.artist, t.album)),
            playing,
            position: snap.map_or(Duration::ZERO, |s| s.position + if playing { s.position_at.elapsed() } else { Duration::ZERO }),
            palette: s.palette.clone(),
        }
    })
}

pub fn is_playing() -> bool {
    STATE.with_borrow(|s| s.snapshot.as_ref().is_some_and(|s| s.playing))
}

pub fn duration() -> Option<Duration> {
    STATE.with_borrow(|s| Some(s.snapshot.as_ref()?.track.as_ref()?.duration))
}

/// "07 / 12", "07" without a count, "" without a number.
fn track_text(number: u32, count: u32) -> String {
    match (number, count) {
        (0, _) => String::new(),
        (n, 0) => format!("{n:02}"),
        (n, c) => format!("{n:02} / {c:02}"),
    }
}

/// The turntable is still slowing down after a pause.
fn spinning_down() -> bool {
    let turntable = with_ui(|ui| ui.get_layout() == "turntable").unwrap_or(false);
    turntable && STATE.with_borrow(|s| s.motion && s.paused_at.is_some_and(|t| t.elapsed() < SPIN_DOWN))
}

/// Run the 16 ms progress ticker only while playing (or the turntable
/// spinning down) and visible.
pub fn visibility_changed() {
    update_progress();
    let shown = widget_window::is_visible();
    with_ui(|ui| ui.global::<Now>().set_shown(shown));
    let run = (is_playing() || spinning_down()) && shown;
    sync_capture();
    TICKER.with(|t| match (run, t.running()) {
        (true, false) => t.start(TimerMode::Repeated, TICK, update_progress),
        (false, true) => t.stop(),
        _ => {}
    });
}

fn update_progress() {
    spin_vinyl();
    if !is_playing() && !spinning_down() {
        TICKER.with(Timer::stop); // spin-down over (no-op when not running)
    }
    let Some((pos, dur)) = STATE.with_borrow(|s| {
        let snap = s.snapshot.as_ref()?;
        let dur = snap.track.as_ref()?.duration;
        let elapsed = if snap.playing { Instant::now() - snap.position_at } else { Duration::ZERO };
        Some(((snap.position + elapsed).min(dur), dur))
    }) else {
        return;
    };
    with_ui(|ui| {
        let now = ui.global::<Now>();
        let progress = if dur.is_zero() { 0.0 } else { pos.as_secs_f32() / dur.as_secs_f32() };
        now.set_progress(progress);
        // 0.1 deg steps: the arm repaints about once a second, not every tick.
        let arm = (layouts::tonearm_angle(progress) * 10.0).round() / 10.0;
        if now.get_tonearm() != arm {
            now.set_tonearm(arm);
        }
        let text = format_duration(pos);
        if now.get_position_text() != text.as_str() {
            now.set_position_text(text.into());
        }
    });
}

/// Next vinyl frame. Runs from the ticker, so only while playing (or the
/// turntable spinning down) and visible; the paused vinyl cover is shown
/// unrotated, like legacy's removed CSS animation, the turntable label stays
/// where it stopped. Skipped when the layout shows no cover (Shell); frames
/// are rotated at the cover's physical size. The turntable needs Windows
/// animations on.
fn spin_vinyl() {
    let playing = is_playing();
    let Some((px, turntable)) = with_ui(|ui| {
        let layout = ui.get_layout();
        ((layouts::cover_size(&layout) * ui.window().scale_factor() as f64).ceil() as u32, layout == "turntable")
    }) else {
        return;
    };
    let now = Instant::now();
    let frame = STATE.with_borrow_mut(|s| {
        let last = s.turned_at.replace(now);
        // The turntable label follows Windows animations, whatever the cover shape.
        let spins = if turntable { s.motion } else { s.spin };
        if !spins || px == 0 {
            return None;
        }
        let speed = match s.paused_at {
            _ if playing => 1.0,
            Some(t) if turntable => 1.0 - (now - t).as_secs_f32() / SPIN_DOWN.as_secs_f32(),
            _ => 0.0,
        };
        if speed <= 0.0 {
            return None;
        }
        // Capped step: no jump when the ticker restarts after a pause.
        let dt = last.map_or(0.0, |t| (now - t).as_secs_f32().min(0.05));
        let turn = if turntable { TURNTABLE_TURN } else { VINYL_TURN };
        s.turns = (s.turns + speed * dt / turn.as_secs_f32()).fract();
        // Without a cover the turntable label marker still turns.
        let frame = s.vinyl.as_ref().map(|master| {
            let px = px.min(master.width());
            if s.spin_src.as_ref().is_none_or(|b| b.width() != px) {
                s.spin_src = Some(cover_fx::resized(master, px));
            }
            cover_fx::rotated(s.spin_src.as_ref().unwrap_or(master), s.turns * 360.0)
        });
        Some((frame, s.turns))
    });
    if let Some((frame, turns)) = frame {
        with_ui(|ui| {
            let look = ui.global::<Look>();
            if let Some(frame) = frame {
                look.set_vinyl_frame(Image::from_rgba8(frame));
            }
            look.set_spin_turns(turns);
        });
    }
}

/// Re-apply colours after the palette or appearance settings changed.
pub fn apply_theme() {
    let appearance = settings::load().appearance;
    let motion = crate::win32::animations_enabled();
    STATE.with_borrow_mut(|s| {
        s.spin = appearance.cover_shape == "vinyl";
        s.motion = motion;
    });
    with_ui(|ui| ui.global::<Look>().set_motion(motion));
    STATE.with_borrow(|s| {
        with_ui(|ui| set_theme(ui, &appearance, s.palette.as_ref()));
    });
}

/// Port of legacy `applyAppearance.ts` onto the design tokens: Rust only
/// picks the inputs, `Theme` in theme.slint maps them to token colours.
fn set_theme(ui: &WidgetWindow, a: &AppearanceSettings, palette: Option<&Palette>) {
    let theme = ui.global::<Theme>();
    let dynamic = palette.filter(|_| a.magic_colors);
    let dynamic_bg = dynamic.filter(|_| a.dynamic_background);
    let tint = hex_to_color(&a.tint_color).unwrap_or_else(|| ui.global::<Tokens>().get_accent_default());
    theme.set_accent(dynamic.and_then(|p| hex_to_color(&p.accent)).unwrap_or(tint));
    let palette_bg = dynamic_bg.and_then(|p| hex_to_color(&p.dominant));
    theme.set_dynamic_bg(palette_bg.is_some());
    theme.set_palette_bg(palette_bg.unwrap_or_default());
    theme.set_palette_dark(dynamic_bg.is_none_or(|p| p.is_dark));
    theme.set_light(a.theme_mode != "dark");
    theme.set_opacity(a.opacity.clamp(0.0, 1.0));
    theme.set_graphite(a.finish == "graphite");
    let hw_tint = dynamic.and_then(|p| Some((hex_to_color(&p.dominant)?, p.is_dark)));
    theme.set_hw_tinted(hw_tint.is_some());
    if let Some((colour, dark)) = hw_tint {
        theme.set_hw_tint(colour);
        theme.set_hw_tint_dark(dark);
    }
    let look = ui.global::<Look>();
    look.set_cover_shape(a.cover_shape.as_str().into());
    look.set_glow(a.cover_glow);
    look.set_blur(a.cover_blur);
}

/// `m:ss`, floored, like legacy `formatDuration`.
pub fn format_duration(d: Duration) -> String {
    let s = d.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

/// `#rrggbb` / `#rgb` → colour; garbage → `None`.
pub fn hex_to_color(hex: &str) -> Option<Color> {
    let h = hex.strip_prefix('#').unwrap_or(hex);
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    let [r, g, b] = match h.len() {
        6 => [v >> 16, v >> 8, v].map(|c| (c & 0xff) as u8),
        3 => [v >> 8, v >> 4, v].map(|c| (c & 0xf) as u8 * 17),
        _ => return None,
    };
    Some(Color::from_rgb_u8(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_duration_matches_legacy() {
        assert_eq!(format_duration(Duration::ZERO), "0:00");
        assert_eq!(format_duration(Duration::from_secs(61)), "1:01");
        assert_eq!(format_duration(Duration::from_secs(65)), "1:05");
        assert_eq!(format_duration(Duration::from_secs(600)), "10:00");
        assert_eq!(format_duration(Duration::from_secs(5)), "0:05");
        // floors partial seconds instead of rounding
        assert_eq!(format_duration(Duration::from_millis(1_999)), "0:01");
    }

    #[test]
    fn hex_to_color_parses_long_and_short_forms() {
        assert_eq!(hex_to_color("#1db954"), Some(Color::from_rgb_u8(0x1d, 0xb9, 0x54)));
        assert_eq!(hex_to_color("ffffff"), Some(Color::from_rgb_u8(255, 255, 255)));
        assert_eq!(hex_to_color("#abc"), Some(Color::from_rgb_u8(0xaa, 0xbb, 0xcc)));
    }

    #[test]
    fn track_text_pads_and_hides_missing_numbers() {
        assert_eq!(track_text(7, 12), "07 / 12");
        assert_eq!(track_text(7, 0), "07");
        assert_eq!(track_text(0, 12), "");
        assert_eq!(track_text(123, 140), "123 / 140");
    }

    #[test]
    fn hex_to_color_rejects_garbage() {
        assert_eq!(hex_to_color(""), None);
        assert_eq!(hex_to_color("#12345"), None);
        assert_eq!(hex_to_color("#zzzzzz"), None);
        assert_eq!(hex_to_color("#ééé"), None);
    }
}
