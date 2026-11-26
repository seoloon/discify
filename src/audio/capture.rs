//! WASAPI process loopback (Windows 10 2004+): captures what the playing app
//! and its child processes render, event-driven, float32. Never panics: no
//! pid or any failure decays the bands to flat.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, E_NOINTERFACE, ERROR_TIMEOUT, HANDLE};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVEFORMATEX,
};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0};
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{IUnknown, Interface, Ref, implement};

use super::Waveform;
use super::analysis::{self, WINDOW};
use super::onset::{self, Onsets};

const RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
/// ~60 frames per second.
const FRAME: Duration = Duration::from_millis(16);
/// After a failed attach, retry the same pid this much later.
const RETRY: Duration = Duration::from_secs(2);
const ACTIVATE_TIMEOUT: Duration = Duration::from_secs(2);
/// No packet for this long while attached reads as silence.
const STALE: Duration = Duration::from_millis(100);
/// `analysis::agc` level on attach: typical music, so the first frames are sane.
const AGC_START: f32 = 0.1;
/// Onsets this recent feed the tempo estimate (s).
const TEMPO_MEMORY: f64 = 8.0;

/// See `listening`.
static LISTENING: AtomicBool = AtomicBool::new(false);

/// The capture is attached to the source app and has heard it since it was
/// attached: silence from it is real silence. Otherwise (no capture, failed
/// attach, or the app renders its sound elsewhere) Funky Mode keeps its own clock.
pub fn listening() -> bool {
    LISTENING.load(Ordering::Relaxed)
}

/// Start the capture thread. Send `Some(pid)` to capture that process tree
/// (a different pid re-attaches), `None` to stop. `out` gets ~60 frames per
/// second while capturing sound, then a decay to a final flat frame; nothing
/// while idle or silent.
/// The thread ends when either channel is closed.
pub fn spawn(pid_rx: Receiver<Option<u32>>, out: Sender<Waveform>) {
    if let Err(e) = std::thread::Builder::new().name("audio".into()).spawn(move || run(pid_rx, out)) {
        eprintln!("audio: cannot start capture thread: {e}");
    }
}

fn run(pid_rx: Receiver<Option<u32>>, out: Sender<Waveform>) {
    // S_FALSE / already-initialised is fine; a real failure shows up as activation errors.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut want: Option<u32> = None;
    // The pid `cap` belongs to (or failed for): a change re-attaches at once.
    let mut attached: Option<u32> = None;
    let mut cap: Option<Capture> = None;
    let mut retry_at = Instant::now();
    let mut samples = vec![0.0f32; WINDOW];
    let mut last_packet = Instant::now();
    // Per source app, kept across pause/resume (`None` in between): the AGC
    // level, the loudness peak, whether it was heard, its onsets.
    let mut source: Option<u32> = None;
    let mut loudness = AGC_START;
    let mut peak = 0.0f32;
    let mut heard = false;
    let mut onsets = Onsets::default();
    let mut beats: Vec<f64> = Vec::new();
    let start = Instant::now();
    let mut scaled = vec![0.0f32; WINDOW];
    let mut wave = Waveform::FLAT;
    let mut next_frame = Instant::now();
    loop {
        // Wait: for audio, for the decay's next frame, or (flat) for a new pid / retry.
        let until = |t: Instant| t.saturating_duration_since(Instant::now());
        let msg = if let Some(c) = &cap {
            c.wait(until(next_frame));
            pid_rx.try_recv().map_err(|e| e == TryRecvError::Disconnected)
        } else if wave != Waveform::FLAT {
            pid_rx.recv_timeout(until(next_frame)).map_err(|e| e == RecvTimeoutError::Disconnected)
        } else if want.is_some() {
            pid_rx.recv_timeout(until(retry_at)).map_err(|e| e == RecvTimeoutError::Disconnected)
        } else {
            pid_rx.recv().map_err(|_| true)
        };
        match msg {
            Ok(pid) => want = pid_rx.try_iter().last().unwrap_or(pid),
            Err(true) => return,
            Err(false) => {}
        }

        if attached != want {
            cap = None;
            attached = want;
            retry_at = Instant::now();
            samples.fill(0.0); // never show the previous app's audio
            if want.is_some() && want != source {
                source = want;
                (loudness, peak, heard, onsets) = (AGC_START, 0.0, false, Onsets::default());
                beats.clear();
            }
        }
        if let Some(pid) = want.filter(|_| cap.is_none() && Instant::now() >= retry_at) {
            match Capture::open(pid) {
                Ok(c) => cap = Some(c),
                Err(e) => {
                    eprintln!("audio: cannot capture pid {pid}: {e}");
                    retry_at = Instant::now() + RETRY;
                }
            }
        }
        if let Some(c) = &cap {
            match c.read(&mut samples) {
                Ok(0) if last_packet.elapsed() > STALE => samples.fill(0.0), // app went quiet without silent packets
                Ok(0) => {}
                Ok(_) => last_packet = Instant::now(),
                Err(e) => {
                    eprintln!("audio: capture of pid {} stopped: {e}", attached.unwrap_or_default());
                    cap = None;
                    samples.fill(0.0);
                    retry_at = Instant::now() + RETRY;
                }
            }
        }

        LISTENING.store(cap.is_some() && heard, Ordering::Relaxed);

        let now = Instant::now();
        if now < next_frame || (cap.is_none() && wave == Waveform::FLAT) {
            continue;
        }
        next_frame = (next_frame + FRAME).max(now);
        let (bands, rms, bass) = match cap {
            Some(_) => {
                let gain = analysis::agc(&mut loudness, analysis::rms(&samples));
                for (o, s) in scaled.iter_mut().zip(&samples) {
                    *o = s * gain;
                }
                // `rms` stays the raw level (follows the app's volume).
                (analysis::bands(&scaled, RATE), analysis::rms(&samples[WINDOW - RATE as usize / 60..]), onset::bass(&scaled, RATE))
            }
            None => ([0.0; analysis::BANDS], 0.0, 0.0),
        };
        let was_flat = wave == Waveform::FLAT;
        for (level, target) in wave.bands.iter_mut().zip(bands) {
            analysis::smooth(level, target);
        }
        analysis::smooth(&mut wave.rms, rms);
        heard |= cap.is_some() && wave.rms > 0.0;
        wave.loud = onset::loudness(&mut peak, wave.rms);
        let t = (now - start).as_secs_f64();
        (wave.onset, wave.bpm) = match onsets.push(t, bass) {
            Some(strength) => {
                beats.retain(|&b| t - b < TEMPO_MEMORY);
                beats.push(t);
                (strength, onset::tempo(&beats).unwrap_or(0.0))
            }
            None => (0.0, 0.0),
        };
        if was_flat && wave == Waveform::FLAT {
            continue; // silence: the flat frame was already sent
        }
        if out.send(wave).is_err() {
            return;
        }
    }
}

