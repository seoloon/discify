// SPDX-License-Identifier: GPL-3.0-only
//! Renders a preset with the design demo data (docs/design/README.md) to
//! `<out>/mine-<layout>-<sombre|clair|magic>[-<extra>].png`, for side-by-side
//! checks against docs/design/reference/presets/<layout>-*.png:
//! `SLINT_SCALE_FACTOR=2 cargo run --example design_shot -- <out> <layout> <theme> [empty|long|playing|canvas|vinyl|none|glow|blur]`
//! (hardware presets: `<theme>` is `aluminium`, `graphite` or `magic`)
use discify::layouts;
use discify::ui::{Look, Now, Theme, WidgetWindow};
use slint::{Color, ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

/// The design's demo cover: two radial glows over a 140deg gradient.
fn cover_buffer() -> SharedPixelBuffer<Rgba8Pixel> {
    let n = 432u32;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % n) as f32 / n as f32, (i as u32 / n) as f32 / n as f32);
        let t = ((x * 0.643 + y * 0.766) / 1.41).clamp(0.0, 1.0); // ~140deg
        let mut c = [lerp(59., 18., t), lerp(36., 53., t), lerp(112., 91., t)];
        for (cx, cy, r, col) in [(0.28, 0.30, 0.46, [255., 184., 107.]), (0.78, 0.72, 0.56, [224., 69., 123.])] {
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / r;
            let a = (1.0 - d).clamp(0.0, 1.0);
            for k in 0..3 {
                c[k] = lerp(c[k], col[k], a);
            }
        }
        *px = Rgba8Pixel { r: c[0] as u8, g: c[1] as u8, b: c[2] as u8, a: 255 };
    }
    buf
}

fn t_hw(ui: &WidgetWindow, name: &str) {
    let t = ui.global::<Theme>();
    t.set_graphite(name == "graphite");
    t.set_hw_tinted(name == "magic");
    t.set_hw_tint(Color::from_rgb_u8(0x2a, 0x1e, 0x45));
    t.set_hw_tint_dark(true);
}

fn main() {
    let arg = |i| std::env::args().nth(i);
    let out = arg(1).expect("out dir");
    let layout = arg(2).expect("layout id");
    let name = arg(3).expect("theme");
    let extra = arg(4).unwrap_or_default();
    let ui = WidgetWindow::new().unwrap();
    let (w, h) = layouts::window_size(&layout);
    ui.set_layout(layouts::find(&layout).into());
    ui.set_base_width(w as f32);
    ui.set_base_height(h as f32);
    let cover = cover_buffer();
    let now = ui.global::<Now>();
    let long = extra == "long";
    now.set_title(if long { "Neon Tide (Extended Midnight Version) - Remastered 2026" } else { "Neon Tide" }.into());
    now.set_artist(if long { "Lumen Park, The Quiet Orchestra & Friends" } else { "Lumen Park" }.into());
    now.set_position_text("1:47".into());
    now.set_duration_text("3:52".into());
    now.set_progress(0.46);
    now.set_cover(Image::from_rgba8(cover.clone()));
    now.set_has_cover(true);
    now.set_has_track(extra != "empty");
    now.set_playing(extra == "playing");
    // Waveform at the design's static bar heights (presets.md, Égaliseur).
    let wave = |v: &[f32]| ModelRc::new(VecModel::from(v.to_vec()));
    now.set_wave4(wave(&[0.5, 1.0, 0.64, 0.86]));
    now.set_wave9(wave(&[0.4, 0.9, 0.6, 0.8, 0.35, 1.0, 0.55, 0.75, 0.45]));
    now.set_wave3(wave(&[0.5, 1.0, 0.67]));
    now.set_album("Afterglow".into());
    now.set_track_text("07 / 12".into());
    now.set_tonearm(layouts::tonearm_angle(0.46));
    now.set_level_l(0.5); // needles upright, as in the reference PNG
    now.set_level_r(0.5);
    // Hardware presets: `<aluminium|graphite>` as the theme, `magic` tints the paper.
    t_hw(&ui, &name);
    let look = ui.global::<Look>();
    if ["canvas", "vinyl", "none"].contains(&extra.as_str()) {
        look.set_cover_shape(extra.as_str().into());
    }
    look.set_glow(extra == "glow");
    look.set_blur(extra == "blur");
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_raw(cover.width(), cover.height(), cover.as_bytes().to_vec())
        .unwrap()
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    if let Some(b) = discify::cover_fx::blurred(png.get_ref()) {
        look.set_blurred(Image::from_rgba8(b));
        look.set_has_blurred(true);
    }
    let t = ui.global::<Theme>();
    t.set_opacity(1.0);
    t.set_light(name == "clair");
    t.set_dynamic_bg(name == "magic");
    t.set_palette_bg(Color::from_rgb_u8(0x2a, 0x1e, 0x45));
    t.set_accent(if name == "magic" { Color::from_rgb_u8(0xff, 0xb8, 0x6b) } else { Color::from_rgb_u8(0xe2, 0xa3, 0x55) });
    ui.show().unwrap();
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(600), move || {
        let ui = weak.unwrap();
        let snap = ui.window().take_snapshot().unwrap();
        let suffix = if extra.is_empty() { String::new() } else { format!("-{extra}") };
        let path = format!("{out}/mine-{layout}-{name}{suffix}.png");
        image::save_buffer(path, snap.as_bytes(), snap.width(), snap.height(), image::ExtendedColorType::Rgba8).unwrap();
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
}
