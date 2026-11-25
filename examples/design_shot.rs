//! Renders Compact with the design demo data (docs/design/README.md) to
//! `<out>/mine-<sombre|clair|magic>.png`, for side-by-side checks against
//! docs/design/reference/presets/compact-*.png:
//! `SLINT_SCALE_FACTOR=2 cargo run --example design_shot -- <out> sombre [empty]`
use discify::ui::{Theme, WidgetWindow};
use slint::{Color, ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer};

fn cover() -> Image {
    let n = 164u32;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % n) as f32 / n as f32, (i as u32 / n) as f32 / n as f32);
        let t = ((x * 0.643 + y * 0.766) / 1.41).clamp(0.0, 1.0); // ~140deg
        let mut c = [lerp(59., 18., t), lerp(36., 53., t), lerp(112., 91., t)];
        for (cx, cy, r, col) in [(0.28, 0.30, 0.46, [255., 184., 107.]), (0.78, 0.72, 0.56, [224., 69., 123.])] {
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / r;
            let a = (1.0 - d).clamp(0.0, 1.0);
            for k in 0..3 { c[k] = lerp(c[k], col[k], a); }
        }
        *px = Rgba8Pixel { r: c[0] as u8, g: c[1] as u8, b: c[2] as u8, a: 255 };
    }
    Image::from_rgba8(buf)
}

fn main() {
    let out = std::env::args().nth(1).expect("out dir");
    let name = std::env::args().nth(2).expect("theme");
    let ui = WidgetWindow::new().unwrap();
    ui.set_title_text("Neon Tide".into());
    ui.set_artist("Lumen Park".into());
    ui.set_position_text("1:47".into());
    ui.set_duration_text("3:52".into());
    ui.set_progress(0.46);
    ui.set_cover(cover());
    ui.set_has_cover(true);
    ui.set_has_track(std::env::args().nth(3).as_deref() != Some("empty"));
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
        image::save_buffer(format!("{out}/mine-{name}{}.png", std::env::args().nth(3).map_or(String::new(), |a| format!("-{a}"))), snap.as_bytes(), snap.width(), snap.height(), image::ExtendedColorType::Rgba8).unwrap();
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
}
