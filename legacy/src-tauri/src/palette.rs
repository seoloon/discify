use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use image::GenericImageView;
use serde::Serialize;

use crate::errors::{AppError, AppResult};

/// Spotify's own image CDN — the only host this command will ever fetch
/// from. `image_url` arrives here via a Tauri command, i.e. straight from
/// whatever JS is running in the webview; without this allowlist the backend
/// would happily issue an HTTP GET to *any* URL a caller supplies (arbitrary
/// internal network addresses, cloud metadata endpoints, etc.) — a classic
/// SSRF, and one running with the Rust backend's own network access rather
/// than the webview's CSP-restricted one. Matches the `img-src` entry
/// already allowlisted for this same host in `tauri.conf.json`.
const ALLOWED_IMAGE_HOST: &str = "i.scdn.co";

fn validate_image_url(image_url: &str) -> AppResult<()> {
    let parsed = url::Url::parse(image_url)
        .map_err(|_| AppError::Settings("URL de pochette invalide.".into()))?;
    let host_ok = parsed.host_str() == Some(ALLOWED_IMAGE_HOST);
    if parsed.scheme() == "https" && host_ok {
        Ok(())
    } else {
        Err(AppError::Settings(format!(
            "URL de pochette refusée (hôte attendu : {ALLOWED_IMAGE_HOST})."
        )))
    }
}

/// Extraction runs on a small thumbnail, not the full album art — plenty
/// accurate for "dominant/secondary/accent" and much cheaper than analyzing
/// a full-resolution JPEG.
const THUMBNAIL_SIZE: u32 = 48;
/// Each channel is bucketed into this many steps (coarse quantization) so
/// near-identical pixels count toward the same dominant color.
const BUCKETS_PER_CHANNEL: u32 = 6;
const CACHE_CAP: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct Palette {
    pub dominant: String,
    pub secondary: String,
    pub accent: String,
    pub is_dark: bool,
}

fn cache() -> &'static Mutex<HashMap<String, Palette>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Palette>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub async fn extract(image_url: &str) -> AppResult<Palette> {
    validate_image_url(image_url)?;

    if let Some(cached) = cache()
        .lock()
        .expect("palette cache lock poisoned")
        .get(image_url)
        .cloned()
    {
        return Ok(cached);
    }

    // Shared, timeout-configured client — a bare `reqwest::get()` builds a
    // fresh client with no timeout, so a stalled connection here would hang
    // this call forever (same class of bug already fixed for every other
    // network call in the app; see rate_limit::REQUEST_TIMEOUT).
    let bytes = crate::spotify::rate_limit::http_client()
        .get(image_url)
        .send()
        .await?
        .bytes()
        .await?;
    let palette = tokio::task::spawn_blocking(move || compute_palette(&bytes))
        .await
        .map_err(|e| crate::errors::AppError::Settings(format!("Analyse d'image annulée : {e}")))??;

    let mut guard = cache().lock().expect("palette cache lock poisoned");
    if guard.len() >= CACHE_CAP {
        guard.clear();
    }
    guard.insert(image_url.to_string(), palette.clone());

    Ok(palette)
}

fn compute_palette(bytes: &[u8]) -> AppResult<Palette> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| crate::errors::AppError::Settings(format!("Image de pochette illisible : {e}")))?
        .thumbnail(THUMBNAIL_SIZE, THUMBNAIL_SIZE);

    let bucket_size = (256 / BUCKETS_PER_CHANNEL).max(1);
    // bucket key -> (pixel count, running RGB sum) for computing an average
    // color per bucket rather than just the bucket's quantized midpoint.
    let mut buckets: HashMap<(u32, u32, u32), (u64, u64, u64, u64)> = HashMap::new();

    for (_, _, pixel) in img.pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 32 {
            continue; // skip near-transparent pixels (padding, rounded corners)
        }
        let key = (
            (r as u32) / bucket_size,
            (g as u32) / bucket_size,
            (b as u32) / bucket_size,
        );
        let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
        entry.0 += 1;
        entry.1 += r as u64;
        entry.2 += g as u64;
        entry.3 += b as u64;
    }

    if buckets.is_empty() {
        return Ok(Palette {
            dominant: "#282828".into(),
            secondary: "#3a3a3a".into(),
            accent: "#1db954".into(),
            is_dark: true,
        });
    }

    let mut ranked: Vec<(u64, (u8, u8, u8))> = buckets
        .into_iter()
        .map(|(_, (count, r, g, b))| {
            (count, ((r / count) as u8, (g / count) as u8, (b / count) as u8))
        })
        .collect();
    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));

    let dominant = ranked[0].1;
    // Accent/secondary are *derived from the dominant color itself* (same
    // hue, adjusted saturation/lightness) rather than picked from some
    // other bucket in the image — hunting for "the most saturated distant
    // color" used to occasionally grab an unrelated fleck of the artwork,
    // which read as a basically random accent color unrelated to what
    // anyone would call "the dominant color of this cover".
    let (h, s, l) = rgb_to_hsl(dominant);
    let accent = hsl_to_rgb(h, s.clamp(0.35, 1.0), l.clamp(0.35, 0.65));
    let secondary = hsl_to_rgb(h, s * 0.6, (l * 0.7).clamp(0.1, 0.85));

    Ok(Palette {
        dominant: to_hex(dominant),
        secondary: to_hex(secondary),
        accent: to_hex(accent),
        is_dark: relative_luminance(dominant) < 0.5,
    })
}

