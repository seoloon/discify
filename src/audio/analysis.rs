// SPDX-License-Identifier: GPL-3.0-only
//! Spectrum of the captured audio: 48 log-spaced bands, 0..1.
use std::f32::consts::PI;

pub const BANDS: usize = 48;
/// FFT window (samples, mono). At 48 kHz: 85 ms, 11.7 Hz bins.
pub const WINDOW: usize = 4096;
const LOW_HZ: f32 = 40.0;
const HIGH_HZ: f32 = 16_000.0;
/// Band levels (dBFS, after the tilt) mapped to 0 and 1. A full-scale sine
/// clips at 1; music at `TARGET_RMS` peaks around -20..-40 per bin.
const FLOOR_DB: f32 = -45.0;
const CEIL_DB: f32 = -15.0;
/// Pink-noise tilt around 1 kHz, so highs move about as much as lows.
const TILT_DB_PER_OCTAVE: f32 = 3.0;
/// Per-frame smoothing (~60 frames/s): fast rise, ~150 ms fall to near 0.
const ATTACK: f32 = 0.6;
const RELEASE: f32 = 0.2;
/// `agc` brings the analysed audio to this RMS, whatever the app's volume.
const TARGET_RMS: f32 = 0.5;
/// Quieter than this (-40 dBFS) is silence for `agc`: the gain holds, so
/// noise is not boosted and music resuming after a pause is not blasted.
const AGC_MIN: f32 = 0.01;

/// Band levels of the last `WINDOW` samples (zero-padded in front if
/// shorter): peak bin of each band, in dBFS tilted and mapped from
/// `FLOOR_DB..CEIL_DB` to `0..1`. A full-scale sine reads 1.0 in its band.
pub fn bands(samples: &[f32], sample_rate: u32) -> [f32; BANDS] {
    static HANN: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let hann = HANN.get_or_init(|| (0..WINDOW).map(|n| 0.5 - 0.5 * (2.0 * PI * n as f32 / WINDOW as f32).cos()).collect());
    let tail = &samples[samples.len().saturating_sub(WINDOW)..];
    if tail.iter().all(|&s| s == 0.0) {
        return [0.0; BANDS];
    }
    let mut re = vec![0.0f32; WINDOW];
    let mut im = vec![0.0f32; WINDOW];
    let start = WINDOW - tail.len();
    for (i, &s) in tail.iter().enumerate() {
        re[start + i] = if s.is_finite() { s * hann[start + i] } else { 0.0 };
    }
    fft(&mut re, &mut im);

    let bin_hz = sample_rate as f32 / WINDOW as f32;
    // Hann coherent gain 0.5, one-sided spectrum x2: a sine of amplitude A peaks at A*N/4.
    let norm = 4.0 / WINDOW as f32;
    let mag = |k: usize| (re[k] * re[k] + im[k] * im[k]).sqrt() * norm;
    let edge = |i: usize| LOW_HZ * (HIGH_HZ / LOW_HZ).powf(i as f32 / BANDS as f32);
    let mut out = [0.0; BANDS];
    for (i, o) in out.iter_mut().enumerate() {
        let (lo, hi) = (edge(i) / bin_hz, edge(i + 1) / bin_hz);
        let (first, last) = (lo.ceil() as usize, (hi.ceil() as usize).min(WINDOW / 2));
        // Low bands narrower than a bin read the nearest bin.
        let peak = if first < last { (first..last).map(mag).fold(0.0, f32::max) } else { mag((((lo + hi) / 2.0).round() as usize).min(WINDOW / 2)) };
        let centre = (edge(i) * edge(i + 1)).sqrt();
        let db = 20.0 * peak.log10() + TILT_DB_PER_OCTAVE * (centre / 1000.0).log2();
        // max/min (not clamp) so -inf and NaN land on 0.
        *o = ((db - FLOOR_DB) / (CEIL_DB - FLOOR_DB)).max(0.0).min(1.0);
    }
    out
}

/// Root mean square of `samples`, 0..1 (a full-scale sine reads ~0.71).
pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().filter(|s| s.is_finite()).map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt().max(0.0).min(1.0)
}

/// One frame of attack/release smoothing of `level` towards `target`.
pub fn smooth(level: &mut f32, target: f32) {
    let k = if target > *level { ATTACK } else { RELEASE };
    *level += (target - *level) * k;
    if *level < 0.005 {
        *level = 0.0; // let a decay end, so the capture thread can go idle
    }
}

/// Slow loudness tracker: follows `rms` (~0.3 s up, ~3 s down, per ~60 Hz
/// frame) in `level` and returns the gain that brings it to `TARGET_RMS`, so
/// the bars do not depend on the app's volume slider.
pub fn agc(level: &mut f32, rms: f32) -> f32 {
    if rms >= AGC_MIN {
        let k = if rms > *level { 0.05 } else { 0.005 };
        *level += (rms - *level) * k;
    }
    TARGET_RMS / level.max(AGC_MIN)
}

