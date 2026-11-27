// SPDX-License-Identifier: GPL-3.0-only
//! Renders a settings section with the design demo data and compares it to
//! docs/design/reference/settings/<section>.png (mean absolute difference per
//! channel, 0-255, over opaque reference pixels):
//! `SLINT_SCALE_FACTOR=2 cargo run --example settings_shot -- <out> <apparence|funky|comportement|sources|system> [bottom|hardware]`
//! `bottom` scrolls to the end and compares the content column with the
//! matching rows of `<section>-complet.png`.
use discify::ui::{Prefs, SettingsWindow, SourceRow};
use slint::platform::WindowEvent;
use slint::{Color, ComponentHandle, Image, LogicalPosition, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};

const REF: &str = "docs/design/reference/settings";

/// The design's demo cover (same as design_shot.rs).
fn cover() -> Image {
    let n = 128u32;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(n, n);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    for (i, px) in buf.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % n) as f32 / n as f32, (i as u32 / n) as f32 / n as f32);
        let t = ((x * 0.643 + y * 0.766) / 1.41).clamp(0.0, 1.0);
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
    Image::from_rgba8(buf)
}

/// Demo state of the reference HTML.
fn demo(ui: &SettingsWindow) {
    let p = ui.global::<Prefs>();
    p.set_layout("compact".into());
    p.set_cover_shape("square".into());
    p.set_glow(true);
    p.set_blur(false);
    p.set_magic(true);
    p.set_dynamic_bg(false);
    p.set_theme("dark".into());
    p.set_tint("#e2a355".into());
    p.set_opacity(92.0);
    p.set_funky(true);
    p.set_funky_source("cover".into());
    p.set_funky_color("#e2a355".into());
    p.set_funky_color_value(Color::from_rgb_u8(0xe2, 0xa3, 0x55));
    p.set_intensity(100.0);
    p.set_speed(100.0);
    p.set_beat(true);
    p.set_force(150.0);
    p.set_lock(false);
    p.set_click_through(false);
    p.set_resizable(true);
    p.set_hide_on_pause(true);
    p.set_delay(30.0);
    p.set_autostart(true);
    p.set_version(discify::update::VERSION.into());
    p.set_update_status(discify::update::status_text(&discify::update::Status::Idle).into());
    let row = |name: &str, status: &str, playing| SourceRow {
        name: name.into(),
        letter: name[..1].into(),
        enabled: true,
        status: status.into(),
        playing,
    };
    p.set_sources(ModelRc::new(VecModel::from(vec![
        row("Spotify", "Playing", true),
        row("Deezer", "Idle", false),
        row("Apple Music", "Not detected", false),
        row("YouTube Music", "Idle", false),
    ])));
    p.set_has_track(true);
    p.set_now_title("Neon Tide".into());
    p.set_now_source("Spotify".into());
    p.set_now_cover(cover());
    p.set_has_cover(true);
}

fn main() {
    let arg = |i| std::env::args().nth(i);
    let out = arg(1).expect("out dir");
    let section = arg(2).expect("section");
    let bottom = arg(3).as_deref() == Some("bottom");
    let index = ["apparence", "funky", "comportement", "sources", "system"].iter().position(|s| *s == section).expect("section");
    let ui = SettingsWindow::new().unwrap();
    demo(&ui);
    // `hardware`: a hardware preset is selected, so the FINITION row shows.
    let hardware = arg(3).as_deref() == Some("hardware");
    if hardware {
        ui.global::<Prefs>().set_layout("turntable".into());
        ui.global::<Prefs>().set_finish("graphite".into());
    }
    ui.set_section(index as i32);
    ui.show().unwrap();
    if bottom {
        let w = ui.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(450.0, 300.0) });
        w.dispatch_event(WindowEvent::PointerScrolled { position: LogicalPosition::new(450.0, 300.0), delta_x: 0.0, delta_y: -5000.0 });
    }
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(800), move || {
        let ui = weak.unwrap();
        let snap = ui.window().take_snapshot().unwrap();
        let suffix = if bottom { "-bottom" } else if hardware { "-hardware" } else { "" };
        let path = format!("{out}/mine-settings-{section}{suffix}.png");
        let mine = image::RgbaImage::from_raw(snap.width(), snap.height(), snap.as_bytes().to_vec()).unwrap();
        mine.save(&path).unwrap();
        let reference = if bottom { format!("{REF}/{section}-complet.png") } else { format!("{REF}/{section}.png") };
        // No reference for sections added after the design (System).
        let Ok(reference) = image::open(&reference).map(|r| r.to_rgba8()) else {
            println!("{path}: no reference");
            return slint::quit_event_loop().unwrap();
        };
        // `bottom`: compare the content column (x >= 400) with the end of the full section.
        let (x0, dy) = if bottom { (400, reference.height() as i64 - mine.height() as i64) } else { (0, 0) };
        let (mut sum, mut n) = (0u64, 0u64);
        for y in 0..mine.height().min(reference.height()) {
            for x in x0..mine.width().min(reference.width()) {
                let r = reference.get_pixel(x, (y as i64 + dy) as u32);
                if r[3] < 255 {
                    continue; // rounded corners of the reference
                }
                let m = mine.get_pixel(x, y);
                sum += (0..3).map(|k| (r[k] as i64 - m[k] as i64).unsigned_abs()).sum::<u64>();
                n += 3;
            }
        }
        println!("{path}: {}x{} vs ref {}x{}, mean abs diff {:.2}", mine.width(), mine.height(), reference.width(), reference.height(), sum as f64 / n as f64);
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
}
