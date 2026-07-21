use serde::{Deserialize, Serialize};

/// Response body from POST https://accounts.spotify.com/api/token.
/// `refresh_token` is optional because Spotify does not always return a new
/// one on a refresh-token grant — callers must keep the previous one when
/// absent.
#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    #[allow(dead_code)] // part of the token endpoint's response shape, unused today
    pub token_type: String,
    pub scope: String,
    pub expires_in: i64,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyTokenError {
    pub error: String,
    #[serde(default)]
    pub error_description: String,
}

/// Response body from GET /v1/me/player (playback control errors use the
/// same `{ "error": { "status", "message" } }` shape).
#[derive(Debug, Deserialize)]
pub struct SpotifyApiError {
    pub error: SpotifyApiErrorBody,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyApiErrorBody {
    #[allow(dead_code)] // kept for completeness/debugging; message is what we surface
    pub status: i32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackState {
    pub device: Device,
    pub repeat_state: String,
    pub shuffle_state: bool,
    pub timestamp: i64,
    pub progress_ms: Option<i64>,
    pub is_playing: bool,
    pub item: Option<Track>,
    #[serde(default)]
    pub currently_playing_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Option<String>,
    pub is_active: bool,
    #[serde(default)]
    pub is_private_session: bool,
    #[serde(default)]
    pub is_restricted: bool,
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: String,
    pub volume_percent: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: Option<String>,
    pub name: String,
    pub artists: Vec<Artist>,
    pub album: Album,
    pub duration_ms: i64,
    pub uri: String,
    #[serde(default)]
    pub is_local: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub name: String,
    pub images: Vec<Image>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub url: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
}
