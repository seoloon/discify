use std::time::{Duration, Instant};

pub mod filter;
mod smtc;

pub use smtc::{send, spawn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Spotify,
    Deezer,
    AppleMusic,
    YouTubeMusic,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<Vec<u8>>,
    pub duration: Duration,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub track: Option<Track>,
    pub playing: bool,
    /// Valid at `position_at`; consumers extrapolate while `playing`.
    pub position: Duration,
    pub position_at: Instant,
    pub source_pid: Option<u32>,
    pub source: Option<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Pause,
    Next,
    Previous,
    Seek(Duration),
}
