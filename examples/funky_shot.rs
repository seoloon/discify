// SPDX-License-Identifier: GPL-3.0-only
//! Renders the Funky overlay at 1600x900 over the references' dark backdrop
//! to `<out>/mine-funky-<state>.png`, for side-by-side checks against
//! docs/design/reference/funky/*.png, and times repeated full repaints:
//! `cargo run --release --example funky_shot -- <out> <temps|accent|repos|led|lasers|tempo>`
//! (the repaint time includes the snapshot copy; live CPU is measured on the app).
//! The window is placed off-screen; nothing flashes on the desktop.
use discify::funky::{self, Tuning};
use discify::ui::{FunkyWindow, Shape};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, ModelRc, VecModel};

fn main() {
    let arg = |i| std::env::args().nth(i);
    let out = arg(1).expect("out dir");
    let state = arg(2).expect("state");
    let (w, h) = (1600.0f32, 900.0f32);
    // Overlay attributes: no taskbar button, not activated.
    discify::widget_window::select_backend().unwrap();
    let ui = discify::widget_window::while_creating_overlay(|| {
        let ui = FunkyWindow::new().unwrap();
        let _ = ui.window();
        ui
    });
    ui.window().set_position(LogicalPosition::new(-30000.0, -30000.0));
    ui.window().set_size(LogicalSize::new(w, h));
    let t = Tuning { intensity: 1.0, speed: 1.0, emphasis: Some(1.5) };
    let (p, led) = match state.as_str() {
        "accent" => funky::peak(true, t),
        "repos" => (funky::REST, 1.0),
        _ => funky::peak(false, t),
    };
    ui.set_halo_pieces(ModelRc::new(VecModel::from(funky::halo_pieces(w, h))));
    ui.set_corner_turns(ModelRc::new(VecModel::from(funky::corner_turns(w, h).to_vec())));
    ui.set_ring(p.ring);
    ui.set_bright(p.bright);
    ui.set_halo(p.halo);
    ui.set_profile(ModelRc::new(VecModel::from(funky::halo_stops(1.0).to_vec())));
    let leds = funky::led_segments(w, h);
    let head = 0.3;
    let levels: Vec<f32> = (0..leds.len()).map(|i| funky::led_level(head - i as f32 / 148.0)).collect();
    ui.set_leds(ModelRc::new(VecModel::from(leds)));
    ui.set_led_levels(ModelRc::new(VecModel::from(levels)));
    ui.set_led_style(state == "led");
    ui.set_led_bright(led);
    if state == "lasers" {
        ui.set_lasers(true);
        ui.set_ring(0.75);
        ui.set_bright(1.0);
        ui.set_halo(0.0);
        let cones: Vec<Shape> = [0.24, 0.5, 0.76].iter().map(|x| funky::cone(w * x, 0.0)).collect();
        ui.set_cones(ModelRc::new(VecModel::from(cones)));
        let (left, right) = ([-18.0, -30.0, -42.0, -54.0], [-162.0, -150.0, -138.0, -126.0]);
        let fans: Vec<Shape> = [1500.0, 1500.0, 930.0, 930.0]
            .iter()
            .enumerate()
            .map(|(i, &len)| if i % 2 == 0 { funky::fan(14.0, h - 14.0, left, 0.0, len) } else { funky::fan(w - 14.0, h - 14.0, right, 0.0, len) })
            .collect();
        ui.set_fans(ModelRc::new(VecModel::from(fans)));
    }
    ui.set_tempo(state == "tempo" || state == "accent");
    ui.set_bpm_text("124 BPM".into());
    ui.set_beat(if state == "accent" { 4 } else { 1 });
    ui.show().unwrap();
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
        let ui = weak.unwrap();
        // Full repaints: each snapshot renders the whole window.
        let start = std::time::Instant::now();
        let n = 20;
        for i in 0..n {
            ui.set_rotation(i as f32 * 3.0);
            let _ = ui.window().take_snapshot().unwrap();
        }
        let per = start.elapsed() / n;
        ui.set_rotation(0.0);
        let snap = ui.window().take_snapshot().unwrap();
        let mut img = image::RgbaImage::new(snap.width(), snap.height());
        for (o, s) in img.pixels_mut().zip(snap.as_slice()) {
            // Premultiplied? take_snapshot returns straight RGBA; composite over #0C0B12.
            let a = f32::from(s.a) / 255.0;
            let over = |c: u8, bg: f32| (f32::from(c) * a + bg * (1.0 - a)).round() as u8;
            *o = image::Rgba([over(s.r, 12.0), over(s.g, 11.0), over(s.b, 18.0), 255]);
        }
        let path = format!("{out}/mine-funky-{state}.png");
        img.save(&path).unwrap();
        println!("{path}: {}x{}, full repaint {:?}", snap.width(), snap.height(), per);
        slint::quit_event_loop().unwrap();
    });
    slint::run_event_loop_until_quit().unwrap();
}
