// SPDX-License-Identifier: GPL-3.0-only
//! Cover effects the Slint software renderer cannot draw itself: the blurred
//! backdrop (legacy BlurBackdrop.svelte) and vinyl rotation frames. Buffers
//! are returned (not `slint::Image`, which is not `Send`) so the work can run
//! off the UI thread.
use image::imageops::{self, FilterType};
use slint::{Rgba8Pixel, SharedPixelBuffer};

pub type Buffer = SharedPixelBuffer<Rgba8Pixel>;

/// Blurred, darkened cover for the backdrop; `None` if the bytes don't decode.
pub fn blurred(bytes: &[u8]) -> Option<Buffer> {
    // Downscale first: a 24px blur leaves no detail that 48px can't hold.
    let small = image::load_from_memory(bytes).ok()?.resize_to_fill(48, 48, FilterType::Triangle).to_rgba8();
    // CSS blur(24px) over a cover-fitted image ~430px wide -> sigma ~2.7 at 48px.
    let mut img = imageops::blur(&small, 2.7);
    for p in img.pixels_mut() {
        for c in &mut p.0[..3] {
            *c = (*c as f32 * 0.55) as u8; // brightness(0.55)
        }
    }
    // Smooth upscale so the renderer's own scaling has little left to do.
    let img = imageops::resize(&img, 128, 128, FilterType::Triangle);
    Some(Buffer::clone_from_slice(img.as_raw(), img.width(), img.height()))
}

/// Square `size`px copy of the cover, the source for vinyl frames.
pub fn vinyl_source(img: &impl image::GenericImageView<Pixel = image::Rgba<u8>>, size: u32) -> Buffer {
    let img = imageops::resize(img, size, size, FilterType::Triangle);
    Buffer::clone_from_slice(img.as_raw(), size, size)
}

/// `src` (a vinyl source) scaled to `size`px.
pub fn resized(src: &Buffer, size: u32) -> Buffer {
    match image::ImageBuffer::<image::Rgba<u8>, &[u8]>::from_raw(src.width(), src.height(), src.as_bytes()) {
        Some(view) => vinyl_source(&view, size),
        None => src.clone(), // unreachable: the buffer always holds w x h pixels
    }
}

/// `src` rotated clockwise by `degrees` around its centre (bilinear);
/// corners that fall outside stay transparent (vinyl is clipped round).
pub fn rotated(src: &Buffer, degrees: f32) -> Buffer {
    let (w, h) = (src.width(), src.height());
    let px = src.as_slice();
    let mut out = Buffer::new(w, h);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let at = |x: i64, y: i64| {
        let (x, y) = (x.clamp(0, w as i64 - 1) as usize, y.clamp(0, h as i64 - 1) as usize);
        px[y * w as usize + x]
    };
    for (i, o) in out.make_mut_slice().iter_mut().enumerate() {
        let (dx, dy) = ((i as u32 % w) as f32 + 0.5 - cx, (i as u32 / w) as f32 + 0.5 - cy);
        // inverse rotation: where this output pixel comes from
        let (sx, sy) = (cos * dx + sin * dy + cx - 0.5, -sin * dx + cos * dy + cy - 0.5);
        if sx < -0.5 || sy < -0.5 || sx > w as f32 - 0.5 || sy > h as f32 - 0.5 {
            continue;
        }
        let (x0, y0) = (sx.floor(), sy.floor());
        let (fx, fy) = (sx - x0, sy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let [a, b, c, d] = [at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1)];
        let mix = |a: u8, b: u8, c: u8, d: u8| {
            let top = a as f32 + (b as f32 - a as f32) * fx;
            let bottom = c as f32 + (d as f32 - c as f32) * fx;
            (top + (bottom - top) * fy).round() as u8
        };
        *o = Rgba8Pixel { r: mix(a.r, b.r, c.r, d.r), g: mix(a.g, b.g, c.g, d.g), b: mix(a.b, b.b, c.b, d.b), a: mix(a.a, b.a, c.a, d.a) };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([200, 100, 50, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn blurred_rejects_garbage() {
        assert!(blurred(b"not an image").is_none());
        assert!(blurred(&[]).is_none());
    }

    #[test]
    fn blurred_handles_a_1x1_cover_and_darkens_it() {
        let buf = blurred(&png(1, 1)).expect("1x1 decodes");
        let px = buf.as_slice()[buf.as_slice().len() / 2];
        // brightness(0.55): 200 -> 110
        assert!((105..=115).contains(&px.r), "{px:?}");
        assert_eq!(px.a, 255);
    }

    #[test]
    fn resized_scales_a_vinyl_source() {
        let out = resized(&Buffer::new(256, 256), 82);
        assert_eq!((out.width(), out.height()), (82, 82));
    }

    #[test]
    fn rotated_quarter_turn_moves_the_top_left_pixel_to_the_top_right() {
        let mut src = Buffer::new(4, 4);
        src.make_mut_slice()[0] = Rgba8Pixel { r: 255, g: 0, b: 0, a: 255 };
        assert_eq!(rotated(&src, 0.0).as_slice(), src.as_slice());
        let out = rotated(&src, 90.0);
        assert_eq!(out.as_slice()[3].r, 255, "clockwise: top-left -> top-right");
        assert_eq!(out.as_slice()[0].r, 0);
    }
}
