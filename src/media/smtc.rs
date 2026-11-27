// SPDX-License-Identifier: GPL-3.0-only
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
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
use super::{Command, Policy, Priority, Snapshot, Source, SourceStatus, Track};
use crate::error::Result;

#[derive(Clone, Copy)]
enum Msg {
    Sessions,
    Refresh,
    /// One-shot: drop the cached cover and read the thumbnail again.
    RecheckCover,
    Cmd(Command),
    /// Unsubscribe and end the thread (`restart`).
    Stop,
}

const COVER_RECHECK_DELAY: Duration = Duration::from_millis(400);

/// Inbox of the current media thread, used by `send` from any thread;
/// replaced by `restart`.
static EVENTS: Mutex<Option<Sender<Msg>>> = Mutex::new(None);
/// Snapshot consumer, set once by `spawn`.
static OUT: OnceLock<Sender<Snapshot>> = OnceLock::new();
static POLICY: Mutex<Policy> = Mutex::new(Policy { enabled: [true; 4], priority: Priority::LatestStarted });

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn spawn(tx: Sender<Snapshot>) {
    if OUT.set(tx).is_err() {
        return eprintln!("media: backend already running");
    }
    start_thread();
}

/// Stop the media thread and start a fresh one (« Recharger le widget »): new
/// session manager, subscriptions and caches; it sends a snapshot right away.
/// shortcut: a thread hung inside a WinRT call is abandoned, not killed.
pub fn restart() {
    if OUT.get().is_none() {
        return eprintln!("media: restart before spawn");
    }
    start_thread();
}

