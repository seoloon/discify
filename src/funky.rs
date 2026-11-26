//! Funky Mode (docs/design/funky.md): one transparent, click-through,
//! always-on-top overlay per monitor, all driven by one clock so every screen
//! shows the same phase. Port of legacy `src/funky/App.svelte` (behaviour)
//! onto the design's edge ring.
//!
//! The overlays exist only while Funky Mode is on (`sync`). While paused they
//! fade out and the frame timer stops, so they cost no CPU.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::winit_030::WinitWindowAccessor;
use slint::{Color, ComponentHandle, Model, ModelRc, PhysicalPosition, PhysicalSize, Timer, TimerMode, VecModel};

use crate::settings;
use crate::ui::{FunkyWindow, HaloPiece, LedSeg, Shape};
use crate::{app, widget_window, win32};

/// ~30 fps: the slowest motion (gradient turn, LED chase) needs no more, and
/// every frame repaints a whole screen on the software renderer.
const FRAME: Duration = Duration::from_millis(33);
/// Fade in/out on play, pause and track change.
const FADE: Duration = Duration::from_millis(400);
/// How often monitors and the Windows animation setting are re-read.
const POLL: Duration = Duration::from_secs(2);
/// Design colours (funky.md), used without a cover palette.
const DESIGN: [[u8; 3]; 3] = [[0xFF, 0xB8, 0x6B], [0xE0, 0x45, 0x7B], [0x8B, 0x5C, 0xF6]];
const WARM_WHITE: [u8; 3] = [0xFF, 0xF1, 0xDD];
const LEDS: usize = 148;

/// The tempo the overlay follows, in BPM.
/// Task 8 replaces this with the real BPM from the audio capture when known.
fn tempo(track_key: Option<&str>) -> f32 {
    pseudo_bpm(track_key.unwrap_or("idle"))
}

// ---- Pure beat maths (unit-tested below) ----

/// Legacy `pseudoBpmFor`: a stable 96–144 BPM per track, from a JS-style
/// 31-hash over UTF-16 code units.
pub fn pseudo_bpm(seed: &str) -> f32 {
    let hash = seed.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)));
    (96 + i64::from(hash).abs() % 49) as f32
}

/// CSS `cubic-bezier(x1, 0|y1, x2, y2)` evaluated at `x` (0..1).
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let bez = |a: f32, b: f32, t: f32| 3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + t.powi(3);
    // Bisection on the monotonic x(t): 20 steps is far below a pixel.
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if bez(x1, x2, mid) < x { lo = mid } else { hi = mid }
    }
    bez(y1, y2, (lo + hi) / 2.0)
}

/// CSS `ease-out`.
pub fn ease_out(x: f32) -> f32 {
    cubic_bezier(0.0, 0.0, 0.58, 1.0, x)
}

/// CSS `ease-in-out`.
pub fn ease_in_out(x: f32) -> f32 {
    cubic_bezier(0.42, 0.0, 0.58, 1.0, x)
}

/// Slider values as the overlay uses them, clamped to the settings ranges
/// (a hand-edited settings file is not trusted).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub intensity: f32,
    pub speed: f32,
    /// `None` while « Accent sur le 4e temps » is off: beat 4 = beats 1–3.
    pub emphasis: Option<f32>,
}

impl Tuning {
    pub fn new(intensity: f32, speed: f32, emphasis: f32, emphasis_enabled: bool) -> Self {
        use crate::settings::{FUNKY_BEAT_EMPHASIS_RANGE as E, FUNKY_INTENSITY_RANGE as I, FUNKY_SPEED_RANGE as S};
        let clamp = |v: f32, (lo, hi): (f32, f32), default: f32| if v.is_finite() { v.clamp(lo, hi) } else { default };
        Self {
            intensity: clamp(intensity, I, 1.0),
            speed: clamp(speed, S, 1.0),
            emphasis: emphasis_enabled.then(|| clamp(emphasis, E, 1.6)),
        }
    }
}

/// Bars elapsed at track position `position_secs` (one bar = 4 beats).
pub fn bars_at(position_secs: f64, bpm: f32, speed: f32) -> f64 {
    position_secs * f64::from(bpm) * f64::from(speed) / 240.0
}

/// 1..=4, the beat of the bar `bars` falls in.
pub fn beat_in_bar(bars: f64) -> u8 {
    ((bars.rem_euclid(1.0) * 4.0) as u8).min(3) + 1
}

/// One frame of the edge-ring pulse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pulse {
    /// Ring (and core line) opacity.
    pub ring: f32,
    /// Ring `brightness()` factor.
    pub bright: f32,
    /// Halo opacity.
    pub halo: f32,
    /// How far the colours lean to warm white `#FFF1DD` (beat 4 only).
    pub warm: f32,
}

/// Ring keyframes, 8 steps per bar (funky.md table); index 6 is beat 4.
const RING: [f32; 8] = [0.95, 0.5, 0.95, 0.5, 0.95, 0.5, 1.0, 0.5];
const BRIGHT: [f32; 8] = [1.2, 1.0, 1.2, 1.0, 1.2, 1.0, 1.75, 1.0];
const HALO: [f32; 8] = [0.5, 0.12, 0.5, 0.12, 0.5, 0.12, 1.0, 0.12];
/// LED crown `brightness()` keyframes (led.html `fk-beat`).
const LED_BRIGHT: [f32; 8] = [1.35, 1.0, 1.35, 1.0, 1.35, 1.0, 2.3, 1.0];
/// Warm-white pull at the beat-4 peak, at the design's emphasis.
const WARM: f32 = 0.3;

/// The design's beat-4 values are drawn at « Force » 150 %; 100 % makes
/// beat 4 identical to beats 1–3 (legacy: emphasis 1x = no accent), and
/// higher values push it further.
fn accent(table: &[f32; 8], emphasis: Option<f32>) -> f32 {
    let k = emphasis.map_or(0.0, |e| (e - 1.0) / 0.5);
    table[0] + (table[6] - table[0]) * k
}

/// Whether global beat `beat` (0-based) gets its impact when only one beat
/// in `every` may (see `strobe_every`): with 2, beats 2 and 4, so beat 4
/// always does.
fn impact(beat: i64, every: u64) -> bool {
    (beat + 1).rem_euclid(every.max(1) as i64) == 0
}

/// Keyframe value of `table` (beat 4 replaced by `beat4`) at `bars`,
/// eased out after each step like the CSS animation. A beat without its
/// impact (`impact`) stays at the low value, so no jump happens on it.
fn keyframes(table: &[f32; 8], beat4: f32, bars: f64, every: u64) -> f32 {
    let at = |s: i64| {
        let i = s.rem_euclid(8) as usize;
        if i % 2 == 0 && !impact(s.div_euclid(2), every) {
            table[i + 1]
        } else if i == 6 {
            beat4
        } else {
            table[i]
        }
    };
    let pos = bars * 8.0;
    let step = pos.floor();
    let (a, b) = (at(step as i64), at(step as i64 + 1));
    a + (b - a) * ease_out((pos - step) as f32)
}

/// Brightness scaled by intensity around 1 (the « luminosité max »).
fn scaled_bright(b: f32, intensity: f32) -> f32 {
    1.0 + (b - 1.0) * intensity
}

/// The breathing ring at `bars` (funky.md « Pulsation »), impacts on one
/// beat in `every` (1 up to 3 beats/s).
pub fn pulse(bars: f64, t: Tuning, every: u64) -> Pulse {
    let warm4 = t.emphasis.map_or(0.0, |e| (WARM * (e - 1.0) / 0.5).clamp(0.0, 0.6));
    Pulse {
        ring: keyframes(&RING, accent(&RING, t.emphasis).min(1.0), bars, every),
        bright: scaled_bright(keyframes(&BRIGHT, accent(&BRIGHT, t.emphasis), bars, every), t.intensity),
        halo: keyframes(&HALO, accent(&HALO, t.emphasis).min(1.0), bars, every),
        warm: keyframes(&[0.0; 8], warm4, bars, every),
    }
}

