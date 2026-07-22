use reqwest::header::CONTENT_LENGTH;
use reqwest::{Method, StatusCode};

use crate::errors::{AppError, AppResult};
use crate::spotify::auth;
use crate::spotify::models::{Device, PlaybackState, SpotifyApiError};
use crate::spotify::rate_limit;

const API_BASE: &str = "https://api.spotify.com/v1";

async fn authorized_request(
    client_id: &str,
    method: Method,
    path: &str,
    query: &[(&str, String)],
) -> AppResult<reqwest::Response> {
    let http = rate_limit::http_client();
    let url = format!("{API_BASE}{path}");
    let access_token = auth::valid_access_token(client_id).await?;

    // Spotify's API sits behind a proxy that rejects POST/PUT requests with
    // no Content-Length header — a 411 Length Required for every control
    // endpoint (play/pause/next/etc. all send no JSON payload). reqwest
    // doesn't materialize a Content-Length for an empty/absent body on its
    // own (confirmed: .body(Vec::new()) alone does *not* add the header),
    // so it's set explicitly. Harmless on GET requests too, hence applied
    // unconditionally rather than per-method.
    let resp = rate_limit::with_backoff(|| {
        http.request(method.clone(), &url)
            .bearer_auth(&access_token)
            .query(query)
            .header(CONTENT_LENGTH, "0")
            .body(Vec::new())
            .send()
    })
    .await?;

    if resp.status() != StatusCode::UNAUTHORIZED {
        return Ok(resp);
    }

    // The cached token looked unexpired but Spotify rejected it anyway
    // (e.g. revoked externally) — force one refresh and retry once.
    let access_token = auth::force_refresh(client_id).await?;
    let retried = rate_limit::with_backoff(|| {
        http.request(method.clone(), &url)
            .bearer_auth(&access_token)
            .query(query)
            .header(CONTENT_LENGTH, "0")
            .body(Vec::new())
            .send()
    })
    .await?;

    if retried.status() == StatusCode::UNAUTHORIZED {
        // A fresh refresh still didn't satisfy Spotify (e.g. the refresh
        // token itself was revoked). Returning this 401 up the chain as-is
        // previously left the app claiming to be connected while every
        // call failed with Spotify's own confusing wording (e.g. "Access
        // token missing") forever. Clear the unusable stored credentials
        // so the next auth check correctly reports "disconnected" instead.
        let _ = auth::logout();
        return Err(AppError::Auth(
            "Session Spotify expirée ou révoquée — reconnectez-vous depuis les paramètres.".into(),
        ));
    }

    Ok(retried)
}

async fn map_error(resp: reqwest::Response) -> AppError {
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    let message = serde_json::from_str::<SpotifyApiError>(&body)
        .map(|e| e.error.message)
        .unwrap_or(body);
    match status {
        StatusCode::FORBIDDEN => AppError::Spotify(format!(
            "Action refusée par Spotify (compte Premium requis ou action non autorisée) : {message}"
        )),
        StatusCode::NOT_FOUND => {
            AppError::Spotify(format!("Aucun appareil Spotify actif : {message}"))
        }
        _ => AppError::Spotify(format!("Erreur Spotify ({status}) : {message}")),
    }
}

pub async fn get_playback_state(client_id: &str) -> AppResult<Option<PlaybackState>> {
    let resp = authorized_request(client_id, Method::GET, "/me/player", &[]).await?;
    match resp.status() {
        StatusCode::NO_CONTENT => Ok(None),
        StatusCode::OK => {
            let body = resp.text().await?;
            if body.trim().is_empty() {
                return Ok(None);
            }
            serde_json::from_str(&body)
                .map(Some)
                .map_err(|e| AppError::Spotify(format!("Réponse Spotify illisible : {e}")))
        }
        _ => Err(map_error(resp).await),
    }
}

pub async fn get_devices(client_id: &str) -> AppResult<Vec<Device>> {
    #[derive(serde::Deserialize)]
    struct DevicesResponse {
        devices: Vec<Device>,
    }

    let resp = authorized_request(client_id, Method::GET, "/me/player/devices", &[]).await?;
    if resp.status() != StatusCode::OK {
        return Err(map_error(resp).await);
    }
    let body: DevicesResponse = resp.json().await.map_err(AppError::from)?;
    Ok(body.devices)
}

