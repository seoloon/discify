use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use image::GenericImageView;
use serde::Serialize;

use crate::errors::AppResult;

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
    if let Some(cached) = cache()
        .lock()
        .expect("palette cache lock poisoned")
        .get(image_url)
        .cloned()
    {
        return Ok(cached);
    }

    let bytes = reqwest::get(image_url).await?.bytes().await?;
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
    ranked.sort_by(|a, b| b.0.cmp(&a.0));

    let dominant = ranked[0].1;
    // Prefer a secondary/accent that's visually distinct from the dominant
    // color rather than just the next-largest (near-identical) bucket.
    let distinct = ranked
        .iter()
        .skip(1)
        .find(|(_, c)| color_distance(dominant, *c) > 40.0)
        .map(|(_, c)| *c);
    let secondary = distinct.unwrap_or_else(|| shift(dominant, 24));
    let accent = ranked
        .iter()
        .skip(1)
        .filter(|(_, c)| color_distance(dominant, *c) > 40.0)
        .max_by(|a, b| saturation(a.1).total_cmp(&saturation(b.1)))
        .map(|(_, c)| *c)
        .unwrap_or_else(|| shift(dominant, 48));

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

fn shift((r, g, b): (u8, u8, u8), amount: i16) -> (u8, u8, u8) {
    let clamp = |v: u8| (v as i16 + amount).clamp(0, 255) as u8;
    (clamp(r), clamp(g), clamp(b))
}

fn color_distance((r1, g1, b1): (u8, u8, u8), (r2, g2, b2): (u8, u8, u8)) -> f64 {
    let dr = r1 as f64 - r2 as f64;
    let dg = g1 as f64 - g2 as f64;
    let db = b1 as f64 - b2 as f64;
    (dr * dr + dg * dg + db * db).sqrt()
}

fn saturation((r, g, b): (u8, u8, u8)) -> f64 {
    let (r, g, b) = (r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max == 0.0 {
        0.0
    } else {
        (max - min) / max
    }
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
