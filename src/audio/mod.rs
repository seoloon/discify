//! Real waveform: WASAPI process loopback of the playing app (capture.rs),
//! turned into 48 bands + RMS (analysis.rs).
pub mod analysis;
mod capture;

pub use capture::spawn;

/// One analysed frame, ~60 per second while capturing, then a decay to zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waveform {
    /// Low to high frequency, smoothed, `0.0..=1.0`.
    pub bands: [f32; analysis::BANDS],
    /// Smoothed loudness, `0.0..=1.0`.
    pub rms: f32,
}

impl Waveform {
    pub const FLAT: Waveform = Waveform { bands: [0.0; analysis::BANDS], rms: 0.0 };
}
