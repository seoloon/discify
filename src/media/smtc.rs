use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionMediaProperties as Props,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    GlobalSystemMediaTransportControlsSessionTimelineProperties as Timeline,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::RuntimeType;

use super::filter::source_of;
use super::{Command, Snapshot, Source, Track};
use crate::error::Result;

#[derive(Clone, Copy)]
enum Msg {
    Sessions,
    Refresh,
    Cmd(Command),
}

/// Inbox of the media thread; set once by `spawn`, used by `send` from any thread.
static EVENTS: OnceLock<Sender<Msg>> = OnceLock::new();

pub fn spawn(tx: Sender<Snapshot>) {
    let (ev_tx, ev_rx) = mpsc::channel();
    if EVENTS.set(ev_tx.clone()).is_err() {
        eprintln!("media: backend already running");
        return;
    }
    let spawned = std::thread::Builder::new().name("smtc".into()).spawn(move || {
        if let Err(e) = run(&tx, &ev_tx, &ev_rx) {
            eprintln!("media: backend stopped: {e}");
        }
    });
    if let Err(e) = spawned {
        eprintln!("media: cannot start thread: {e}");
    }
}

pub fn send(cmd: Command) {
    match EVENTS.get() {
        Some(ev) => {
            let _ = ev.send(Msg::Cmd(cmd));
        }
        None => eprintln!("media: {cmd:?} sent before spawn"),
    }
}

fn run(tx: &Sender<Snapshot>, ev_tx: &Sender<Msg>, ev_rx: &Receiver<Msg>) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let manager = Manager::RequestAsync()?.join()?;
    manager.SessionsChanged(&notify(ev_tx, Msg::Sessions))?;
    manager.CurrentSessionChanged(&notify(ev_tx, Msg::Refresh))?;
    let mut state = State::default();
    let _ = ev_tx.send(Msg::Sessions);
    while let Ok(first) = ev_rx.recv() {
        // Coalesce event bursts into one rebuild.
        let (mut resubscribe, mut refresh) = (false, false);
        for msg in std::iter::once(first).chain(ev_rx.try_iter()) {
            match msg {
                Msg::Sessions => (resubscribe, refresh) = (true, true),
                Msg::Refresh => refresh = true,
                Msg::Cmd(cmd) => state.command(cmd),
            }
        }
        if resubscribe {
            state.resubscribe(&manager, ev_tx);
        }
        if refresh && tx.send(state.snapshot()).is_err() {
            break;
        }
    }
    Ok(())
}

fn notify<S: RuntimeType + 'static, A: RuntimeType + 'static>(ev: &Sender<Msg>, msg: Msg) -> TypedEventHandler<S, A> {
    let ev = ev.clone();
    TypedEventHandler::new(move |_, _| {
        let _ = ev.send(msg);
        Ok(())
    })
}

struct Sub {
    session: Session,
    aumid: String,
    source: Source,
    tokens: [i64; 3],
}

#[derive(Default)]
struct State {
    subs: Vec<Sub>,
    playing_since: HashMap<String, Instant>,
    selected: Option<String>,
    /// (title, artist, album) -> cover bytes; thumbnails are large, read once per track.
    cover: Option<([String; 3], Vec<u8>)>,
    /// aumid -> resolved pid.
    pid: Option<(String, Option<u32>)>,
}

impl State {
    fn resubscribe(&mut self, manager: &Manager, ev: &Sender<Msg>) {
        for sub in self.subs.drain(..) {
            let [props, playback, timeline] = sub.tokens;
            let _ = sub.session.RemoveMediaPropertiesChanged(props);
            let _ = sub.session.RemovePlaybackInfoChanged(playback);
            let _ = sub.session.RemoveTimelinePropertiesChanged(timeline);
        }
        self.pid = None; // the player may have restarted under a new pid
        let sessions = match manager.GetSessions() {
            Ok(sessions) => sessions,
            Err(e) => return eprintln!("media: cannot list sessions: {e}"),
        };
        for session in sessions {
            let Ok(aumid) = session.SourceAppUserModelId().map(|a| a.to_string()) else { continue };
            let Some(source) = source_of(&aumid) else { continue };
            let tokens = (|| -> Result<[i64; 3]> {
                Ok([
                    session.MediaPropertiesChanged(&notify(ev, Msg::Refresh))?,
                    session.PlaybackInfoChanged(&notify(ev, Msg::Refresh))?,
                    session.TimelinePropertiesChanged(&notify(ev, Msg::Refresh))?,
                ])
            })();
            match tokens {
                Ok(tokens) => self.subs.push(Sub { session, aumid, source, tokens }),
                Err(e) => eprintln!("media: cannot subscribe to {aumid}: {e}"),
            }
        }
    }