async fn control(
    client_id: &str,
    method: Method,
    path: &str,
    mut query: Vec<(&str, String)>,
    device_id: Option<&str>,
) -> AppResult<()> {
    if let Some(id) = device_id {
        query.push(("device_id", id.to_string()));
    }
    let resp = authorized_request(client_id, method, path, &query).await?;
    match resp.status() {
        StatusCode::NO_CONTENT | StatusCode::OK => Ok(()),
        _ => Err(map_error(resp).await),
    }
}

pub async fn play(client_id: &str, device_id: Option<&str>) -> AppResult<()> {
    control(client_id, Method::PUT, "/me/player/play", vec![], device_id).await
}

pub async fn pause(client_id: &str, device_id: Option<&str>) -> AppResult<()> {
    control(client_id, Method::PUT, "/me/player/pause", vec![], device_id).await
}

pub async fn next(client_id: &str, device_id: Option<&str>) -> AppResult<()> {
    control(client_id, Method::POST, "/me/player/next", vec![], device_id).await
}

pub async fn previous(client_id: &str, device_id: Option<&str>) -> AppResult<()> {
    control(client_id, Method::POST, "/me/player/previous", vec![], device_id).await
}

pub async fn seek(client_id: &str, position_ms: i64, device_id: Option<&str>) -> AppResult<()> {
    control(
        client_id,
        Method::PUT,
        "/me/player/seek",
        vec![("position_ms", position_ms.to_string())],
        device_id,
    )
    .await
}

pub async fn set_volume(client_id: &str, volume_percent: u8, device_id: Option<&str>) -> AppResult<()> {
    control(
        client_id,
        Method::PUT,
        "/me/player/volume",
        vec![("volume_percent", volume_percent.to_string())],
        device_id,
    )
    .await
}

pub async fn set_shuffle(client_id: &str, state: bool, device_id: Option<&str>) -> AppResult<()> {
    control(
        client_id,
        Method::PUT,
        "/me/player/shuffle",
        vec![("state", state.to_string())],
        device_id,
    )
    .await
}

pub async fn set_repeat(client_id: &str, mode: &str, device_id: Option<&str>) -> AppResult<()> {
    control(
        client_id,
        Method::PUT,
        "/me/player/repeat",
        vec![("state", mode.to_string())],
        device_id,
    )
    .await
}

pub async fn transfer_playback(client_id: &str, device_id: &str, play: bool) -> AppResult<()> {
    let http = rate_limit::http_client();
    let url = format!("{API_BASE}/me/player");
    let access_token = auth::valid_access_token(client_id).await?;
    let body = serde_json::json!({ "device_ids": [device_id], "play": play });

    let resp = rate_limit::with_backoff(|| {
        http.put(&url)
            .bearer_auth(&access_token)
            .json(&body)
            .send()
    })
    .await?;

    match resp.status() {
        StatusCode::NO_CONTENT | StatusCode::OK => Ok(()),
        _ => Err(map_error(resp).await),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Spotify's control endpoints (play/pause/next/...) send no JSON
    /// payload, but the proxy in front of the API rejects PUT/POST
    /// requests that have neither a body nor a Content-Length header with
    /// a 411. reqwest does *not* materialize Content-Length on its own for
    /// an empty `.body(Vec::new())` (verified below), so it must be set
    /// explicitly.
    #[test]
    fn empty_body_control_request_has_explicit_content_length_zero() {
        let request = reqwest::Client::new()
            .request(Method::PUT, "https://api.spotify.com/v1/me/player/pause")
            .header(CONTENT_LENGTH, "0")
            .body(Vec::new())
            .build()
            .expect("request should build");

        let content_length = request
            .headers()
            .get(CONTENT_LENGTH)
            .expect("Content-Length header should be present");
        assert_eq!(content_length, "0");
    }

    #[test]
    fn empty_body_alone_does_not_add_a_content_length_header() {
        // The finding that prompted the explicit .header() call above: an
        // empty body by itself isn't enough, reqwest leaves the header out.
        let request = reqwest::Client::new()
            .request(Method::PUT, "https://api.spotify.com/v1/me/player/pause")
            .body(Vec::new())
            .build()
            .expect("request should build");

        assert!(request.headers().get(CONTENT_LENGTH).is_none());
    }

    #[test]
    fn request_without_an_explicit_body_has_no_content_length_header() {
        // Documents the actual bug: this is what every control() call did
        // before the fix, and it's what triggered Spotify's 411.
        let request = reqwest::Client::new()
            .request(Method::PUT, "https://api.spotify.com/v1/me/player/pause")
            .build()
            .expect("request should build");

        assert!(request.headers().get(reqwest::header::CONTENT_LENGTH).is_none());
    }
}
