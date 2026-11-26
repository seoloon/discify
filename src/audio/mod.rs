//! Real waveform: WASAPI process loopback of the playing app (capture.rs),
//! turned into 48 bands + RMS (analysis.rs) and beats for Funky Mode (onset.rs).
pub mod analysis;
mod capture;
pub mod onset;

pub use capture::{listening, spawn};

/// One analysed frame, ~60 per second while capturing, then a decay to zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waveform {
    /// Low to high frequency, smoothed, `0.0..=1.0`.
    pub bands: [f32; analysis::BANDS],
    /// Smoothed loudness, `0.0..=1.0`.
    pub rms: f32,
    /// `rms` against the recent peak (`onset::loudness`), `0.0..=1.0`.
    pub loud: f32,
    /// A bass onset peaked: its strength (`onset::Onsets::push`); 0 = none.
    pub onset: f32,
    /// With an onset: the tempo estimate (BPM); 0 = none yet.
    pub bpm: f32,
}

impl Waveform {
    pub const FLAT: Waveform = Waveform { bands: [0.0; analysis::BANDS], rms: 0.0, loud: 0.0, onset: 0.0, bpm: 0.0 };
}