/// An attached, started process-loopback stream.
struct Capture {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    event: HANDLE,
}

impl Capture {
    fn open(pid: u32) -> windows::core::Result<Capture> {
        unsafe {
            let client = activate(pid)?;
            let block = CHANNELS * 4;
            let format = WAVEFORMATEX {
                wFormatTag: 3, // WAVE_FORMAT_IEEE_FLOAT
                nChannels: CHANNELS,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * block as u32,
                nBlockAlign: block,
                wBitsPerSample: 32,
                cbSize: 0,
            };
            let flags = AUDCLNT_STREAMFLAGS_LOOPBACK
                | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            // 100 ms buffer (in 100 ns units); periodicity must be 0 in shared mode.
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 1_000_000, 0, &format, None)?;
            let capture = client.GetService()?;
            // From here `Drop` closes the event on any error.
            let cap = Capture { event: CreateEventW(None, false, false, None)?, capture, client };
            cap.client.SetEventHandle(cap.event)?;
            cap.client.Start()?;
            Ok(cap)
        }
    }

    fn wait(&self, timeout: Duration) {
        // Rounded up: a sub-millisecond wait truncated to 0 would spin.
        let ms = timeout.as_micros().div_ceil(1000).min(u128::from(u32::MAX - 1)) as u32;
        unsafe { WaitForSingleObject(self.event, ms) };
    }

    /// Append every pending packet, downmixed to mono, to the end of `samples`;
    /// returns the number of frames read.
    fn read(&self, samples: &mut [f32]) -> windows::core::Result<usize> {
        let mut total = 0;
        unsafe {
            while self.capture.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let n = frames as usize;
                let keep = WINDOW.saturating_sub(n);
                samples.copy_within(WINDOW - keep.., 0);
                let tail = &mut samples[keep..];
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    tail.fill(0.0);
                } else {
                    let ch = CHANNELS as usize;
                    // Float32 interleaved, as requested in `open` (AUTOCONVERTPCM).
                    let packet = std::slice::from_raw_parts(data as *const f32, n * ch);
                    let frames = packet.chunks_exact(ch).skip(n - tail.len());
                    for (s, f) in tail.iter_mut().zip(frames) {
                        *s = f.iter().sum::<f32>() / ch as f32;
                    }
                }
                self.capture.ReleaseBuffer(frames)?;
                total += n;
            }
        }
        Ok(total)
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.event);
        }
    }
}

/// `ActivateAudioInterfaceAsync` on the process-loopback virtual device,
/// waited for synchronously.
unsafe fn activate(pid: u32) -> windows::core::Result<IAudioClient> {
    #[implement(IActivateAudioInterfaceCompletionHandler)]
    struct Done(Sender<windows::core::Result<IUnknown>>);

    impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
        fn ActivateCompleted(&self, op: Ref<'_, IActivateAudioInterfaceAsyncOperation>) -> windows::core::Result<()> {
            let result = op.ok().and_then(|op| {
                let (mut hr, mut unknown) = (windows::core::HRESULT::default(), None);
                unsafe { op.GetActivateResult(&mut hr, &mut unknown)? };
                hr.ok()?;
                unknown.ok_or_else(|| windows::core::Error::from_hresult(E_NOINTERFACE))
            });
            let _ = self.0.send(result);
            Ok(())
        }
    }

    let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    // VT_BLOB borrowing `params`: ManuallyDrop, as `PROPVARIANT`'s Drop would
    // PropVariantClear it (CoTaskMemFree of a stack pointer: heap corruption).
    let prop = std::mem::ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB {
                        cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                        pBlobData: &mut params as *mut _ as *mut u8,
                    },
                },
                ..Default::default()
            }),
        },
    });
    let (tx, rx) = mpsc::channel();
    let handler: IActivateAudioInterfaceCompletionHandler = Done(tx).into();
    unsafe { ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*prop), &handler)? };
    let unknown = rx
        .recv_timeout(ACTIVATE_TIMEOUT)
        .map_err(|_| windows::core::Error::from_hresult(ERROR_TIMEOUT.to_hresult()))??;
    unknown.cast()
}