    fn snapshot(&mut self) -> Snapshot {
        let now = Instant::now();
        let mut props = Vec::with_capacity(self.subs.len());
        let candidates: Vec<Candidate> = self
            .subs
            .iter()
            .map(|sub| {
                let playing = sub.session.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == Status::Playing);
                let p = sub.session.TryGetMediaPropertiesAsync().and_then(|op| op.join()).ok();
                let has_track = p.as_ref().and_then(|p| p.Title().ok()).is_some_and(|t| !t.is_empty());
                props.push(p);
                let playing_since = if playing {
                    Some(*self.playing_since.entry(sub.aumid.clone()).or_insert(now))
                } else {
                    self.playing_since.remove(&sub.aumid);
                    None
                };
                Candidate { playing_since, has_track }
            })
            .collect();
        let previous = self.selected.as_ref().and_then(|a| self.subs.iter().position(|s| &s.aumid == a));
        let Some(i) = pick_session(&candidates, previous) else {
            return Snapshot { track: None, playing: false, position: Duration::ZERO, position_at: now, source_pid: None, source: None };
        };
        let (session, aumid, source) = (self.subs[i].session.clone(), self.subs[i].aumid.clone(), self.subs[i].source);
        let playing = candidates[i].playing_since.is_some();
        let (position, duration) = session.GetTimelineProperties().map(|tl| timeline(&tl, playing)).unwrap_or_default();
        let position_at = Instant::now();
        let track = props[i].as_ref().and_then(|p| self.track(p, duration));
        let source_pid = match &self.pid {
            Some((a, pid @ Some(_))) if *a == aumid => *pid,
            _ => {
                let pid = find_pid(source);
                self.pid = Some((aumid.clone(), pid));
                pid
            }
        };
        self.selected = Some(aumid);
        Snapshot { track, playing, position, position_at, source_pid, source: Some(source) }
    }

    fn track(&mut self, props: &Props, duration: Duration) -> Option<Track> {
        let text = |s: windows::core::Result<windows::core::HSTRING>| s.map(|s| s.to_string()).unwrap_or_default();
        let (title, artist, album) = (text(props.Title()), text(props.Artist()), text(props.AlbumTitle()));
        if title.is_empty() {
            return None;
        }
        let key = [title.clone(), artist.clone(), album.clone()];
        let cover = match &self.cover {
            Some((k, bytes)) if *k == key => Some(bytes.clone()),
            _ => {
                let bytes = read_cover(props).ok();
                if let Some(bytes) = &bytes {
                    // Players can announce a new track before swapping its thumbnail: an identical
                    // cover on a different album is likely stale, so don't cache it (re-read next event).
                    if self.cover.as_ref().is_none_or(|(k, old)| k[2] == album || old != bytes) {
                        self.cover = Some((key, bytes.clone()));
                    }
                }
                bytes
            }
        };
        Some(Track { title, artist, album, cover, duration })
    }

    fn command(&self, cmd: Command) {
        let Some(sub) = self.selected.as_ref().and_then(|a| self.subs.iter().find(|s| &s.aumid == a)) else {
            return eprintln!("media: no session for {cmd:?}");
        };
        let s = &sub.session;
        let op = match cmd {
            Command::Play => s.TryPlayAsync(),
            Command::Pause => s.TryPauseAsync(),
            Command::Next => s.TrySkipNextAsync(),
            Command::Previous => s.TrySkipPreviousAsync(),
            Command::Seek(to) => s.TryChangePlaybackPositionAsync((to.as_nanos() / 100) as i64),
        };
        match op.and_then(|op| op.join()) {
            Ok(true) => {}
            Ok(false) => eprintln!("media: {cmd:?} refused by {}", sub.aumid),
            Err(e) => eprintln!("media: {cmd:?} failed: {e}"),
        }
    }
}