fn start_thread() {
    let Some(tx) = OUT.get().cloned() else { return };
    let (ev_tx, ev_rx) = mpsc::channel();
    if let Some(old) = lock(&EVENTS).replace(ev_tx.clone()) {
        let _ = old.send(Msg::Stop);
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

fn post(msg: Msg) -> bool {
    lock(&EVENTS).as_ref().is_some_and(|ev| ev.send(msg).is_ok())
}

pub fn send(cmd: Command) {
    if !post(Msg::Cmd(cmd)) {
        eprintln!("media: {cmd:?} sent before spawn");
    }
}

/// Apply `Settings.sources` live: the selection is re-evaluated and a fresh
/// snapshot sent at once.
pub fn set_policy(policy: Policy) {
    *lock(&POLICY) = policy;
    post(Msg::Refresh);
}

fn run(tx: &Sender<Snapshot>, ev_tx: &Sender<Msg>, ev_rx: &Receiver<Msg>) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let manager = Manager::RequestAsync()?.join()?;
    let sessions_token = manager.SessionsChanged(&notify(ev_tx, Msg::Sessions))?;
    let current_token = manager.CurrentSessionChanged(&notify(ev_tx, Msg::Refresh))?;
    let mut state = State::default();
    let _ = ev_tx.send(Msg::Sessions);
    let mut last: Option<Snapshot> = None;
    while let Ok(first) = ev_rx.recv() {
        // Coalesce event bursts into one rebuild.
        let (mut resubscribe, mut refresh, mut stop) = (false, false, false);
        for msg in std::iter::once(first).chain(ev_rx.try_iter()) {
            match msg {
                Msg::Sessions => (resubscribe, refresh) = (true, true),
                Msg::Refresh => refresh = true,
                Msg::RecheckCover => (state.cover, refresh) = (None, true),
                Msg::Cmd(cmd) => state.command(cmd),
                Msg::Stop => stop = true,
            }
        }
        if stop {
            break;
        }
        if resubscribe {
            state.resubscribe(&manager, ev_tx);
        }
        if !refresh {
            continue;
        }
        let snapshot = state.snapshot();
        if last.as_ref().is_some_and(|last| same_snapshot(last, &snapshot)) {
            continue;
        }
        if tx.send(snapshot.clone()).is_err() {
            break;
        }
        last = Some(snapshot);
    }
    state.unsubscribe();
    let _ = manager.RemoveSessionsChanged(sessions_token);
    let _ = manager.RemoveCurrentSessionChanged(current_token);
    Ok(())
}

/// True when `new` tells consumers nothing new: all fields equal and the position
/// within 250 ms of where `prev` extrapolates to.
fn same_snapshot(prev: &Snapshot, new: &Snapshot) -> bool {
    let mut expected = prev.position;
    if prev.playing {
        expected += new.position_at.saturating_duration_since(prev.position_at);
    }
    prev.track == new.track
        && prev.playing == new.playing
        && prev.source == new.source
        && prev.source_pid == new.source_pid
        && prev.sources == new.sources
        && expected.abs_diff(new.position) < Duration::from_millis(250)
}

fn schedule_cover_recheck() {
    let spawned = std::thread::Builder::new().spawn(|| {
        std::thread::sleep(COVER_RECHECK_DELAY);
        post(Msg::RecheckCover);
    });
    if let Err(e) = spawned {
        eprintln!("media: cannot schedule cover recheck: {e}");
    }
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
    fn unsubscribe(&mut self) {
        for sub in self.subs.drain(..) {
            let [props, playback, timeline] = sub.tokens;
            let _ = sub.session.RemoveMediaPropertiesChanged(props);
            let _ = sub.session.RemovePlaybackInfoChanged(playback);
            let _ = sub.session.RemoveTimelinePropertiesChanged(timeline);
        }
    }

    fn resubscribe(&mut self, manager: &Manager, ev: &Sender<Msg>) {
        self.unsubscribe();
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
        let mut playing = Vec::with_capacity(self.subs.len());
        for sub in &self.subs {
            let is_playing = sub.session.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|s| s == Status::Playing);
            playing.push((sub.aumid.clone(), is_playing));
            props.push(sub.session.TryGetMediaPropertiesAsync().and_then(|op| op.join()).ok());
        }
        let since = update_playing_since(&mut self.playing_since, &playing, now);
        let candidates: Vec<Candidate> = since
            .into_iter()
            .zip(&props)
            .zip(&self.subs)
            .map(|((playing_since, p), sub)| Candidate {
                playing_since,
                has_track: p.as_ref().and_then(|p| p.Title().ok()).is_some_and(|t| !t.is_empty()),
                source: sub.source,
            })
            .collect();
        let policy = *lock(&POLICY);
        let sources = statuses(&candidates, &policy);
        let previous = self.selected.as_ref().and_then(|a| self.subs.iter().position(|s| &s.aumid == a));
        let Some(i) = pick_session(&candidates, previous, &policy) else {
            self.selected = None;
            return Snapshot { track: None, playing: false, position: Duration::ZERO, position_at: now, source_pid: None, source: None, sources };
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
        Snapshot { track, playing, position, position_at, source_pid, source: Some(source), sources }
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
                let bytes = read_cover(props).ok().filter(|b| !b.is_empty());
                if let Some(bytes) = &bytes {
                    if cover_looks_stale(self.cover.as_ref(), &key, bytes) {
                        schedule_cover_recheck();
                    }
                    self.cover = Some((key, bytes.clone()));
                }
                bytes
            }
        };
        let num = |n: windows::core::Result<i32>| n.ok().and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
        Some(Track { title, artist, album, cover, duration, number: num(props.TrackNumber()), count: num(props.AlbumTrackCount()) })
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
            Command::Seek(to) => s.TryChangePlaybackPositionAsync(i64::try_from(to.as_nanos() / 100).unwrap_or(i64::MAX)),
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
    let duration = ticks(tl.EndTime()).saturating_sub(ticks(tl.StartTime())).max(0);
    let mut position = ticks(tl.Position());
    let updated = tl.LastUpdatedTime().map_or(0, |d| d.UniversalTime);
    if playing && updated > 0 {
        position = position.saturating_add(now_ticks().saturating_sub(updated).max(0));
    }
    if duration > 0 {
        position = position.min(duration);
    }
    (from_ticks(position), from_ticks(duration))
}

fn from_ticks(ticks: i64) -> Duration {
    Duration::from_nanos((ticks.max(0) as u64).saturating_mul(100))
}

/// Now as a WinRT DateTime: 100 ns ticks since 1601-01-01.
fn now_ticks() -> i64 {
    const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
    let since_unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    i64::try_from(since_unix.as_nanos() / 100).unwrap_or(i64::MAX).saturating_add(UNIX_EPOCH_TICKS)
}

/// Players can announce the next track before swapping its thumbnail. Identical bytes on a
/// different album look stale, so the caller re-reads once after a delay. Shared album art is
/// still expected within one album.
fn cover_looks_stale(prev: Option<&([String; 3], Vec<u8>)>, key: &[String; 3], bytes: &[u8]) -> bool {
    prev.is_some_and(|(k, b)| k[2] != key[2] && b == bytes)
}

/// Returns when each session (aumid, playing) started playing. Paused and vanished sessions
/// are forgotten, so a relaunched or resumed player gets a fresh timestamp.
fn update_playing_since(since: &mut HashMap<String, Instant>, sessions: &[(String, bool)], now: Instant) -> Vec<Option<Instant>> {
    since.retain(|a, _| sessions.iter().any(|(s, playing)| s == a && *playing));
    sessions
        .iter()
        .map(|(aumid, playing)| playing.then(|| *since.entry(aumid.clone()).or_insert(now)))
        .collect()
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
    pub source: Source,
}