/// LED crown brightness at `bars` (×1.35 on beats, ×2.3 on beat 4).
pub fn led_bright(bars: f64, t: Tuning, every: u64) -> f32 {
    scaled_bright(keyframes(&LED_BRIGHT, accent(&LED_BRIGHT, t.emphasis), bars, every), t.intensity)
}

/// WCAG 2.3.1: at most 3 flashes in any second.
pub const MAX_FLASHES_PER_SEC: f64 = 3.0;

/// Flash one beat in this many so the strobe stays under the cap (funky.md:
/// « au-delà, ne flasher qu'un temps sur deux »; more if the tempo needs it).
pub fn strobe_every(beats_per_sec: f64) -> u64 {
    (beats_per_sec / MAX_FLASHES_PER_SEC).ceil().max(1.0) as u64
}

/// Strobe at `bars`: the beat's peak for the first 1/8 bar of each flashed
/// beat, black otherwise; never anything in between.
pub fn strobe(bars: f64, every: u64, t: Tuning) -> Pulse {
    let beats = bars * 4.0;
    let n = beats.floor();
    let flashed = impact(n as i64, every);
    if !flashed || beats - n >= 0.5 {
        return Pulse { ring: 0.0, bright: 1.0, halo: 0.0, warm: 0.0 };
    }
    // The keyframe value at the impact itself.
    pulse(n / 4.0, t, 1)
}

/// Hard safety net for the strobe cap: a flash may only start 1/3 s after the
/// previous one started, whatever the tempo, speed or phase jumps do.
#[derive(Default)]
pub struct FlashCap {
    last_onset: Option<f64>,
    wanted: bool,
    lit: bool,
}

impl FlashCap {
    /// `now` in seconds; `wanted` = the strobe asks for light this frame.
    /// Returns whether to light it.
    pub fn gate(&mut self, now: f64, wanted: bool) -> bool {
        if wanted && !self.wanted {
            self.lit = self.last_onset.is_none_or(|t| now - t >= 1.0 / MAX_FLASHES_PER_SEC);
            if self.lit {
                self.last_onset = Some(now);
            }
        }
        self.wanted = wanted;
        self.lit &= wanted;
        self.lit
    }
}


/// One frame of drive: every time- and tempo-dependent value the overlays
/// show. THE SEAM for an audio-driven Funky Mode: today `drive()` derives it
/// from the pseudo-BPM clock; another source producing a `Drive` per frame
/// replaces it without touching the rendering (`Run::render`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drive {
    /// Ring and halo levels plus the beat impact (brightness, warm white).
    pub pulse: Pulse,
    /// LED crown brightness.
    pub led_bright: f32,
    /// False while the strobe is dark (also blanks the LED chase).
    pub lit: bool,
    /// Motion phase in bars (gradient turn, LED chase, laser swing);
    /// `None` = hold still (Windows animations off).
    pub motion: Option<f64>,
    /// Beat of the bar for the tempo dots (1..=4), 0 = none.
    pub beat: u8,
    /// Colour step: « Aléatoire » re-rolls when it changes, i.e. on impact
    /// beats only (at most 3/s); frozen while still.
    pub beats: i64,
    /// Tempo shown by the indicator (BPM x speed).
    pub bpm: f32,
}

/// The drive at `bars` of a `bpm` clock (`secs` = steady time for the
/// breathing and the flash cap). Windows animations off: 6 s breathing, no
/// flash, no motion (funky.md).
#[allow(clippy::too_many_arguments)]
pub fn drive(bars: f64, secs: f64, bpm: f32, t: Tuning, strobing: bool, reduced: bool, playing: bool, cap: &mut FlashCap) -> Drive {
    let shown_bpm = bpm * t.speed;
    if reduced {
        // Still: no impact, no colour change (`beats` frozen).
        let b = breathe(secs);
        let pulse = Pulse { ring: b, bright: 1.0, halo: b, warm: 0.0 };
        return Drive { pulse, led_bright: 1.0, lit: true, motion: None, beat: 0, beats: 0, bpm: shown_bpm };
    }
    // Every luminance or hue jump (pulse impact, strobe flash, « Aléatoire »
    // colour change) happens on one beat in `every`: at most 3 per second.
    let every = strobe_every(f64::from(shown_bpm) / 60.0);
    let n = (bars * 4.0).floor() as i64;
    let (pulse, lit) = if strobing {
        let s = strobe(bars, every, t);
        let lit = cap.gate(secs, s.ring > 0.0);
        (if lit { s } else { Pulse { ring: 0.0, bright: 1.0, halo: 0.0, warm: 0.0 } }, lit)
    } else {
        (pulse(bars, t, every), true)
    };
    let beat = if playing { beat_in_bar(bars) } else { 0 };
    // Steps on each impact beat only (n + 1 a multiple of `every`).
    let beats = (n + 1).div_euclid(every as i64);
    Drive { pulse, led_bright: led_bright(bars, t, every), lit, motion: Some(bars), beat, beats, bpm: shown_bpm }
}

/// Windows animations off: slow 6 s breathing, 0.6 → 0.9 → 0.6 (neon.html
/// `fk-breathe`), for ring and halo alike.
pub fn breathe(secs: f64) -> f32 {
    let u = secs.rem_euclid(6.0) / 3.0; // 0..2
    let e = if u < 1.0 { ease_in_out(u as f32) } else { 1.0 - ease_in_out((u - 1.0) as f32) };
    0.6 + 0.3 * e
}

/// Rotation of the ring's gradient: one turn per 4 bars, in degrees.
pub fn rotation(bars: f64) -> f32 {
    ((bars / 4.0).rem_euclid(1.0) * 360.0) as f32
}

/// LED chase: opacity of a segment `behind` turns behind the head (0 = the
/// lit segment); led.html `fk-led`: 1 → 0.75 at 6 % → 0.22 from 24 %.
pub fn led_level(behind: f32) -> f32 {
    let p = behind.rem_euclid(1.0);
    if p < 0.06 {
        1.0 - 0.25 * p / 0.06
    } else if p < 0.24 {
        0.75 - 0.53 * (p - 0.06) / 0.18
    } else {
        0.22
    }
}

/// Head of the LED chase, in turns: clockwise, one tour per 2 bars.
pub fn led_head(bars: f64) -> f32 {
    (bars / 2.0).rem_euclid(1.0) as f32
}

/// `-amp..amp` degrees, eased in-out, one way per `bars_per_way` bars,
/// alternating (CSS `ease-in-out infinite alternate`, started at `-amp`).
pub fn swing(bars: f64, bars_per_way: f64, amp: f32) -> f32 {
    let u = bars / bars_per_way;
    let f = u.rem_euclid(1.0) as f32;
    let way = if u.rem_euclid(2.0) < 1.0 { f } else { 1.0 - f };
    -amp + 2.0 * amp * ease_in_out(way)
}

/// Legacy `lighten`: mix each channel toward white by `amount`.
pub fn lighten([r, g, b]: [u8; 3], amount: f32) -> [u8; 3] {
    [r, g, b].map(|c| (f32::from(c) + (255.0 - f32::from(c)) * amount).round() as u8)
}

/// Legacy `randomHue`: `hsl(h, 90%, 60%)`.
pub fn hue_color(hue: f32) -> [u8; 3] {
    let (s, l) = (0.9f32, 0.6f32);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h = hue.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r, g, b].map(|v| ((v + m) * 255.0).round() as u8)
}