fn to_hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn rgb_to_hsl((r, g, b): (u8, u8, u8)) -> (f64, f64, f64) {
    let r = r as f64 / 255.0;
    let g = g as f64 / 255.0;
    let b = b as f64 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;

    if (max - min).abs() < f64::EPSILON {
        return (0.0, 0.0, l);
    }

    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    if s.abs() < f64::EPSILON {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }

    fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            return p + (q - p) * 6.0 * t;
        }
        if t < 1.0 / 2.0 {
            return q;
        }
        if t < 2.0 / 3.0 {
            return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
        }
        p
    }

    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let to_u8 = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;

    (
        to_u8(hue_to_rgb(p, q, h + 1.0 / 3.0)),
        to_u8(hue_to_rgb(p, q, h)),
        to_u8(hue_to_rgb(p, q, h - 1.0 / 3.0)),
    )
}

/// WCAG relative luminance, used to decide whether light or dark text reads
/// better over this color.
fn relative_luminance((r, g, b): (u8, u8, u8)) -> f64 {
    let channel = |v: u8| {
        let c = v as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_real_spotify_cdn_url() {
        assert!(validate_image_url("https://i.scdn.co/image/ab67616d0000b273abc123").is_ok());
    }

    #[test]
    fn rejects_non_spotify_hosts() {
        // The SSRF case this guards against: an attacker-controlled or
        // internal-network URL smuggled in through the image_url argument.
        assert!(validate_image_url("https://evil.example.com/image.jpg").is_err());
        assert!(validate_image_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_image_url("http://localhost:9999/internal").is_err());
    }

    #[test]
    fn rejects_non_https_scheme_even_for_the_right_host() {
        assert!(validate_image_url("http://i.scdn.co/image/abc123").is_err());
    }

    #[test]
    fn rejects_malformed_urls() {
        assert!(validate_image_url("not a url").is_err());
        assert!(validate_image_url("").is_err());
        assert!(validate_image_url("javascript:alert(1)").is_err());
    }

    fn approx_eq((r1, g1, b1): (u8, u8, u8), (r2, g2, b2): (u8, u8, u8), tolerance: i16) {
        assert!((r1 as i16 - r2 as i16).abs() <= tolerance, "r: {r1} vs {r2}");
        assert!((g1 as i16 - g2 as i16).abs() <= tolerance, "g: {g1} vs {g2}");
        assert!((b1 as i16 - b2 as i16).abs() <= tolerance, "b: {b1} vs {b2}");
    }

    #[test]
    fn rgb_to_hsl_to_rgb_round_trips() {
        for color in [(220, 40, 40), (30, 200, 90), (10, 60, 220), (255, 255, 255), (0, 0, 0), (128, 128, 128)] {
            let (h, s, l) = rgb_to_hsl(color);
            let back = hsl_to_rgb(h, s, l);
            approx_eq(color, back, 2);
        }
    }

    #[test]
    fn accent_derived_from_dominant_keeps_the_same_hue() {
        // A saturated, mid-lightness dominant color should map to an accent
        // with the same hue (same color family), not an unrelated color.
        let dominant = (180, 60, 60); // a saturated red
        let (h_dom, _, _) = rgb_to_hsl(dominant);
        let (h_sat, s, l) = rgb_to_hsl(dominant);
        let accent = hsl_to_rgb(h_sat, s.max(0.35).min(1.0), l.clamp(0.35, 0.65));
        let (h_accent, _, _) = rgb_to_hsl(accent);
        assert!((h_dom - h_accent).abs() < 0.01, "accent hue should match dominant hue");
    }

    #[test]
    fn grayscale_dominant_has_zero_saturation() {
        let (_, s, l) = rgb_to_hsl((128, 128, 128));
        assert_eq!(s, 0.0);
        assert!((l - 0.5019607843137255).abs() < 0.001);
    }

    #[test]
    fn undecodable_image_bytes_return_an_error() {
        let result = compute_palette(b"not a real image");
        assert!(result.is_err());
    }
}