/// Among enabled sessions: the playing one that ranks first (list order if asked, then the
/// most recently started), else the previous pick if it still has a track, else the last
/// session with a track.
pub(crate) fn pick_session(candidates: &[Candidate], previous: Option<usize>, policy: &Policy) -> Option<usize> {
    let allowed = |i: usize| candidates.get(i).filter(|c| policy.enabled[c.source.index()]);
    let rank = |c: &Candidate| match policy.priority {
        Priority::ListOrder => Source::ALL.len() - c.source.index(),
        Priority::LatestStarted => 0,
    };
    let playing = (0..candidates.len()).filter_map(|i| allowed(i).and_then(|c| Some((rank(c), c.playing_since?, i)))).max();
    playing
        .map(|(_, _, i)| i)
        .or_else(|| previous.filter(|&i| allowed(i).is_some_and(|c| c.has_track)))
        .or_else(|| (0..candidates.len()).rev().find(|&i| allowed(i).is_some_and(|c| c.has_track)))
}

/// Per-app status in list order: disabled apps are `Ignored` whatever they do.
pub(crate) fn statuses(candidates: &[Candidate], policy: &Policy) -> [SourceStatus; 4] {
    Source::ALL.map(|source| {
        let mut sessions = candidates.iter().filter(|c| c.source == source).peekable();
        if !policy.enabled[source.index()] {
            SourceStatus::Ignored
        } else if sessions.peek().is_none() {
            SourceStatus::NotDetected
        } else if sessions.any(|c| c.playing_since.is_some()) {
            SourceStatus::Playing
        } else {
            SourceStatus::Idle
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(playing_since: Option<Instant>, has_track: bool) -> Candidate {
        Candidate { playing_since, has_track, source: Source::Spotify }
    }

    fn cs(source: Source, playing_since: Option<Instant>, has_track: bool) -> Candidate {
        Candidate { playing_since, has_track, source }
    }

    const ALL: Policy = Policy { enabled: [true; 4], priority: Priority::LatestStarted };

    #[test]
    fn disabled_app_is_never_picked_and_reported_ignored() {
        let t = Instant::now();
        let cands = [cs(Source::Spotify, Some(t + Duration::from_secs(1)), true), cs(Source::Deezer, Some(t), true)];
        let no_spotify = Policy { enabled: [false, true, true, true], ..ALL };
        assert_eq!(pick_session(&cands, Some(0), &ALL), Some(0));
        assert_eq!(pick_session(&cands, Some(0), &no_spotify), Some(1));
        // paused fallbacks skip it too
        let paused = [cs(Source::Spotify, None, true)];
        assert_eq!(pick_session(&paused, Some(0), &no_spotify), None);
        use SourceStatus::*;
        assert_eq!(statuses(&cands, &no_spotify), [Ignored, Playing, NotDetected, NotDetected]);
    }

    #[test]
    fn list_order_prefers_earlier_apps_over_recency() {
        let t = Instant::now();
        let s = |i| Some(t + Duration::from_secs(i));
        let cands = [
            cs(Source::YouTubeMusic, s(4), true),
            cs(Source::AppleMusic, s(3), true),
            cs(Source::Deezer, s(1), true),
            cs(Source::Spotify, None, true),
        ];
        let order = Policy { priority: Priority::ListOrder, ..ALL };
        assert_eq!(pick_session(&cands, None, &ALL), Some(0)); // most recent
        assert_eq!(pick_session(&cands, None, &order), Some(2)); // Deezer: Spotify is paused
        let spotify_plays = [cands[0].clone_with(s(5)), cs(Source::Spotify, s(0), true)];
        assert_eq!(pick_session(&spotify_plays, None, &order), Some(1));
    }

    #[test]
    fn policy_change_changes_selection() {
        let t = Instant::now();
        let cands = [cs(Source::Spotify, Some(t), true), cs(Source::Deezer, Some(t + Duration::from_secs(1)), true)];
        let picked = pick_session(&cands, None, &ALL);
        assert_eq!(picked, Some(1));
        let order = Policy { priority: Priority::ListOrder, ..ALL };
        assert_eq!(pick_session(&cands, picked, &order), Some(0));
        let only_deezer_off = Policy { enabled: [true, false, true, true], ..ALL };
        assert_eq!(pick_session(&cands, picked, &only_deezer_off), Some(0));
    }

    #[test]
    fn statuses_report_playing_idle_and_missing_apps() {
        use SourceStatus::*;
        let t = Instant::now();
        let cands = [cs(Source::Deezer, None, true), cs(Source::Spotify, Some(t), true), cs(Source::Deezer, Some(t), false)];
        assert_eq!(statuses(&cands, &ALL), [Playing, Playing, NotDetected, NotDetected]);
        let cands = [cs(Source::Deezer, None, true), cs(Source::YouTubeMusic, None, false)];
        assert_eq!(statuses(&cands, &ALL), [NotDetected, Idle, NotDetected, Idle]);
        assert_eq!(statuses(&[], &Policy { enabled: [false; 4], ..ALL }), [Ignored; 4]);
    }

    impl Candidate {
        fn clone_with(&self, playing_since: Option<Instant>) -> Candidate {
            Candidate { playing_since, has_track: self.has_track, source: self.source }
        }
    }

    #[test]
    fn prefers_most_recently_started_playing() {
        let t = Instant::now();
        let later = Some(t + Duration::from_secs(1));
        let cands = [c(Some(t), true), c(None, true), c(later, true)];
        assert_eq!(pick_session(&cands, Some(1), &ALL), Some(2));
    }

    #[test]
    fn falls_back_to_previous_with_track_then_last_with_track() {
        let cands = [c(None, true), c(None, true), c(None, false)];
        assert_eq!(pick_session(&cands, Some(0), &ALL), Some(0));
        assert_eq!(pick_session(&cands, Some(2), &ALL), Some(1));
        assert_eq!(pick_session(&cands, None, &ALL), Some(1));
    }

    #[test]
    fn relaunched_player_counts_as_most_recently_playing() {
        let mut since = HashMap::new();
        let t = Instant::now();
        let s = |a: &str, p: bool| (a.to_string(), p);
        update_playing_since(&mut since, &[s("A", true)], t);
        update_playing_since(&mut since, &[s("B", true)], t + Duration::from_secs(1)); // A vanished
        let now = update_playing_since(&mut since, &[s("A", true), s("B", true)], t + Duration::from_secs(2));
        let cands = [c(now[0], true), c(now[1], true)];
        assert_eq!(pick_session(&cands, Some(1), &ALL), Some(0));
    }

    #[test]
    fn pausing_resets_playing_since() {
        let mut since = HashMap::new();
        let t = Instant::now();
        update_playing_since(&mut since, &[("A".into(), true)], t);
        assert_eq!(update_playing_since(&mut since, &[("A".into(), false)], t), [None]);
        let later = t + Duration::from_secs(3);
        assert_eq!(update_playing_since(&mut since, &[("A".into(), true)], later), [Some(later)]);
    }

    #[test]
    fn cover_is_suspect_only_when_bytes_repeat_across_albums() {
        let key = |t: &str, al: &str| [t.to_string(), "artist".to_string(), al.to_string()];
        let prev = (key("one", "X"), vec![1, 2, 3]);
        assert!(cover_looks_stale(Some(&prev), &key("two", "Y"), &[1, 2, 3]));
        assert!(!cover_looks_stale(Some(&prev), &key("two", "X"), &[1, 2, 3])); // same album shares art
        assert!(!cover_looks_stale(Some(&prev), &key("two", "Y"), &[9]));
        assert!(!cover_looks_stale(None, &key("two", "Y"), &[1, 2, 3]));
    }

    fn snap(playing: bool, position_ms: u64, at: Instant) -> Snapshot {
        let track = Track { title: "t".into(), artist: "a".into(), album: "al".into(), cover: Some(vec![1]), duration: Duration::from_secs(200), number: 0, count: 0 };
        Snapshot { track: Some(track), playing, position: Duration::from_millis(position_ms), position_at: at, source_pid: Some(1), source: Some(Source::Spotify), sources: [SourceStatus::Playing; 4] }
    }

    #[test]
    fn duplicate_snapshots_are_detected_against_extrapolated_position() {
        let t = Instant::now();
        let later = t + Duration::from_secs(2);
        assert!(same_snapshot(&snap(true, 1000, t), &snap(true, 3100, later)));
        assert!(!same_snapshot(&snap(true, 1000, t), &snap(true, 1000, later))); // seek back
        assert!(same_snapshot(&snap(false, 1000, t), &snap(false, 1100, later)));
        assert!(!same_snapshot(&snap(false, 1000, t), &snap(true, 1000, later)));
        let mut other_cover = snap(false, 1000, later);
        other_cover.track.as_mut().unwrap().cover = Some(vec![2]);
        assert!(!same_snapshot(&snap(false, 1000, t), &other_cover));
    }

    #[test]
    fn tick_conversion_saturates() {
        assert_eq!(from_ticks(-5), Duration::ZERO);
        assert_eq!(from_ticks(i64::MAX), Duration::from_nanos(u64::MAX));
    }

    #[test]
    fn empty_when_nothing_plays_or_has_track() {
        assert_eq!(pick_session(&[c(None, false)], Some(0), &ALL), None);
        assert_eq!(pick_session(&[], None, &ALL), None);
        assert_eq!(pick_session(&[c(None, true)], Some(5), &ALL), Some(0));
    }
}