/// `a` moved toward `b` by `k` (0..1).
fn mix(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * k).round() as u8)
}

// ---- Geometry, in logical px of one monitor (unit-tested below) ----

/// Conic position of (x, y) seen from the centre of a `w` x `h` screen, in
/// turns: 0 = north, clockwise (CSS / Slint conic gradients).
fn turn_at(x: f32, y: f32, w: f32, h: f32) -> f32 {
    ((x - w / 2.0).atan2(h / 2.0 - y) / std::f32::consts::TAU).rem_euclid(1.0)
}

/// Depth of the halo strips (px from the edge); the blurred band is under
/// 0.5 % there.
pub const HALO_DEPTH: f32 = 96.0;

/// Standard normal CDF (Abramowitz–Stegun 7.1.26, error < 1.5e-7).
fn phi(x: f32) -> f32 {
    let z = x.abs() / std::f32::consts::SQRT_2;
    let k = 1.0 / (1.0 + 0.327_591_1 * z);
    let poly = k * (0.254_829_6 + k * (-0.284_496_7 + k * (1.421_413_8 + k * (-1.453_152 + k * 1.061_405_4))));
    let erf = 1.0 - poly * (-z * z).exp();
    0.5 * (1.0 + erf.copysign(x))
}

/// neon.html halo: the ring copied as a band 4..4+12 px from the edge
/// (wider with intensity, funky.md « 12 → 48 px »), blurred by 26 px,
/// sampled at each pixel from the edge. Corners aside, that is its exact profile.
pub fn halo_profile(intensity: f32) -> [f32; HALO_DEPTH as usize] {
    let outer = 4.0 + 12.0 * intensity;
    std::array::from_fn(|i| {
        let d = i as f32 + 0.5;
        phi((outer - d) / 26.0) - phi((4.0 - d) / 26.0)
    })
}

/// Gradient stops of the halo strips, px from the edge (funky.slint).
const HALO_STOPS: [usize; 9] = [0, 6, 12, 18, 26, 36, 48, 62, 78];

/// `halo_profile` at `HALO_STOPS`, the values the strips' gradients take.
pub fn halo_stops(intensity: f32) -> [f32; 9] {
    let p = halo_profile(intensity);
    HALO_STOPS.map(|d| p[d])
}

/// The halo strips along each edge (0 top, 1 right, 2 bottom, 3 left), at
/// most 40 px long so each takes the gradient colour of its place in steps
/// under one colour level.
pub fn halo_pieces(w: f32, h: f32) -> Vec<HaloPiece> {
    let mut out = Vec::new();
    let d = HALO_DEPTH;
    for edge in 0..4 {
        let len = if edge % 2 == 0 { w } else { h };
        let n = (len / 40.0).ceil().max(1.0) as usize;
        for i in 0..n {
            let (a, b) = (len * i as f32 / n as f32, len * (i + 1) as f32 / n as f32);
            let m = (a + b) / 2.0;
            let (x, y, pw, ph, mx, my) = match edge {
                0 => (a, 0.0, b - a, d, m, 20.0),
                1 => (w - d, a, d, b - a, w - 20.0, m),
                2 => (a, h - d, b - a, d, m, h - 20.0),
                _ => (0.0, a, d, b - a, 20.0, m),
            };
            out.push(HaloPiece { x, y, w: pw, h: ph, edge, turn: turn_at(mx, my, w, h) });
        }
    }
    out
}

/// Conic positions of the middle of the 4 corner arcs (tl, tr, br, bl).
pub fn corner_turns(w: f32, h: f32) -> [f32; 4] {
    let m = 30.0 - 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    [(m, m), (w - m, m), (w - m, h - m), (m, h - m)].map(|(x, y)| turn_at(x, y, w, h))
}

/// led.html: 148 segments 22 x 5 at 10 px from the edges, 48 along the top
/// and bottom and 26 down each side, corners of 26 px left empty, numbered
/// clockwise from the top-left; `t` = index / 148 on any screen size.
pub fn led_segments(w: f32, h: f32) -> Vec<LedSeg> {
    let (along, across) = (22.0, 5.0);
    let (ph, pv) = ((w - 52.0) / 48.0, (h - 52.0) / 26.0);
    let mut out = Vec::with_capacity(LEDS);
    let mut push = |x: f32, y: f32, horizontal: bool| {
        let t = out.len() as f32 / LEDS as f32;
        let (sw, sh) = if horizontal { (along, across) } else { (across, along) };
        out.push(LedSeg { x, y, w: sw, h: sh, t, index: out.len() as i32 });
    };
    for i in 0..48 {
        push(26.0 + (ph - along) / 2.0 + i as f32 * ph, 10.0, true);
    }
    for i in 0..26 {
        push(w - 15.0, 26.0 + (pv - along) / 2.0 + i as f32 * pv, false);
    }
    for i in 0..48 {
        push(w - 26.0 - (ph - along) / 2.0 - along - i as f32 * ph, h - 15.0, true);
    }
    for i in 0..26 {
        push(10.0, h - 26.0 - (pv - along) / 2.0 - along - i as f32 * pv, false);
    }
    out
}

/// `points` as a path in their own bounding box (grown by `pad` for strokes);
/// `close` joins each group of `group` points into a polygon, otherwise
/// each group is a polyline.
fn shape(points: &[(f32, f32)], group: usize, close: bool, pad: f32) -> Shape {
    let x0 = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min) - pad;
    let y0 = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min) - pad;
    let x1 = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max) + pad;
    let y1 = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max) + pad;
    let mut commands = String::new();
    for g in points.chunks(group) {
        for (i, (x, y)) in g.iter().enumerate() {
            commands += &format!("{} {:.1} {:.1} ", if i == 0 { 'M' } else { 'L' }, x - x0, y - y0);
        }
        if close {
            commands += "Z ";
        }
    }
    Shape { x: x0, y: y0, w: x1 - x0, h: y1 - y0, commands: commands.into() }
}

/// `(x, y)` rotated clockwise (screen axes, y down) by `deg` around the origin.
fn rotate((x, y): (f32, f32), deg: f32) -> (f32, f32) {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}

/// lasers.html projector: a cone hanging from (`x`, -10), 31 px wide at the
/// top (47–53 %), 520 px at the bottom, 860 px high, swung `deg`.
pub fn cone(x: f32, deg: f32) -> Shape {
    let corners = [(-15.6, 0.0), (15.6, 0.0), (260.0, 860.0), (-260.0, 860.0)];
    let pts: Vec<(f32, f32)> = corners.iter().map(|&p| rotate(p, deg)).map(|(px, py)| (px + x, py - 10.0)).collect();
    shape(&pts, 4, true, 0.0)
}

/// lasers.html fan: 4 beams from (`x`, `y`) at the given angles (degrees,
/// clockwise from +x) plus `swing`, `len` px long: 1500 for the glows, 930
/// (62 %) for the cores, whose gradient is transparent beyond.
pub fn fan(x: f32, y: f32, angles: [f32; 4], swing: f32, len: f32) -> Shape {
    let pts: Vec<(f32, f32)> = angles
        .iter()
        .flat_map(|a| {
            let (dx, dy) = rotate((len, 0.0), a + swing);
            [(x, y), (x + dx, y + dy)]
        })
        .collect();
    shape(&pts, 2, false, 6.0)
}


/// How deep the edge-strip windows reach (logical px): the halo (96), the
/// LED glows and the tempo pill (26..58) all fit.
const STRIP: f32 = 100.0;
const _: () = assert!(STRIP >= HALO_DEPTH && STRIP >= 58.0, "halo and tempo pill fit in a strip");

