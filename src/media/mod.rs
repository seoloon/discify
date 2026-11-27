// SPDX-License-Identifier: GPL-3.0-only
use std::time::{Duration, Instant};

pub mod filter;
mod smtc;

pub use smtc::{restart, send, set_policy, spawn};

/// Allowed players, in list order (`Policy::enabled` and `Priority::ListOrder`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Spotify,
    Deezer,
    AppleMusic,
    YouTubeMusic,
}

impl Source {
    pub const ALL: [Source; 4] = [Source::Spotify, Source::Deezer, Source::AppleMusic, Source::YouTubeMusic];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Source::Spotify => "Spotify",
            Source::Deezer => "Deezer",
            Source::AppleMusic => "Apple Music",
            Source::YouTubeMusic => "YouTube Music",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    /// The most recently started player wins.
    #[default]
    LatestStarted,
    /// Spotify > Deezer > Apple Music > YouTube Music.
    ListOrder,
}

/// Which players may be shown (`Settings.sources`), applied live by `set_policy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub enabled: [bool; 4],
    pub priority: Priority,
}

impl Default for Policy {
    fn default() -> Self {
        Self { enabled: [true; 4], priority: Priority::LatestStarted }
    }
}

/// Per-app state for the settings window (indexed like `Source::ALL`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceStatus {
    /// « En lecture »
    Playing,
    /// « Inactif »: has a session, not playing.
    Idle,
    /// « Non détecté »: no session.
    #[default]
    NotDetected,
    /// « Ignorée »: disabled in the settings.
    Ignored,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<Vec<u8>>,
    pub duration: Duration,
    /// SMTC `TrackNumber` / `AlbumTrackCount`; 0 when the player gives none.
    pub number: u32,
    pub count: u32,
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
    pub sources: [SourceStatus; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Pause,
    Next,
    Previous,
    Seek(Duration),
}