/// `n` bars from the 48 bands: averages of consecutive, near-equal groups.
pub fn reduce(bands: &[f32; BANDS], n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let group = &bands[i * BANDS / n..(i + 1) * BANDS / n];
            group.iter().sum::<f32>() / group.len().max(1) as f32
        })
        .collect()
}

/// In-place iterative radix-2 FFT; `re.len()` must be a power of two.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let (ws, wc) = (-2.0 * PI / len as f32).sin_cos();
        for start in (0..n).step_by(len) {
            let (mut wr, mut wi) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                re[a] += tr;
                im[a] += ti;
                (wr, wi) = (wr * wc - wi * ws, wr * ws + wi * wc);
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn sine(hz: f32, amplitude: f32) -> Vec<f32> {
        (0..WINDOW).map(|i| amplitude * (2.0 * PI * hz * i as f32 / RATE as f32).sin()).collect()
    }

    fn band_of(hz: f32) -> usize {
        (0..BANDS).find(|&i| LOW_HZ * (HIGH_HZ / LOW_HZ).powf((i + 1) as f32 / BANDS as f32) > hz).unwrap()
    }

    #[test]
    fn silence_is_all_zero() {
        assert_eq!(bands(&vec![0.0; WINDOW], RATE), [0.0; BANDS]);
        assert_eq!(bands(&[], RATE), [0.0; BANDS]);
        assert_eq!(rms(&[0.0; 64]), 0.0);
    }

    #[test]
    fn full_scale_1khz_sine_peaks_in_its_band_only() {
        let b = bands(&sine(1000.0, 1.0), RATE);
        let k = band_of(1000.0);
        let max = b[k];
        assert!(max > 0.9, "band {k} = {max}");
        for (i, &v) in b.iter().enumerate() {
            if i != k {
                assert!(v < max / 2.0, "band {i} = {v} vs band {k} = {max}: {b:?}");
            }
        }
    }

    #[test]
    fn output_stays_within_0_and_1() {
        let loud: Vec<f32> = sine(200.0, 8.0).iter().zip(sine(5000.0, 8.0)).map(|(a, b)| a + b).collect();
        let mut odd = sine(440.0, 0.5);
        odd[10] = f32::NAN;
        odd[11] = f32::INFINITY;
        for s in [loud, odd, sine(30.0, 1.0), sine(20_000.0, 1.0)] {
            assert!(bands(&s, RATE).iter().all(|v| (0.0..=1.0).contains(v)));
            assert!((0.0..=1.0).contains(&rms(&s)));
        }
        // Odd sample rates put band edges past Nyquist: no out-of-range bin.
        for rate in [100, 8_000, 192_000] {
            assert!(bands(&sine(440.0, 1.0), rate).iter().all(|v| (0.0..=1.0).contains(v)));
        }
        assert!((rms(&sine(1000.0, 1.0)) - 0.707).abs() < 0.01);
    }

    #[test]
    fn agc_evens_out_volume_and_caps_the_boost() {
        let settle = |rms: f32| {
            let mut level = 0.1;
            let mut gain = 0.0;
            for _ in 0..2000 {
                gain = agc(&mut level, rms);
            }
            gain
        };
        // Loud and quiet playback end up at the same analysed level.
        assert!((settle(0.4) * 0.4 - TARGET_RMS).abs() < 0.01);
        assert!((settle(0.02) * 0.02 - TARGET_RMS).abs() < 0.01);
        // Silence holds the gain (from the 0.1 start).
        assert_eq!(settle(0.0), TARGET_RMS / 0.1);
        let mut level = 0.0;
        assert_eq!(agc(&mut level, 0.0), TARGET_RMS / AGC_MIN, "bounded");
    }

    #[test]
    fn reduce_averages_groups() {
        let mut b = [0.0; BANDS];
        b[..12].fill(1.0);
        assert_eq!(reduce(&b, 4), vec![1.0, 0.0, 0.0, 0.0]);
        assert_eq!(reduce(&b, 3), vec![0.75, 0.0, 0.0]);
        let ramp: [f32; BANDS] = std::array::from_fn(|i| i as f32);
        let nine = reduce(&ramp, 9);
        assert_eq!(nine.len(), 9);
        assert_eq!(nine[0], 2.0); // bands 0..5
        assert_eq!(nine[8], 44.5); // bands 42..48
        assert!(reduce(&b, 0).is_empty());
    }

    #[test]
    fn smoothing_rises_fast_and_decays_to_zero() {
        let mut level = 0.0;
        smooth(&mut level, 1.0);
        assert!(level >= 0.5);
        let mut frames = 0;
        while level > 0.0 {
            smooth(&mut level, 0.0);
            frames += 1;
        }
        assert!(frames < 30, "{frames} frames to settle");
    }
}