/// The windows covering a `w` x `h` monitor, as logical rects on it: 4 edge
/// strips, or the whole screen when the lasers are on. Only these pixels
/// are repainted and presented each frame.
pub fn window_rects(w: f32, h: f32, full: bool) -> Vec<(f32, f32, f32, f32)> {
    if full {
        return vec![(0.0, 0.0, w, h)];
    }
    let t = STRIP.min(w / 2.0).min(h / 2.0);
    vec![(0.0, 0.0, w, t), (0.0, h - t, w, t), (0.0, t, t, h - 2.0 * t), (w - t, t, t, h - 2.0 * t)]
}
const LEFT_BEAMS: [f32; 4] = [-18.0, -30.0, -42.0, -54.0];
const RIGHT_BEAMS: [f32; 4] = [-162.0, -150.0, -138.0, -126.0];

// ---- Overlay windows ----

#[derive(Clone, Copy, PartialEq, Debug)]
struct Monitor {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    scale: f64,
}

struct Overlay {
    ui: FunkyWindow,
    /// Its monitor's logical size.
    w: f32,
    h: f32,
    cones: Rc<VecModel<Shape>>,
    fans: Rc<VecModel<Shape>>,
}

enum Colours {
    Cover,
    Random,
    Solid([u8; 3]),
}

/// The settings the overlay reads, refreshed by `refresh()`.
struct Config {
    led: bool,
    strobe: bool,
    lasers: bool,
    tempo: bool,
    tuning: Tuning,
    colours: Colours,
}

impl Config {
    fn load() -> Self {
        let a = settings::load().appearance;
        let colours = match a.funky_mode_color_source.as_str() {
            "random" => Colours::Random,
            "solid" => Colours::Solid(rgb(&a.funky_mode_custom_color).unwrap_or(DESIGN[0])),
            _ => Colours::Cover,
        };
        Self {
            led: a.funky_mode_style == "led",
            strobe: a.funky_mode_strobe,
            lasers: a.funky_mode_burn_eyes,
            tempo: a.funky_mode_tempo_indicator,
            tuning: Tuning::new(
                a.funky_mode_intensity,
                a.funky_mode_speed,
                a.funky_mode_beat_emphasis,
                a.funky_mode_beat_emphasis_enabled,
            ),
            colours,
        }
    }
}

fn rgb(hex: &str) -> Option<[u8; 3]> {
    app::hex_to_color(hex).map(|c| [c.red(), c.green(), c.blue()])
}

struct Run {
    overlays: Vec<Overlay>,
    monitors: Vec<Monitor>,
    /// Halo gradient stops, shared by every overlay.
    profile: Rc<VecModel<f32>>,
    /// LED levels, shared by every overlay (same chase everywhere).
    levels: Rc<VecModel<f32>>,
    cfg: Config,
    key: Option<String>,
    playing: bool,
    palette: Option<[[u8; 3]; 3]>,
    bpm: f32,
    /// When, and at which track position (s), the beat clock was last set.
    anchor: (Instant, f64),
    /// Start, from, to.
    fade: (Instant, f32, f32),
    cap: FlashCap,
    epoch: Instant,
    random: [[u8; 3]; 2],
    last_beat: i64,
    seed: u32,
    reduced: bool,
    polled: Instant,
    /// The overlays were built as full windows (lasers) rather than strips.
    full: bool,
}

