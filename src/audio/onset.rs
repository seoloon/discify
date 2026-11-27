// SPDX-License-Identifier: GPL-3.0-only
//! Beat tracking on the captured audio, for Funky Mode: bass onsets, loudness
//! and tempo. Pure; the capture thread feeds it ~60 frames a second.
use std::f32::consts::PI;

/// Low-pass corner of `bass` (kick drum and bass), two one-pole stages.
const BASS_HZ: f32 = 150.0;
/// `bass` measures the latest this many samples (21 ms at 48 kHz): short for
/// a quick onset, still over a period of the lowest bass notes.
const BASS_WINDOW: usize = 1024;
/// An onset starts when `bass` rises this far above its running mean...
const RISE: f32 = 1.8;
/// ...and above this level (AGC-scaled audio: music sits around 0.5 RMS).
const QUIET: f32 = 0.02;
/// Running mean of `bass`, per frame (~0.5 s at 60 frames/s).
const MEAN_K: f32 = 0.03;
/// An onset is reported at its peak, or this long (s) after it started.
const MAX_RISE: f64 = 0.02;
/// No two onsets closer than this (s).
pub const REFRACTORY: f64 = 0.1;
/// Tempos `tempo` reports, BPM.
pub const TEMPO_RANGE: (f32, f32) = (80.0, 180.0);
/// `loudness`: the loudest level fades by this per frame (~10 s at 60 frames/s).
const PEAK_FALL: f32 = 0.9985;
/// `loudness` never compares against less than this (silence reads 0).
const PEAK_MIN: f32 = 0.005;

/// RMS (0..1) of the kick and bass in the latest `BASS_WINDOW` samples.
pub fn bass(samples: &[f32], rate: u32) -> f32 {
    let a = 1.0 - (-2.0 * PI * BASS_HZ / rate as f32).exp();
    // One more window in front lets the filter settle (its time constant is ~1 ms).
    let tail = &samples[samples.len().saturating_sub(2 * BASS_WINDOW)..];
    let measured = tail.len().min(BASS_WINDOW);
    let (mut y1, mut y2, mut sum) = (0.0f32, 0.0f32, 0.0f32);
    for (i, &s) in tail.iter().enumerate() {
        y1 += (if s.is_finite() { s } else { 0.0 } - y1) * a;
        y2 += (y1 - y2) * a;
        if i >= tail.len() - measured {
            sum += y2 * y2;
        }
    }
    if measured == 0 { 0.0 } else { (sum / measured as f32).sqrt().min(1.0) }
}

/// Bass onset detector, fed one `bass` value per frame.
#[derive(Default)]
pub struct Onsets {
    mean: f32,
    /// Rising toward an onset's peak: the highest `bass` so far.
    rising: Option<f32>,
    /// Waiting for `bass` to fall back under the threshold since the last onset.
    blocked: bool,
    last: Option<f64>,
    /// Peaks of the 3 previous onsets.
    recent: [f32; 3],
}

impl Onsets {
    /// Frame at `t` (s) with bass level `bass`. Returns the strength of an
    /// onset that peaked (on the previous frame, or now after `MAX_RISE`): its peak over the strongest
    /// of the 3 previous ones, so >= 1 = the strongest lately.
    pub fn push(&mut self, t: f64, bass: f32) -> Option<f32> {
        let bass = if bass.is_finite() { bass } else { 0.0 };
        let mut out = None;
        let threshold = (self.mean * RISE).max(QUIET);
        match self.rising {
            Some(peak) if bass > peak && self.last.is_some_and(|l| t - l < MAX_RISE) => self.rising = Some(bass),
            Some(peak) => {
                let peak = peak.max(bass);
                self.rising = None;
                let strongest = self.recent.iter().fold(0.0f32, |a, &b| a.max(b));
                out = Some(if strongest > 0.0 { peak / strongest } else { 1.0 });
                self.recent = [self.recent[1], self.recent[2], peak];
            }
            None if !self.blocked && bass > threshold && self.last.is_none_or(|l| t - l >= REFRACTORY) => {
                self.rising = Some(bass);
                self.blocked = true;
                self.last = Some(t);
            }
            None => self.blocked &= bass > threshold,
        }
        self.mean += (bass - self.mean) * MEAN_K;
        out
    }
}

