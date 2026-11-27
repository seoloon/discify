// SPDX-License-Identifier: GPL-3.0-only
//! The widget presets, their native window sizes (legacy `layouts.ts`) and
//! the hardware presets' geometry (docs/design/presets-materiels.md).

/// (id, width, height, cover side) in logical px, before `window.size_scale`;
/// the cover side must match the layout's `AlbumArt` (0: no cover), it sizes
/// the rotated vinyl frames (the turntable's label spins too).
const LAYOUTS: [(&str, f64, f64, f64); 10] = [
    ("compact", 360.0, 110.0, 82.0),
    ("boxy", 340.0, 170.0, 130.0),
    ("gallery", 240.0, 350.0, 216.0),
    ("minimal", 300.0, 54.0, 32.0),
    ("macos", 340.0, 122.0, 68.0),
    ("shell", 360.0, 156.0, 0.0),
    ("discord", 360.0, 146.0, 76.0),
    ("turntable", 380.0, 200.0, 64.0),
    ("cassette", 380.0, 220.0, 0.0),
    ("ticket", 420.0, 160.0, 0.0),
];

/// The known id for `id`; unknown ids fall back to compact (legacy `findLayout`).
pub fn find(id: &str) -> &'static str {
    entry(id).0
}

pub fn window_size(id: &str) -> (f64, f64) {
    let (_, w, h, _) = entry(id);
    (w, h)
}

/// Side of the cover shown by the layout, logical px; 0 when it shows none.
pub fn cover_size(id: &str) -> f64 {
    entry(id).3
}

/// Whether the layout draws the captured audio (waveform or VU-meters).
pub fn shows_audio(id: &str) -> bool {
    !["shell", "turntable", "ticket"].contains(&find(id))
}

fn entry(id: &str) -> (&'static str, f64, f64, f64) {
    LAYOUTS.into_iter().find(|l| l.0 == id).unwrap_or(LAYOUTS[0])
}

/// Turntable tonearm angle in degrees (SVG `rotate`, clockwise from +x)
/// for a 0..1 progress: the tip, 116 px from the pivot (186, 26), lies on
/// the groove of radius 76 - 40 p around the disc centre (100, 100), so it
/// travels from the disc edge to near the label. Solution in [140, 200].
pub fn tonearm_angle(progress: f32) -> f32 {
    const PIVOT: (f32, f32) = (186.0, 26.0);
    const CENTRE: (f32, f32) = (100.0, 100.0);
    const ARM: f32 = 116.0;
    let p = if progress.is_finite() { progress.clamp(0.0, 1.0) } else { 0.0 };
    let r = 76.0 - 40.0 * p;
    let (dx, dy) = (PIVOT.0 - CENTRE.0, PIVOT.1 - CENTRE.1);
    let d = dx.hypot(dy);
    // |d + ARM u|^2 = r^2  <=>  d.u = (r^2 - |d|^2 - ARM^2) / (2 ARM)
    let cos = ((r * r - d * d - ARM * ARM) / (2.0 * ARM * d)).clamp(-1.0, 1.0);
    (dy.atan2(dx) - cos.acos()).to_degrees().rem_euclid(360.0).clamp(140.0, 200.0)
}

/// Cassette VU needle position, 0 (rest) ..= 1 (pinned), from the raw
/// capture `rms`: -36 dBFS reads 0, -6 dBFS full scale.
pub fn vu_level(rms: f32) -> f32 {
    if rms.is_nan() || rms <= 0.0 {
        return 0.0;
    }
    ((20.0 * rms.log10() + 36.0) / 30.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_sizes_match_legacy_layouts() {
        assert_eq!(window_size("compact"), (360.0, 110.0));
        assert_eq!(window_size("boxy"), (340.0, 170.0));
        assert_eq!(window_size("gallery"), (240.0, 350.0));
        assert_eq!(window_size("minimal"), (300.0, 54.0));
        assert_eq!(window_size("macos"), (340.0, 122.0));
        assert_eq!(window_size("shell"), (360.0, 156.0));
        assert_eq!(window_size("discord"), (360.0, 146.0));
        assert_eq!(cover_size("gallery"), 216.0);
        assert_eq!(cover_size("shell"), 0.0, "Shell shows no cover: no vinyl spin");
    }

    #[test]
    fn hardware_presets_have_their_design_sizes() {
        assert_eq!(window_size("turntable"), (380.0, 200.0));
        assert_eq!(window_size("cassette"), (380.0, 220.0));
        assert_eq!(window_size("ticket"), (420.0, 160.0));
        assert_eq!(cover_size("turntable"), 64.0, "the spinning label");
        assert_eq!(find("ticket"), "ticket");
    }

    #[test]
    fn unknown_layout_falls_back_to_compact() {
        assert_eq!(window_size("platine"), (360.0, 110.0));
        assert_eq!(window_size(""), (360.0, 110.0));
        assert_eq!(find("Statut"), "compact");
        assert_eq!(find("Cassette"), "compact");
        assert_eq!(find("discord"), "discord");
    }

    #[test]
    fn only_audio_layouts_need_the_capture() {
        for id in ["compact", "boxy", "gallery", "minimal", "macos", "discord", "cassette"] {
            assert!(shows_audio(id), "{id}");
        }
        for id in ["shell", "turntable", "ticket"] {
            assert!(!shows_audio(id), "{id}");
        }
    }

    #[test]
    fn tonearm_follows_progress_like_the_reference() {
        // reference/hardware/platine.html at 46 %: rotate(168.25)
        assert!((tonearm_angle(0.46) - 168.25).abs() < 0.2, "{}", tonearm_angle(0.46));
        // presets-materiels.md: about 178 -> 157
        assert!((tonearm_angle(0.0) - 178.0).abs() < 0.5, "{}", tonearm_angle(0.0));
        assert!((tonearm_angle(1.0) - 157.3).abs() < 0.5, "{}", tonearm_angle(1.0));
        assert!(tonearm_angle(0.2) > tonearm_angle(0.8), "moves inwards");
        assert_eq!(tonearm_angle(f32::NAN), tonearm_angle(0.0));
        assert_eq!(tonearm_angle(7.0), tonearm_angle(1.0));
    }

    #[test]
    fn vu_level_maps_decibels_and_rests_in_silence() {
        assert_eq!(vu_level(0.0), 0.0);
        assert_eq!(vu_level(f32::NAN), 0.0);
        assert_eq!(vu_level(-1.0), 0.0);
        assert_eq!(vu_level(0.01), 0.0); // -40 dBFS
        assert!((vu_level(0.1) - 0.533).abs() < 0.01); // -20 dBFS
        assert_eq!(vu_level(0.707), 1.0);
        assert!(vu_level(0.2) > vu_level(0.1));
    }
}