fn read_cover(props: &Props) -> Result<Vec<u8>> {
    let stream = props.Thumbnail()?.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

/// (position, duration); position is extrapolated to now from `LastUpdatedTime` while playing.
fn timeline(tl: &Timeline, playing: bool) -> (Duration, Duration) {
    let ticks = |t: windows::core::Result<windows::Foundation::TimeSpan>| t.map_or(0, |t| t.Duration);
    let duration = (ticks(tl.EndTime()) - ticks(tl.StartTime())).max(0);
    let mut position = ticks(tl.Position());
    let updated = tl.LastUpdatedTime().map_or(0, |d| d.UniversalTime);
    if playing && updated > 0 {
        position += (now_ticks() - updated).max(0);
    }
    if duration > 0 {
        position = position.min(duration);
    }
    (from_ticks(position), from_ticks(duration))
}

fn from_ticks(ticks: i64) -> Duration {
    Duration::from_nanos(ticks.max(0) as u64 * 100)
}

/// Now as a WinRT DateTime: 100 ns ticks since 1601-01-01.
fn now_ticks() -> i64 {
    const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
    let since_unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (since_unix.as_nanos() / 100) as i64 + UNIX_EPOCH_TICKS
}

/// Root process of the player (its parent is not another instance of the same exe).
fn find_pid(source: Source) -> Option<u32> {
    let exes: &[&str] = match source {
        Source::Spotify => &["spotify.exe"],
        Source::Deezer => &["deezer.exe"],
        Source::AppleMusic => &["applemusic.exe"],
        Source::YouTubeMusic => &["youtube music.exe", "youtube-music.exe"],
    };
    let mut matches = Vec::new(); // (pid, parent pid)
    unsafe {
        let snap = match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            Ok(snap) => snap,
            Err(e) => {
                eprintln!("media: process snapshot failed: {e}");
                return None;
            }
        };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut next = Process32FirstW(snap, &mut entry);
        while next.is_ok() {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
            if exes.contains(&name.as_str()) {
                matches.push((entry.th32ProcessID, entry.th32ParentProcessID));
            }
            next = Process32NextW(snap, &mut entry);
        }
        let _ = CloseHandle(snap);
    }
    matches.iter().filter(|(_, parent)| !matches.iter().any(|(pid, _)| pid == parent)).map(|(pid, _)| *pid).min()
}

pub(crate) struct Candidate {
    pub playing_since: Option<Instant>,
    pub has_track: bool,
}

/// Most recently started playing session, else the previous pick if it still has a track,
/// else the last session with a track.
pub(crate) fn pick_session(candidates: &[Candidate], previous: Option<usize>) -> Option<usize> {
    let playing = candidates.iter().enumerate().filter_map(|(i, c)| Some((c.playing_since?, i))).max();
    playing
        .map(|(_, i)| i)
        .or_else(|| previous.filter(|&i| candidates.get(i).is_some_and(|c| c.has_track)))
        .or_else(|| candidates.iter().rposition(|c| c.has_track))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(playing_since: Option<Instant>, has_track: bool) -> Candidate {
        Candidate { playing_since, has_track }
    }

    #[test]
    fn prefers_most_recently_started_playing() {
        let t = Instant::now();
        let later = Some(t + Duration::from_secs(1));
        let cands = [c(Some(t), true), c(None, true), c(later, true)];
        assert_eq!(pick_session(&cands, Some(1)), Some(2));
    }

    #[test]
    fn falls_back_to_previous_with_track_then_last_with_track() {
        let cands = [c(None, true), c(None, true), c(None, false)];
        assert_eq!(pick_session(&cands, Some(0)), Some(0));
        assert_eq!(pick_session(&cands, Some(2)), Some(1));
        assert_eq!(pick_session(&cands, None), Some(1));
    }

    #[test]
    fn empty_when_nothing_plays_or_has_track() {
        assert_eq!(pick_session(&[c(None, false)], Some(0)), None);
        assert_eq!(pick_session(&[], None), None);
        assert_eq!(pick_session(&[c(None, true)], Some(5)), Some(0));
    }
}
