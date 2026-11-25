//! Shared playback state and its binding onto the widget's Slint properties.
use std::cell::RefCell;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use slint::{Color, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};

use crate::media::{self, Snapshot};
use crate::palette::{self, Palette};
use crate::settings::{self, AppearanceSettings};
use crate::ui::{Theme, Tokens, WidgetWindow};
use crate::widget_window::{self, with_ui};
use slint::ComponentHandle;

const TICK: Duration = Duration::from_millis(16);

type Cover = Option<(SharedPixelBuffer<Rgba8Pixel>, Option<Palette>)>;

#[derive(Default)]
struct State {
    snapshot: Option<Snapshot>,
    palette: Option<Palette>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static TICKER: Timer = Timer::default();
}

/// Start the media backend and forward its snapshots to the UI thread.
/// Covers are decoded (and their palette extracted) here, off the UI thread,
/// only when the cover bytes change.
pub fn start() {
    let (tx, rx) = mpsc::channel::<Snapshot>();
    media::spawn(tx);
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

fn decode_cover(bytes: &[u8]) -> Cover {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let buf = SharedPixelBuffer::clone_from_slice(img.as_raw(), img.width(), img.height());
    Some((buf, palette::extract(bytes)))
}

/// `cover`: `None` = unchanged, `Some(None)` = no/undecodable cover.
fn on_snapshot(snap: Snapshot, cover: Option<Cover>) {
    with_ui(|ui| {
        let track = snap.track.as_ref();
        ui.set_has_track(track.is_some());
        ui.set_title_text(track.map_or("", |t| t.title.as_str()).into());
        ui.set_artist(track.map_or("", |t| t.artist.as_str()).into());
        ui.set_duration_text(format_duration(track.map_or(Duration::ZERO, |t| t.duration)).into());
        ui.set_playing(snap.playing);
        if let Some(cover) = cover {
            let (image, palette) = match cover {
                Some((buf, palette)) => (Some(Image::from_rgba8(buf)), palette),
                None => (None, None),
            };
            ui.set_has_cover(image.is_some());
            ui.set_cover(image.unwrap_or_default());
            STATE.with_borrow_mut(|s| s.palette = palette);
        }
    });
    STATE.with_borrow_mut(|s| s.snapshot = Some(snap));
    apply_theme();
    visibility_changed();
    widget_window::reevaluate_auto_hide();
}

pub fn is_playing() -> bool {
    STATE.with_borrow(|s| s.snapshot.as_ref().is_some_and(|s| s.playing))
}

pub fn duration() -> Option<Duration> {
    STATE.with_borrow(|s| Some(s.snapshot.as_ref()?.track.as_ref()?.duration))
}

/// Run the 16 ms progress ticker only while playing and visible.
pub fn visibility_changed() {
    update_progress();
    let run = is_playing() && widget_window::is_visible();
    TICKER.with(|t| match (run, t.running()) {
        (true, false) => t.start(TimerMode::Repeated, TICK, update_progress),
        (false, true) => t.stop(),
        _ => {}
    });
}

fn update_progress() {
    let Some((pos, dur)) = STATE.with_borrow(|s| {
        let snap = s.snapshot.as_ref()?;
        let dur = snap.track.as_ref()?.duration;
        let elapsed = if snap.playing { Instant::now() - snap.position_at } else { Duration::ZERO };
        Some(((snap.position + elapsed).min(dur), dur))
    }) else {
        return;
    };
    with_ui(|ui| {
        ui.set_progress(if dur.is_zero() { 0.0 } else { pos.as_secs_f32() / dur.as_secs_f32() });
        let text = format_duration(pos);
        if ui.get_position_text() != text.as_str() {
            ui.set_position_text(text.into());
        }
    });
}

/// Re-apply colours after the palette or appearance settings changed.
pub fn apply_theme() {
    let appearance = settings::load().appearance;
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
    fn hex_to_color_rejects_garbage() {
        assert_eq!(hex_to_color(""), None);
        assert_eq!(hex_to_color("#12345"), None);
        assert_eq!(hex_to_color("#zzzzzz"), None);
        assert_eq!(hex_to_color("#ééé"), None);
    }
}