thread_local! {
    static RUN: RefCell<Option<Run>> = const { RefCell::new(None) };
    static TICKER: Timer = Timer::default();
    /// `--funky-demo`: playing, from this instant.
    static DEMO: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// `discify --funky-demo` (dev/testing): overlays on and "playing" without
/// music, settings untouched.
pub fn demo() {
    DEMO.set(Some(Instant::now()));
    sync(true);
}

/// Create (one per monitor) or destroy the overlays. Called by the one path
/// that turns Funky Mode on/off (`tray::set_funky_mode`) and at startup.
pub fn sync(enabled: bool) {
    if !enabled {
        TICKER.with(Timer::stop);
        if let Some(run) = RUN.with_borrow_mut(Option::take) {
            for o in &run.overlays {
                let _ = o.ui.hide();
            }
        }
        return;
    }
    if RUN.with_borrow(Option::is_some) {
        return refresh();
    }
    let now = Instant::now();
    let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let seed = clock.subsec_nanos() ^ std::process::id();
    RUN.with_borrow_mut(|r| {
        *r = Some(Run {
            overlays: Vec::new(),
            monitors: Vec::new(),
            profile: Rc::new(VecModel::from(halo_stops(1.0).to_vec())),
            levels: Rc::new(VecModel::from(vec![0.22; LEDS])),
            cfg: Config::load(),
            key: None,
            playing: false,
            palette: None,
            bpm: tempo(None),
            anchor: (now, 0.0),
            fade: (now, 0.0, 0.0),
            cap: FlashCap::default(),
            epoch: now,
            random: [DESIGN[0], DESIGN[1]],
            last_beat: i64::MIN,
            seed: seed | 1,
            reduced: !win32::animations_enabled(),
            polled: now,
            full: false,
        })
    });
    rebuild();
    refresh();
}

/// One overlay per connected monitor (again). With no monitor known yet
/// (the widget's native window is not up at startup), retry shortly.
fn rebuild() {
    let monitors: Vec<Monitor> =
        widget_window::monitors().into_iter().map(|(x, y, w, h, scale)| Monitor { x, y, w, h, scale }).collect();
    let Some((profile, levels, full)) =
        RUN.with_borrow(|r| r.as_ref().map(|r| (r.profile.clone(), r.levels.clone(), r.cfg.lasers)))
    else {
        return;
    };
    let old = RUN.with_borrow_mut(|r| r.as_mut().map(|r| std::mem::take(&mut r.overlays)));
    for o in old.iter().flatten() {
        let _ = o.ui.hide();
    }
    drop(old);
    if monitors.is_empty() {
        Timer::single_shot(Duration::from_millis(500), || {
            if RUN.with_borrow(|r| r.as_ref().is_some_and(|r| r.overlays.is_empty())) {
                rebuild();
                refresh();
            }
        });
    }
    let mut overlays = Vec::new();
    for m in &monitors {
        let scale = m.scale.max(0.5) as f32;
        let (w, h) = (m.w as f32 / scale, m.h as f32 / scale);
        let halo = halo_pieces(w, h);
        let leds = led_segments(w, h);
        for rect in window_rects(w, h, full) {
            overlays.extend(create(m, rect, &halo, &leds, &profile, &levels));
        }
    }
    RUN.with_borrow_mut(|r| {
        if let Some(r) = r {
            r.overlays = overlays;
            r.monitors = monitors;
            r.full = full;
        }
    });
}

/// One overlay window over `rect` (logical px) of monitor `m`.
fn create(
    m: &Monitor,
    (rx, ry, rw, rh): (f32, f32, f32, f32),
    halo: &[HaloPiece],
    leds: &[LedSeg],
    profile: &Rc<VecModel<f32>>,
    levels: &Rc<VecModel<f32>>,
) -> Option<Overlay> {
    let ui = widget_window::while_creating_overlay(|| {
        FunkyWindow::new().inspect(|ui| {
            let _ = ui.window(); // the adapter (and the attributes hook) now
        })
    });
    let ui = ui.inspect_err(|e| eprintln!("funky: cannot create an overlay: {e}")).ok()?;
    let scale = m.scale.max(0.5) as f32;
    let (w, h) = (m.w as f32 / scale, m.h as f32 / scale);
    // Whole physical pixels, so neighbouring strips meet exactly.
    let px = |v: f32| (v * scale).round() as i32;
    let (x0, y0, x1, y1) = (px(rx), px(ry), px(rx + rw), px(ry + rh));
    ui.window().set_position(PhysicalPosition::new(m.x + x0, m.y + y0));
    ui.window().set_size(PhysicalSize::new((x1 - x0) as u32, (y1 - y0) as u32));
    ui.set_screen_w(w);
    ui.set_screen_h(h);
    ui.set_origin_x(x0 as f32 / scale);
    ui.set_origin_y(y0 as f32 / scale);
    // Only what this strip shows (the rest would be culled anyway, but costs bindings).
    let inside = |x: f32, y: f32, iw: f32, ih: f32| x < rx + rw && x + iw > rx && y < ry + rh && y + ih > ry;
    let halo: Vec<HaloPiece> = halo.iter().filter(|p| inside(p.x, p.y, p.w, p.h)).cloned().collect();
    // LED glows reach 22 px past the segment.
    let leds: Vec<LedSeg> = leds.iter().filter(|l| inside(l.x - 22.0, l.y - 22.0, l.w + 44.0, l.h + 44.0)).cloned().collect();
    ui.set_halo_pieces(ModelRc::new(VecModel::from(halo)));
    ui.set_corner_turns(ModelRc::new(VecModel::from(corner_turns(w, h).to_vec())));
    ui.set_leds(ModelRc::new(VecModel::from(leds)));
    ui.set_led_levels(levels.clone().into());
    ui.set_profile(profile.clone().into());
    let cones = Rc::new(VecModel::from(vec![Shape::default(); 3]));
    let fans = Rc::new(VecModel::from(vec![Shape::default(); 4]));
    ui.set_cones(cones.clone().into());
    ui.set_fans(fans.clone().into());
    ui.set_master(0.0);
    if let Err(e) = ui.show() {
        eprintln!("funky: cannot show an overlay: {e}");
        return None;
    }
    let weak = ui.as_weak();
    let spawned = slint::spawn_local(async move {
        let Some(ui) = weak.upgrade() else { return };
        // A topmost window that is not click-through would eat input: hide it.
        let click_through = match ui.window().winit_window().await {
            Ok(w) => w.set_cursor_hittest(false).map(|()| win32::make_tool_window(&w)).map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        if let Err(e) = click_through {
            eprintln!("funky: click-through failed, overlay hidden: {e}");
            let _ = ui.hide();
        }
    });
    if let Err(e) = spawned {
        eprintln!("funky: {e}");
    }
    Some(Overlay { ui, w, h, cones, fans })
}

/// Settings or playback changed: re-read them, re-anchor the beat clock on a
/// new track or on play/pause, and (re)start the frame timer if needed.
pub fn refresh() {
    let now = Instant::now();
    if !poll(now) {
        return;
    }
    let p = match DEMO.get() {
        Some(t) => app::Playback { key: Some("demo".into()), playing: true, position: t.elapsed(), palette: None },
        None => app::playback(),
    };
    let (running, relayout) = RUN.with_borrow_mut(|r| {
        let Some(run) = r else { return (false, false) };
        run.cfg = Config::load();
        run.palette = p.palette.as_ref().and_then(|p| Some([rgb(&p.accent)?, rgb(&p.dominant)?, rgb(&p.secondary)?]));
        let level = run.fade_level(now);
        if p.key != run.key {
            run.bpm = tempo(p.key.as_deref());
            run.key = p.key;
            run.anchor = (now, p.position.as_secs_f64());
            run.fade = (now, 0.0, if p.playing { 1.0 } else { 0.0 });
        } else if p.playing != run.playing {
            run.anchor = (now, p.position.as_secs_f64());
            run.fade = (now, level, if p.playing { 1.0 } else { 0.0 });
        }
        run.playing = p.playing;
        (!run.overlays.is_empty(), run.cfg.lasers != run.full)
    });
    // The lasers cover the screen: one full window per monitor instead of strips.
    if running && relayout {
        rebuild();
    }
    if running {
        TICKER.with(|t| {
            if !t.running() {
                t.start(TimerMode::Repeated, FRAME, tick);
            }
        });
        tick();
    }
}

/// Every `POLL`: rebuild the overlays if the monitors
/// changed (plugged, unplugged, rescaled) and re-read the Windows animation
/// setting. Returns false when Funky Mode is off.
fn poll(now: Instant) -> bool {
    let Some(due) = RUN.with_borrow(|r| r.as_ref().map(|r| now - r.polled >= POLL)) else { return false };
    if due {
        let current: Vec<Monitor> =
            widget_window::monitors().into_iter().map(|(x, y, w, h, scale)| Monitor { x, y, w, h, scale }).collect();
        let changed = RUN.with_borrow_mut(|r| {
            let r = r.as_mut().expect("checked above");
            r.polled = now;
            r.reduced = !win32::animations_enabled();
            !current.is_empty() && current != r.monitors
        });
        if changed {
            rebuild();
        }
    }
    true
}

fn tick() {
    let now = Instant::now();
    if !poll(now) {
        return TICKER.with(Timer::stop);
    }
    let keep = RUN.with_borrow_mut(|r| r.as_mut().is_some_and(|run| run.draw(now)));
    if !keep {
        TICKER.with(Timer::stop);
    }
}

impl Run {
    fn fade_level(&self, now: Instant) -> f32 {
        let (start, from, to) = self.fade;
        from + (to - from) * ((now - start).as_secs_f32() / FADE.as_secs_f32()).min(1.0)
    }

    fn next_random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    /// One frame: the drive from the beat clock, rendered on every overlay.
    /// Returns whether more frames are needed.
    fn draw(&mut self, now: Instant) -> bool {
        let t = self.cfg.tuning;
        let bars = bars_at(self.anchor.1 + (now - self.anchor.0).as_secs_f64(), self.bpm, t.speed);
        let secs = (now - self.epoch).as_secs_f64();
        let d = drive(bars, secs, self.bpm, t, self.cfg.strobe, self.reduced, self.playing, &mut self.cap);
        let master = self.fade_level(now);
        self.render(&d, master);
        self.playing || master > 0.0
    }

    /// Push `d` to every overlay (same values everywhere: same phase on all
    /// screens). Reads nothing time-dependent but `d`.
    fn render(&mut self, d: &Drive, master: f32) {
        if d.beats != self.last_beat {
            self.last_beat = d.beats;
            // Legacy « Aléatoire »: a new pair of hues on every beat.
            let (a, b) = (self.next_random() % 360, self.next_random() % 360);
            self.random = [hue_color(a as f32), hue_color(b as f32)];
        }
        let base = match self.cfg.colours {
            Colours::Cover => self.palette.unwrap_or(DESIGN),
            Colours::Random => [self.random[0], self.random[1], self.random[0]],
            Colours::Solid(c) => [c, lighten(c, 0.45), c],
        };
        let p = d.pulse;
        let [c0, c1, c2] = base.map(|c| {
            let [r, g, b] = mix(c, WARM_WHITE, p.warm);
            Color::from_rgb_u8(r, g, b)
        });
        for (i, v) in halo_stops(self.cfg.tuning.intensity).into_iter().enumerate() {
            if self.profile.row_data(i) != Some(v) {
                self.profile.set_row_data(i, v);
            }
        }
        if self.cfg.led {
            let on = if d.lit { 1.0 } else { 0.0 };
            for i in 0..LEDS {
                let v = match d.motion {
                    Some(bars) => on * led_level(led_head(bars) - i as f32 / LEDS as f32),
                    None => p.ring, // still: the whole crown breathes
                };
                if self.levels.row_data(i) != Some(v) {
                    self.levels.set_row_data(i, v);
                }
            }
        }
        let spots = [0.0, 1.0, 0.5].map(|off| d.motion.map_or(0.0, |bars| swing(bars + off, 2.0, 14.0)));
        let fans = [0.0, 2.0].map(|off| d.motion.map_or(0.0, |bars| swing(bars + off, 4.0, 9.0)));
        let bpm_text = format!("{} BPM", d.bpm.round());

        for o in &self.overlays {
            let ui = &o.ui;
            ui.set_master(master);
            ui.set_c0(c0);
            ui.set_c1(c1);
            ui.set_c2(c2);
            ui.set_led_style(self.cfg.led);
            ui.set_rotation(d.motion.map_or(0.0, rotation));
            ui.set_ring(p.ring);
            ui.set_bright(p.bright);
            ui.set_halo(p.halo);
            ui.set_led_bright(d.led_bright);
            ui.set_lasers(self.cfg.lasers);
            if self.cfg.lasers {
                for (i, (x, deg)) in [0.24, 0.5, 0.76].iter().zip(spots).enumerate() {
                    o.cones.set_row_data(i, cone(o.w * x, deg));
                }
                for (i, len) in [1500.0, 1500.0, 930.0, 930.0].into_iter().enumerate() {
                    let (x, beams) = if i % 2 == 0 { (14.0, LEFT_BEAMS) } else { (o.w - 14.0, RIGHT_BEAMS) };
                    o.fans.set_row_data(i, fan(x, o.h - 14.0, beams, fans[i % 2], len));
                }
            }
            ui.set_tempo(self.cfg.tempo);
            ui.set_bpm_text(bpm_text.as_str().into());
            ui.set_beat(i32::from(d.beat));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: Tuning = Tuning { intensity: 1.0, speed: 1.0, emphasis: Some(1.5) };
    const OFF: Tuning = Tuning { intensity: 1.0, speed: 1.0, emphasis: None };

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn pseudo_bpm_matches_the_legacy_js_hash() {
        // Values from legacy pseudoBpmFor() run in node.
        assert_eq!(pseudo_bpm("idle"), 119.0);
        assert_eq!(pseudo_bpm(""), 96.0);
        assert_eq!(pseudo_bpm("Neon Tide\u{1f}Lumen Park"), 132.0);
        assert_eq!(pseudo_bpm("Sonne — Rammstein ✨ Mutter"), 119.0);
        for s in ["a", "zz", "Daft Punk", "long title ".repeat(40).as_str()] {
            assert!((96.0..=144.0).contains(&pseudo_bpm(s)), "{s}");
        }
    }

    #[test]
    fn easing_matches_css_end_points_and_shape() {
        for f in [ease_out, ease_in_out] {
            assert!(close(f(0.0), 0.0) && close(f(1.0), 1.0));
        }
        assert!(ease_out(0.25) > 0.25, "ease-out is front-loaded");
        assert!(close(ease_in_out(0.5), 0.5));
        assert!((ease_out(0.5) - 0.685).abs() < 2e-3, "{}", ease_out(0.5)); // cubic-bezier(0,0,.58,1) at x = .5
    }

    #[test]
    fn beat_index_cycles_one_to_four() {
        let beats: Vec<u8> = (0..12).map(|i| beat_in_bar(i as f64 / 4.0 + 0.01)).collect();
        assert_eq!(beats, [1, 2, 3, 4, 1, 2, 3, 4, 1, 2, 3, 4]);
        assert_eq!(beat_in_bar(-0.2), 4); // before the anchor
        assert_eq!(beat_in_bar(0.999_999), 4);
    }

    #[test]
    fn bars_follow_bpm_and_speed() {
        assert!((bars_at(60.0, 120.0, 1.0) - 30.0).abs() < 1e-9); // 120 beats = 30 bars
        assert!((bars_at(60.0, 120.0, 2.0) - 60.0).abs() < 1e-9);
    }

    #[test]
    fn pulse_hits_the_design_table_at_each_step() {
        let ring = [0.95, 0.5, 0.95, 0.5, 0.95, 0.5, 1.0, 0.5];
        let bright = [1.2, 1.0, 1.2, 1.0, 1.2, 1.0, 1.75, 1.0];
        let halo = [0.5, 0.12, 0.5, 0.12, 0.5, 0.12, 1.0, 0.12];
        for i in 0..8 {
            let p = pulse(i as f64 / 8.0 + 3.0, DEFAULT, 1);
            assert!(close(p.ring, ring[i]) && close(p.bright, bright[i]) && close(p.halo, halo[i]), "{i}: {p:?}");
        }
        assert!(pulse(0.75, DEFAULT, 1).warm > 0.0);
        assert!(close(pulse(0.0, DEFAULT, 1).warm, 0.0));
        // Eased out: most of the fall happens early in the step.
        let early = pulse(1.0 / 16.0, DEFAULT, 1).ring;
        assert!(early < (0.95 + 0.5) / 2.0, "{early}");
    }

    #[test]
    fn beat_four_is_a_plain_beat_only_when_emphasis_is_off() {
        let off = pulse(0.75, OFF, 1);
        assert_eq!(off, Pulse { warm: 0.0, ..pulse(0.0, OFF, 1) });
        let on = pulse(0.75, DEFAULT, 1);
        assert!(on.bright > off.bright && on.halo > off.halo && on.warm > 0.0);
        // The force slider scales only beat 4.
        let strong = Tuning { emphasis: Some(3.0), ..DEFAULT };
        assert!(pulse(0.75, strong, 1).bright > on.bright);
        assert_eq!(pulse(0.25, strong, 1), pulse(0.25, DEFAULT, 1));
        assert!(pulse(0.75, strong, 1).ring <= 1.0 && pulse(0.75, strong, 1).halo <= 1.0);
        // Force 100 % with the toggle on looks like the toggle off.
        let flat = Tuning { emphasis: Some(1.0), ..DEFAULT };
        assert_eq!(pulse(0.75, flat, 1), off);
        assert!(close(led_bright(0.75, OFF, 1), led_bright(0.0, OFF, 1)));
        assert!(close(led_bright(0.75, DEFAULT, 1), 2.3));
    }

    #[test]
    fn intensity_scales_brightness_around_one() {
        let hi = Tuning { intensity: 2.0, ..DEFAULT };
        assert!(close(pulse(0.0, hi, 1).bright, 1.4));
        assert!(close(pulse(1.0 / 8.0, hi, 1).bright, 1.0));
    }

    #[test]
    fn sliders_are_clamped_to_the_settings_ranges() {
        let t = Tuning::new(99.0, -3.0, 10.0, true);
        assert_eq!(t, Tuning { intensity: 2.0, speed: 0.5, emphasis: Some(3.0) });
        let t = Tuning::new(f32::NAN, f32::INFINITY, f32::NAN, true);
        assert_eq!(t, Tuning { intensity: 1.0, speed: 1.0, emphasis: Some(1.6) });
        assert_eq!(Tuning::new(1.0, 1.0, 2.0, false).emphasis, None);
    }

    #[test]
    fn strobe_is_only_on_or_off() {
        let on: Vec<Pulse> = (0..4).map(|b| pulse(b as f64 / 4.0, DEFAULT, 1)).collect();
        let black = Pulse { ring: 0.0, bright: 1.0, halo: 0.0, warm: 0.0 };
        for i in 0..4000 {
            let p = strobe(i as f64 * 0.001_37, 1, DEFAULT);
            assert!(p == black || on.contains(&p), "{p:?}");
        }
        // Lit for the first 1/8 bar of a beat, black for the second.
        assert_eq!(strobe(0.01, 1, DEFAULT), on[0]);
        assert_eq!(strobe(0.13, 1, DEFAULT), black);
        assert_eq!(strobe(0.76, 1, DEFAULT), on[3]);
    }

    #[test]
    fn strobe_skips_beats_above_three_per_second_but_keeps_beat_four() {
        assert_eq!(strobe_every(2.0), 1); // 120 BPM
        assert_eq!(strobe_every(3.0), 1);
        assert_eq!(strobe_every(144.0 * 2.5 / 60.0), 2); // legacy worst case: 6/s
        assert_eq!(strobe_every(7.5), 3);
        let lit = |beat: f64| strobe(beat / 4.0 + 0.01, 2, DEFAULT).ring > 0.0;
        assert_eq!([0.0, 1.0, 2.0, 3.0].map(lit), [false, true, false, true]);
    }

    /// Times at which `event(previous, current)` fires, sampling `drive()`
    /// every `frame` s for `secs` s; `clock(t)` gives (bars, shown BPM).
    fn events(
        frame: f64,
        secs: f64,
        strobing: bool,
        mut clock: impl FnMut(f64) -> (f64, f32),
        event: impl Fn(&Drive, &Drive) -> bool,
    ) -> Vec<f64> {
        let (mut cap, mut prev, mut out, mut t) = (FlashCap::default(), None::<Drive>, vec![], 0.0);
        while t < secs {
            let (bars, bpm) = clock(t);
            let d = drive(bars, t, bpm, Tuning { speed: 1.0, ..DEFAULT }, strobing, false, true, &mut cap);
            if prev.is_some_and(|p| event(&p, &d)) {
                out.push(t);
            }
            prev = Some(d);
            t += frame;
        }
        out
    }

    /// The strobe lights up.
    fn flash(p: &Drive, d: &Drive) -> bool {
        d.lit && d.pulse.ring > 0.0 && !(p.lit && p.pulse.ring > 0.0)
    }

    /// Flash onsets through `drive()` (so through its cap).
    fn onsets(frame: f64, secs: f64, mut bars_at_time: impl FnMut(f64) -> (f64, f64)) -> Vec<f64> {
        events(
            frame,
            secs,
            true,
            |t| {
                let (bars, bps) = bars_at_time(t);
                (bars, (bps * 60.0) as f32)
            },
            flash,
        )
    }

    fn max_in_any_second(onsets: &[f64]) -> usize {
        onsets.iter().map(|&s| onsets.iter().filter(|&&o| o >= s && o < s + 1.0).count()).max().unwrap_or(0)
    }

    #[test]
    fn strobe_never_exceeds_three_flashes_per_second() {
        // Steady tempos from legacy's slowest to well above its fastest.
        for bpm in [96.0, 120.0, 144.0, 180.0, 240.0] {
            for speed in [0.5f32, 1.0, 1.7, 2.5] {
                let bps = f64::from(bpm) * f64::from(speed) / 60.0;
                let o = onsets(1.0 / 60.0, 20.0, |t| (bars_at(t, bpm, speed), bps));
                assert!(max_in_any_second(&o) <= 3, "{bpm} x {speed}: {o:?}");
            }
        }
        // Phase jumps (re-anchoring, speed slider dragged) must not sneak
        // extra flashes in: only drive()'s FlashCap stops these.
        let mut seed = 7u32;
        let o = onsets(1.0 / 30.0, 30.0, |t| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (bars_at(t, 144.0, 2.5) + f64::from(seed % 8) / 8.0, 6.0)
        });
        assert!(!o.is_empty());
        assert!(max_in_any_second(&o) <= 3, "{o:?}");
    }

    #[test]
    fn drive_keeps_its_flash_cap() {
        // Without the cap these jumps light a flash on most frames.
        let mut seed = 11u32;
        let raw = events(
            1.0 / 30.0,
            10.0,
            true,
            |t| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (bars_at(t, 240.0, 2.5) + f64::from(seed % 16) / 16.0, 600.0)
            },
            flash,
        );
        assert!(raw.len() >= 15, "the test must actually provoke flashes: {raw:?}");
        assert!(raw.windows(2).all(|w| w[1] - w[0] >= 1.0 / 3.0 - 1e-9), "{raw:?}");
    }

    #[test]
    fn pulse_impacts_and_random_colours_keep_under_three_per_second() {
        // An impact = the ring rising onto a peak (> 0.9; the lows are 0.5).
        let impact = |p: &Drive, d: &Drive| d.pulse.ring > 0.9 && p.pulse.ring <= 0.9;
        let recolour = |p: &Drive, d: &Drive| d.beats != p.beats;
        for bpm in [96.0f32, 144.0, 180.0, 240.0, 360.0] {
            let bpm_x = |_: f64| bpm;
            let clock = |t: f64| (bars_at(t, bpm, 1.0), bpm_x(t));
            let hits = events(1.0 / 60.0, 20.0, false, clock, impact);
            let colours = events(1.0 / 60.0, 20.0, false, clock, recolour);
            // 60 fps sampling shifts each event by up to a frame, so events exactly
            // 1/3 s apart can measure up to 2 frames closer.
            let max = |o: &[f64]| o.iter().map(|&s| o.iter().filter(|&&e| e >= s && e < s + 1.0 - 2.0 / 60.0).count()).max().unwrap_or(0);
            assert!(max(&hits) <= 3, "{bpm}: {hits:?}");
            assert!(max(&colours) <= 3, "{bpm}: {colours:?}");
            // Below the cap every beat still pulses.
            if bpm <= 180.0 {
                assert!(hits.len() as f32 >= bpm / 60.0 * 20.0 - 2.0, "{bpm}: {}", hits.len());
            }
        }
        // 144 BPM x 2.5 = 6 beats/s: beats 2 and 4 keep their impact, 1 and 3 stay low.
        let mut cap = FlashCap::default();
        let fast = Tuning { speed: 1.0, ..DEFAULT };
        let at = |bars: f64, cap: &mut FlashCap| drive(bars, 0.0, 360.0, fast, false, false, true, cap);
        assert!(close(at(0.0, &mut cap).pulse.ring, 0.5), "beat 1 skipped");
        assert!(close(at(0.25, &mut cap).pulse.ring, 0.95), "beat 2 kept");
        assert!(close(at(0.5, &mut cap).pulse.ring, 0.5), "beat 3 skipped");
        assert!(close(at(0.75, &mut cap).pulse.ring, 1.0), "beat 4 kept");
        assert!(close(at(0.0, &mut cap).led_bright, 1.0) && at(0.75, &mut cap).led_bright > 2.0);
    }

    #[test]
    fn flash_cap_holds_a_suppressed_flash_dark_until_it_ends() {
        let mut cap = FlashCap::default();
        assert!(cap.gate(0.0, true));
        assert!(!cap.gate(0.1, false));
        assert!(!cap.gate(0.2, true), "too soon");
        assert!(!cap.gate(0.4, true), "same flash stays dark");
        assert!(!cap.gate(0.5, false));
        assert!(cap.gate(0.6, true));
    }

    #[test]
    fn drive_holds_still_without_windows_animations() {
        let mut cap = FlashCap::default();
        for i in 0..200 {
            let d = drive(i as f64 * 0.05, i as f64 * 0.1, 144.0, Tuning { speed: 2.5, ..DEFAULT }, true, true, true, &mut cap);
            assert!(d.lit && d.motion.is_none() && d.beat == 0, "{d:?}");
            assert!(d.pulse.ring > 0.599 && d.pulse.ring < 0.901 && d.pulse.bright == 1.0);
            assert_eq!(d.beats, 0, "« Aléatoire » colours frozen while still");
        }
    }

    #[test]
    fn drive_follows_the_clock() {
        let mut cap = FlashCap::default();
        let d = drive(0.75, 0.0, 124.0, DEFAULT, false, false, true, &mut cap);
        assert_eq!((d.pulse, d.beat, d.beats, d.motion), (pulse(0.75, DEFAULT, 1), 4, 4, Some(0.75)));
        assert_eq!(d.bpm, 124.0);
        assert_eq!(drive(0.75, 0.0, 124.0, DEFAULT, false, false, false, &mut cap).beat, 0, "no dot while paused");
        // Strobe: black between flashes.
        let dark = drive(0.2, 1.0, 124.0, DEFAULT, true, false, true, &mut cap);
        assert!(!dark.lit && dark.pulse.ring == 0.0);
    }

    #[test]
    fn breathing_spans_6_seconds() {
        assert!(close(breathe(0.0), 0.6) && close(breathe(3.0), 0.9) && close(breathe(6.0), 0.6));
        assert!(breathe(1.5) > 0.6 && breathe(1.5) < 0.9);
    }

    #[test]
    fn ring_turns_once_per_four_bars() {
        assert!(close(rotation(0.0), 0.0) && close(rotation(2.0), 180.0) && close(rotation(5.0), 90.0));
    }

    #[test]
    fn led_chase_matches_led_html() {
        assert!(close(led_level(0.0), 1.0) && close(led_level(0.06), 0.75) && close(led_level(0.24), 0.22));
        assert!(close(led_level(0.5), 0.22) && close(led_level(1.0), 1.0));
        assert!(close(led_head(1.0), 0.5));
    }

    #[test]
    fn swing_alternates_between_the_bounds() {
        assert!(close(swing(0.0, 2.0, 14.0), -14.0));
        assert!(close(swing(2.0, 2.0, 14.0), 14.0));
        assert!(close(swing(1.0, 2.0, 14.0), 0.0));
        assert!(close(swing(4.0, 2.0, 14.0), -14.0));
    }

    #[test]
    fn colours_match_legacy_helpers() {
        assert_eq!(lighten([0xec, 0x48, 0x99], 0.45), [245, 154, 199]);
        assert_eq!(lighten([0, 0, 0], 0.0), [0, 0, 0]);
        assert_eq!(hue_color(0.0), [245, 61, 61]); // hsl(0, 90%, 60%)
        assert_eq!(hue_color(120.0), [61, 245, 61]);
    }

    #[test]
    fn conic_positions_start_north_and_turn_clockwise() {
        assert!(close(turn_at(800.0, 0.0, 1600.0, 900.0), 0.0));
        assert!(close(turn_at(1600.0, 450.0, 1600.0, 900.0), 0.25));
        assert!(close(turn_at(800.0, 900.0, 1600.0, 900.0), 0.5));
        assert!(close(turn_at(0.0, 450.0, 1600.0, 900.0), 0.75));
        let [tl, tr, br, bl] = corner_turns(1600.0, 900.0);
        assert!(tl > 0.75 && tr < 0.25 && br > 0.25 && br < 0.5 && bl > 0.5 && bl < 0.75);
    }

    #[test]
    fn strips_cover_the_edges_once_and_lasers_the_whole_screen() {
        assert_eq!(window_rects(1600.0, 900.0, true), [(0.0, 0.0, 1600.0, 900.0)]);
        let strips = window_rects(2560.0, 1440.0, false);
        let area: f32 = strips.iter().map(|r| r.2 * r.3).sum();
        assert_eq!(area, 2560.0 * 1440.0 - 2360.0 * 1240.0, "edges only, no overlap");
        for (i, a) in strips.iter().enumerate() {
            for b in &strips[i + 1..] {
                let overlap = a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3;
                assert!(!overlap, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn halo_strips_line_every_edge() {
        for (w, h) in [(1600.0, 900.0), (2560.0, 1440.0), (1080.0, 1920.0)] {
            let pieces = halo_pieces(w, h);
            let along_edge = |p: &HaloPiece| if p.edge % 2 == 0 { (p.w, p.h) } else { (p.h, p.w) };
            let along: f32 = pieces.iter().map(|p| along_edge(p).0).sum();
            assert!((along - 2.0 * (w + h)).abs() < 0.05);
            assert!(pieces.iter().all(|p| along_edge(p).1 == HALO_DEPTH && along_edge(p).0 <= 40.0));
            assert!(pieces.iter().all(|p| p.x >= 0.0 && p.y >= 0.0 && p.x + p.w <= w + 0.01 && p.y + p.h <= h + 0.01));
        }
    }

    #[test]
    fn halo_profile_is_the_blurred_css_band() {
        assert!((phi(0.0) - 0.5).abs() < 1e-6 && (phi(1.0) - 0.841_345).abs() < 1e-5 && (phi(-2.0) - 0.022_75).abs() < 1e-5);
        let p = halo_profile(1.0);
        assert!((p[0] - 0.171).abs() < 1e-3, "{p:?}"); // Φ(15.5/26) − Φ(3.5/26)
        assert!(p.windows(2).skip(12).all(|w| w[1] < w[0]), "falls off inward: {p:?}");
        assert!(p[95] < 0.006, "negligible where the strip ends");
        assert_eq!(halo_stops(1.0)[1], p[6]);
        assert!(halo_profile(2.0)[40] > p[40], "intensity widens it");
    }

    #[test]
    fn led_segments_match_led_html() {
        let leds = led_segments(1600.0, 900.0);
        assert_eq!(leds.len(), 148);
        let at = |i: usize| (leds[i].x, leds[i].y, leds[i].w, leds[i].h);
        let near = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
            (a.0 - b.0).abs() < 0.06 && (a.1 - b.1).abs() < 0.06 && a.2 == b.2 && a.3 == b.3
        };
        assert!(near(at(0), (31.1, 10.0, 22.0, 5.0)), "{:?}", at(0));
        assert!(near(at(1), (63.4, 10.0, 22.0, 5.0)), "{:?}", at(1));
        assert!(near(at(48), (1585.0, 31.3, 5.0, 22.0)), "{:?}", at(48));
        assert!(near(at(73), (1585.0, 846.7, 5.0, 22.0)), "{:?}", at(73));
        assert!(near(at(74), (1546.9, 885.0, 22.0, 5.0)), "{:?}", at(74));
        assert!(near(at(122), (10.0, 846.7, 5.0, 22.0)), "{:?}", at(122));
        // Same place on the tour on every screen: the chase is in phase across monitors.
        let other = led_segments(2560.0, 1440.0);
        assert!(leds.iter().zip(&other).all(|(a, b)| a.t == b.t));
        assert!(close(leds[37].t, 0.25));
    }

    #[test]
    fn laser_shapes_sit_where_lasers_html_puts_them() {
        let c = cone(384.0, 0.0);
        assert!(close(c.x, 124.0) && close(c.y, -10.0) && close(c.w, 520.0) && close(c.h, 860.0));
        assert!(c.commands.starts_with("M 244.4 0.0 L 275.6 0.0 L 520.0 860.0 L 0.0 860.0 Z"), "{}", c.commands);
        let swung = cone(384.0, 14.0);
        assert!(swung.x < c.x, "swings clockwise: the bottom goes left");
        let f = fan(14.0, 886.0, LEFT_BEAMS, 0.0, 930.0);
        // Beams leave the bottom-left corner up and to the right.
        assert!(close(f.x, 8.0) && close(f.y + f.h, 892.0));
        assert!(f.commands.matches('M').count() == 4);
    }

    #[test]
    fn mix_leans_toward_warm_white() {
        assert_eq!(mix([0, 0, 0], WARM_WHITE, 0.0), [0, 0, 0]);
        assert_eq!(mix([0, 0, 0], WARM_WHITE, 1.0), WARM_WHITE);
    }
}
