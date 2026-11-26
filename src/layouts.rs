//! The seven widget presets and their native window sizes (legacy `layouts.ts`).

/// (id, width, height, cover side) in logical px, before `window.size_scale`;
/// the cover side must match the layout's `AlbumArt` (0: no cover).
const LAYOUTS: [(&str, f64, f64, f64); 7] = [
    ("compact", 360.0, 110.0, 82.0),
    ("boxy", 340.0, 170.0, 130.0),
    ("gallery", 240.0, 350.0, 216.0),
    ("minimal", 300.0, 54.0, 32.0),
    ("macos", 340.0, 122.0, 68.0),
    ("shell", 360.0, 156.0, 0.0),
    ("discord", 360.0, 146.0, 76.0),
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

fn entry(id: &str) -> (&'static str, f64, f64, f64) {
    LAYOUTS.into_iter().find(|l| l.0 == id).unwrap_or(LAYOUTS[0])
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
    fn unknown_layout_falls_back_to_compact() {
        assert_eq!(window_size("cassette"), (360.0, 110.0));
        assert_eq!(window_size(""), (360.0, 110.0));
        assert_eq!(find("Statut"), "compact");
        assert_eq!(find("discord"), "discord");
    }
}
