use serde::Deserialize;

/// Response body from POST https://accounts.spotify.com/api/token.
/// `refresh_token` is optional because Spotify does not always return a new
/// one on a refresh-token grant — callers must keep the previous one when
/// absent.
#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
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
