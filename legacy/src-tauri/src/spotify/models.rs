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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_playback_state_with_a_playing_track() {
        let json = r#"{
            "device": {"id":"d1","is_active":true,"is_private_session":false,"is_restricted":false,"name":"My Speaker","type":"Speaker","volume_percent":80},
            "repeat_state":"off","shuffle_state":false,"timestamp":123,"progress_ms":5000,"is_playing":true,
            "item": {"id":"t1","name":"Song","artists":[{"name":"Artist"}],"album":{"name":"Album","images":[{"url":"http://x","width":300,"height":300}]},"duration_ms":200000,"uri":"spotify:track:t1","is_local":false},
            "currently_playing_type":"track"
        }"#;
        let state: PlaybackState = serde_json::from_str(json).expect("should parse");
        assert_eq!(state.device.device_type, "Speaker");
        assert!(state.is_playing);
        assert_eq!(state.item.unwrap().name, "Song");
    }

    #[test]
    fn parses_playback_state_with_no_active_item() {
        // Spotify returns this shape when a device is active but nothing
        // is queued/playing.
        let json = r#"{
            "device": {"id":null,"is_active":false,"is_private_session":false,"is_restricted":false,"name":"","type":"Unknown","volume_percent":null},
            "repeat_state":"off","shuffle_state":false,"timestamp":0,"progress_ms":null,"is_playing":false,
            "item": null
        }"#;
        let state: PlaybackState = serde_json::from_str(json).expect("should parse");
        assert!(state.item.is_none());
        assert!(state.device.id.is_none());
    }

    #[test]
    fn missing_optional_fields_fall_back_to_defaults() {
        // currently_playing_type, is_private_session, is_restricted, is_local
        // are all `#[serde(default)]` — a response omitting them must still parse.
        let json = r#"{
            "device": {"id":"d1","is_active":true,"name":"Speaker","type":"Speaker","volume_percent":50},
            "repeat_state":"off","shuffle_state":false,"timestamp":0,"progress_ms":0,"is_playing":true,
            "item": {"id":"t1","name":"Song","artists":[],"album":{"name":"Album","images":[]},"duration_ms":1000,"uri":"spotify:track:t1"}
        }"#;
        let state: PlaybackState = serde_json::from_str(json).expect("should parse");
        assert_eq!(state.currently_playing_type, "");
        assert!(!state.device.is_private_session);
        assert!(!state.item.unwrap().is_local);
    }

    #[test]
    fn parses_token_error_response() {
        let json = r#"{"error":"invalid_grant","error_description":"Authorization code expired"}"#;
        let err: SpotifyTokenError = serde_json::from_str(json).expect("should parse");
        assert_eq!(err.error, "invalid_grant");
        assert_eq!(err.error_description, "Authorization code expired");
    }

    #[test]
    fn parses_api_error_response_for_no_active_device() {
        let json = r#"{"error":{"status":404,"message":"NO_ACTIVE_DEVICE"}}"#;
        let err: SpotifyApiError = serde_json::from_str(json).expect("should parse");
        assert_eq!(err.error.status, 404);
        assert_eq!(err.error.message, "NO_ACTIVE_DEVICE");
    }
}