/// Loudness 0..1: `rms` against `peak`, the loudest level of the last ~10 s
/// (updated here). 1 = as loud as the music has been lately, whatever the
/// app's volume; silence reads 0.
pub fn loudness(peak: &mut f32, rms: f32) -> f32 {
    let rms = if rms.is_finite() { rms.max(0.0) } else { 0.0 };
    *peak = (*peak * PEAK_FALL).max(rms).max(PEAK_MIN);
    (rms / *peak).min(1.0)
}

/// The tempo (BPM, within `TEMPO_RANGE`) whose beat grid fits the onset
/// times `onsets` (s, ascending) best: every pair of onsets up to 4.5 beats
/// apart votes for the tempos it is a whole number of beats of. A slower
/// tempo sees more pairs, so the true beat beats its multiples; its half
/// misses every odd beat. `None` with fewer than 4 onsets, or when under
/// half the pairs fit.
pub fn tempo(onsets: &[f64]) -> Option<f32> {
    /// Off the grid by this (in beats) still counts a little.
    const TOL: f64 = 0.1;
    if onsets.len() < 4 {
        return None;
    }
    let (lo, hi) = TEMPO_RANGE;
    // (score, pairs considered, period)
    let mut best = (0.0f64, 0u32, 0.0f64);
    for step in 0..=((hi - lo) * 2.0) as u32 {
        let period = 60.0 / f64::from(lo + step as f32 * 0.5);
        let (mut score, mut pairs) = (0.0, 0);
        for (i, &a) in onsets.iter().enumerate() {
            for &b in &onsets[i + 1..] {
                let beats = (b - a) / period;
                if beats > 4.5 {
                    break;
                }
                pairs += 1;
                if beats >= 0.5 {
                    score += (1.0 - (beats - beats.round()).abs() / TOL).max(0.0);
                }
            }
        }
        if score > best.0 {
            best = (score, pairs, period);
        }
    }
    let (score, pairs, period) = best;
    if score <= 0.0 || score < 0.5 * f64::from(pairs) {
        return None;
    }
    // Least-squares period over the pairs that fit, finer than the 0.5 BPM search.
    let (mut num, mut den) = (0.0, 0.0);
    for (i, &a) in onsets.iter().enumerate() {
        for &b in &onsets[i + 1..] {
            let beats = (b - a) / period;
            if beats > 4.5 {
                break;
            }
            let k = beats.round();
            if k >= 1.0 && (beats - k).abs() < TOL {
                num += (b - a) * k;
                den += k * k;
            }
        }
    }
    let bpm = (60.0 * den / num) as f32;
    bpm.is_finite().then(|| bpm.clamp(lo, hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;
    /// One capture frame (60/s).
    const HOP: usize = 800;

    fn xorshift(seed: &mut u32) -> f32 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        *seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn sine(hz: f32, amplitude: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| amplitude * (2.0 * PI * hz * i as f32 / RATE as f32).sin()).collect()
    }

    /// `secs` of a drum loop at `bpm`: a 55 Hz kick (60 ms decay) on every
    /// beat, `bassline` (a held 70 Hz note) and white-noise hats on the
    /// off-beats. Returns the samples and the kick times.
    fn track(bpm: f64, secs: f64, bassline: f32, seed: u32) -> (Vec<f32>, Vec<f64>) {
        let n = (secs * f64::from(RATE)) as usize;
        let beat = 60.0 / bpm;
        let mut seed = seed;
        let kicks = (0..).map(|k| k as f64 * beat).take_while(|&t| t < secs).collect();
        let samples = (0..n)
            .map(|i| {
                let t = i as f64 / f64::from(RATE);
                let since = t.rem_euclid(beat);
                let kick = 0.8 * (-since / 0.06).exp() as f32 * (2.0 * PI * 55.0 * since as f32).sin();
                let off = (t + beat / 2.0).rem_euclid(beat);
                let hat = 0.2 * (-off / 0.02).exp() as f32 * xorshift(&mut seed);
                let bass = bassline * (2.0 * PI * 70.0 * t as f32).sin();
                kick + hat + bass
            })
            .collect();
        (samples, kicks)
    }

    /// Runs the capture's per-frame analysis: (onset time, strength) and the
    /// last tempo estimate.
    fn listen(samples: &[f32]) -> (Vec<(f64, f32)>, Option<f32>) {
        let mut onsets = Onsets::default();
        let (mut out, mut times, mut bpm) = (vec![], vec![], None);
        for end in (HOP..=samples.len()).step_by(HOP) {
            let t = end as f64 / f64::from(RATE);
            if let Some(s) = onsets.push(t, bass(&samples[..end], RATE)) {
                out.push((t, s));
                times.retain(|&b| t - b < 8.0);
                times.push(t);
                bpm = tempo(&times).or(bpm);
            }
        }
        (out, bpm)
    }

    #[test]
    fn bass_hears_low_notes_only() {
        let low = bass(&sine(60.0, 0.5, 4096), RATE);
        assert!((low - 0.5 / 2.0f32.sqrt()).abs() < 0.08, "{low}");
        assert!(bass(&sine(5000.0, 0.5, 4096), RATE) < 0.005);
        assert!(bass(&sine(1000.0, 0.5, 4096), RATE) < 0.05);
        assert_eq!(bass(&[], RATE), 0.0);
        assert_eq!(bass(&[0.0; 4096], RATE), 0.0);
        assert!(bass(&[f32::NAN; 2048], RATE).is_finite());
    }

    #[test]
    fn click_tracks_give_one_onset_per_kick() {
        for (bpm, bassline) in [(90.0, 0.0), (120.0, 0.0), (128.0, 0.25), (150.0, 0.25), (174.0, 0.0)] {
            let (samples, kicks) = track(bpm, 12.0, bassline, 3);
            let (onsets, _) = listen(&samples);
            // After a 1 s warm-up of the running mean (capture starting mid-song).
            let onsets: Vec<_> = onsets.into_iter().filter(|o| o.0 > 1.0).collect();
            let kicks: Vec<f64> = kicks.into_iter().filter(|&k| k > 1.0 - 0.05).collect();
            assert!((onsets.len() as i64 - kicks.len() as i64).abs() <= 1, "{bpm}: {} onsets, {} kicks", onsets.len(), kicks.len());
            // Each onset lands just after its kick: the window, then a frame or two.
            for &(t, _) in &onsets {
                let lag = kicks.iter().map(|k| t - k).filter(|d| *d >= 0.0).fold(f64::MAX, f64::min);
                assert!(lag < 0.07, "{bpm}: onset {t} lags {lag}");
            }
        }
    }

    #[test]
    fn silence_and_steady_sounds_give_no_onset() {
        assert!(listen(&vec![0.0; RATE as usize * 5]).0.is_empty());
        assert!(listen(&sine(70.0, 0.5, RATE as usize * 5)).0.len() <= 1, "a held bass note is one onset at most");
        let mut seed = 9;
        let noise: Vec<f32> = (0..RATE as usize * 10).map(|_| 0.5 * xorshift(&mut seed)).collect();
        let (onsets, _) = listen(&noise);
        assert!(onsets.len() <= 10, "white noise: {} onsets in 10 s", onsets.len());
    }

    #[test]
    fn strength_marks_the_louder_kicks() {
        // Every 4th kick twice as loud.
        let beat = 0.5;
        let samples: Vec<f32> = (0..RATE as usize * 8)
            .map(|i| {
                let t = i as f64 / f64::from(RATE);
                let since = t.rem_euclid(beat);
                let amp = if (t / beat).floor() as i64 % 4 == 3 { 0.8 } else { 0.4 };
                amp * (-since / 0.06).exp() as f32 * (2.0 * PI * 55.0 * since as f32).sin()
            })
            .collect();
        let (onsets, _) = listen(&samples);
        assert!(onsets.len() >= 15);
        for &(t, s) in onsets.iter().skip(4) {
            let loud = ((t - 0.03) / beat).floor() as i64 % 4 == 3;
            assert_eq!(s >= 1.0, loud, "onset at {t}: strength {s}");
        }
    }

    #[test]
    fn click_tracks_give_their_tempo() {
        for (bpm, bassline) in [(84.0, 0.0), (100.0, 0.25), (120.0, 0.0), (124.0, 0.25), (140.0, 0.0), (172.0, 0.0)] {
            let (samples, _) = track(bpm, 10.0, bassline, 5);
            let (_, found) = listen(&samples);
            let found = found.unwrap_or(0.0);
            assert!((f64::from(found) - bpm).abs() < 1.0, "{bpm} BPM read as {found}");
        }
    }

    #[test]
    fn tempo_from_onset_times() {
        let grid = |bpm: f64, n: usize, jitter: f64| -> Vec<f64> {
            let mut seed = 21;
            (0..n).map(|i| i as f64 * 60.0 / bpm + jitter * f64::from(xorshift(&mut seed))).collect()
        };
        assert_eq!(tempo(&grid(120.0, 3, 0.0)), None, "too few");
        for bpm in [80.0, 96.0, 120.0, 133.0, 160.0, 180.0] {
            let found = tempo(&grid(bpm, 16, 0.008)).unwrap();
            assert!((f64::from(found) - bpm).abs() < 1.0, "{bpm}: {found}");
        }
        // Kicks on beats 1 and 3 only, plus an off-beat ghost note: still 140.
        let mut half: Vec<f64> = grid(70.0, 12, 0.0);
        half.push(half[3] + 60.0 / 140.0 * 1.5);
        half.sort_by(f64::total_cmp);
        let found = tempo(&half).unwrap();
        assert!((found - 140.0).abs() < 1.0, "{found}");
        // Random onset times: no beat.
        let mut seed = 5;
        let mut t = 0.0;
        let random: Vec<f64> = (0..20)
            .map(|_| {
                t += 0.15 + 0.6 * f64::from(xorshift(&mut seed).abs());
                t
            })
            .collect();
        assert_eq!(tempo(&random), None, "{:?}", tempo(&random));
    }

    #[test]
    fn tempo_is_never_a_non_finite_value() {
        // Onsets that arrive together (a stall): no pair spans a beat.
        assert_eq!(tempo(&[5.0, 5.000_001, 5.000_002, 5.000_003, 5.000_004]), None);
        assert_eq!(tempo(&[1.0; 8]), None);
        // Mixed with a real grid: whatever comes out is finite and in range.
        let mut times: Vec<f64> = (0..8).map(|i| i as f64 * 0.5).collect();
        times.extend([4.0, 4.000_001, 4.000_002]);
        let found = tempo(&times);
        assert!(found.is_none_or(|b| b.is_finite() && (TEMPO_RANGE.0..=TEMPO_RANGE.1).contains(&b)), "{found:?}");
    }

    #[test]
    fn loudness_is_relative_to_the_recent_peak() {
        let mut peak = 0.0;
        assert_eq!(loudness(&mut peak, 0.0), 0.0);
        assert_eq!(loudness(&mut peak, 0.3), 1.0);
        let half = loudness(&mut peak, 0.15);
        assert!((half - 0.5).abs() < 0.01, "{half}");
        // The same music at a lower app volume reads the same once the peak has caught up.
        let mut quiet = 0.0;
        for _ in 0..2000 {
            loudness(&mut quiet, 0.03);
        }
        assert!((loudness(&mut quiet, 0.015) - 0.5).abs() < 0.01);
        assert_eq!(loudness(&mut peak, f32::NAN), 0.0);
    }
}
