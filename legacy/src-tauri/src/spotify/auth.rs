use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::sync::Mutex;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::RngCore;
use sha2::{Digest, Sha256};
use url::Url;

use crate::errors::{AppError, AppResult};
use crate::spotify::models::{SpotifyTokenError, TokenResponse};
use crate::spotify::rate_limit;
use crate::storage::secure_tokens::{self, StoredTokens};

/// Fixed loopback port for the OAuth redirect. Spotify's dashboard validates
/// redirect URIs by exact match, so this can't be a random ephemeral port —
/// the user registers `http://127.0.0.1:<REDIRECT_PORT>/callback` once when
/// creating their Spotify app. See docs/SPOTIFY_SETUP.md.
pub const REDIRECT_PORT: u16 = 41539;

const AUTHORIZE_URL: &str = "https://accounts.spotify.com/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
/// Refresh this many seconds before actual expiry to avoid racing a request
/// against a token that expires mid-flight.
const REFRESH_SKEW_SECONDS: i64 = 60;

pub const SCOPES: &str = "user-read-currently-playing user-read-playback-state user-modify-playback-state";

pub fn redirect_uri() -> String {
    format!("http://127.0.0.1:{REDIRECT_PORT}/callback")
}

fn generate_code_verifier() -> String {
    let mut bytes = [0u8; 64];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn code_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn generate_state() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn build_authorize_url(client_id: &str, challenge: &str, state: &str) -> AppResult<String> {
    let mut url = Url::parse(AUTHORIZE_URL)
        .map_err(|e| AppError::Auth(format!("URL d'autorisation invalide : {e}")))?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", &redirect_uri())
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", challenge)
        .append_pair("state", state)
        .append_pair("scope", SCOPES);
    Ok(url.to_string())
}

struct CallbackResult {
    code: String,
    state: String,
}

const SUCCESS_HTML: &str = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Discify</title></head>\
<body style=\"font-family:system-ui;text-align:center;padding-top:4rem;color:#1db954\">\
<h1>Connexion réussie</h1><p style=\"color:#333\">Vous pouvez fermer cet onglet et revenir à Discify.</p>\
</body></html>";

const ERROR_HTML: &str = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Discify</title></head>\
<body style=\"font-family:system-ui;text-align:center;padding-top:4rem;color:#e22134\">\
<h1>Échec de la connexion</h1><p style=\"color:#333\">Vous pouvez fermer cet onglet et réessayer depuis Discify.</p>\
</body></html>";

/// Blocks the calling (blocking-pool) thread until the browser redirects
/// back with `code`/`state`, or the login timeout elapses.
fn wait_for_callback() -> AppResult<CallbackResult> {
    let server = tiny_http::Server::http(("127.0.0.1", REDIRECT_PORT)).map_err(|e| {
        AppError::Auth(format!(
            "Impossible d'ouvrir le port local {REDIRECT_PORT} pour recevoir la réponse Spotify : {e}. \
             Un autre programme l'utilise peut-être déjà."
        ))
    })?;

    let deadline = Instant::now() + LOGIN_TIMEOUT;
    loop {
        if Instant::now() > deadline {
            return Err(AppError::Auth(
                "Délai de connexion dépassé, réessayez.".into(),
            ));
        }

        let request = match server.recv_timeout(Duration::from_secs(1)) {
            Ok(Some(request)) => request,
            Ok(None) => continue,
            Err(e) => return Err(AppError::Auth(format!("Erreur du serveur local : {e}"))),
        };

        let full_url = format!("http://127.0.0.1{}", request.url());
        let parsed = match Url::parse(&full_url) {
            Ok(u) => u,
            Err(_) => {
                let _ = request.respond(tiny_http::Response::from_string("bad request").with_status_code(400));
                continue;
            }
        };

        if parsed.path() != "/callback" {
            let _ = request.respond(tiny_http::Response::from_string("not found").with_status_code(404));
            continue;
        }

        let params: HashMap<String, String> = parsed.query_pairs().into_owned().collect();

        if let Some(error) = params.get("error") {
            let _ = respond_html(request, ERROR_HTML);
            return Err(AppError::Auth(format!(
                "Spotify a refusé l'autorisation : {error}"
            )));
        }

        let (Some(code), Some(state)) = (params.get("code").cloned(), params.get("state").cloned()) else {
            let _ = respond_html(request, ERROR_HTML);
            return Err(AppError::Auth("Réponse de callback incomplète.".into()));
        };

        let _ = respond_html(request, SUCCESS_HTML);
        return Ok(CallbackResult { code, state });
    }
}

fn respond_html(request: tiny_http::Request, body: &str) -> std::io::Result<()> {
    let header = tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
        .expect("header statique valide");
    request.respond(tiny_http::Response::from_string(body).with_header(header))
}

async fn exchange_code(client_id: &str, code: &str, verifier: &str) -> AppResult<TokenResponse> {
    let client = rate_limit::http_client();
    let params = [
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", &redirect_uri()),
        ("client_id", client_id),
        ("code_verifier", verifier),
    ];
    // Every other Spotify call in this app retries transient network errors
    // and honors `Retry-After` on 429 — token exchange/refresh hadn't been,
    // despite being the single call everything else depends on (nothing
    // works until it succeeds).
    let resp = rate_limit::with_backoff(|| client.post(TOKEN_URL).form(&params).send()).await?;
    parse_token_response(resp).await
}

async fn refresh_access_token(client_id: &str, refresh_token: &str) -> AppResult<TokenResponse> {
    let client = rate_limit::http_client();
    let params = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client_id),
    ];
    let resp = rate_limit::with_backoff(|| client.post(TOKEN_URL).form(&params).send()).await?;
    parse_token_response(resp).await
}

async fn parse_token_response(resp: reqwest::Response) -> AppResult<TokenResponse> {
    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        let message = serde_json::from_str::<SpotifyTokenError>(&body)
            .map(|e| format!("{} ({})", e.error_description, e.error))
            .unwrap_or(body);
        return Err(AppError::Spotify(format!(
            "Échec de l'échange de jeton Spotify ({status}) : {message}"
        )));
    }
    serde_json::from_str::<TokenResponse>(&body)
        .map_err(|e| AppError::Spotify(format!("Réponse de jeton Spotify illisible : {e}")))
}

fn store_token_response(tokens: TokenResponse, fallback_refresh_token: Option<String>) -> AppResult<StoredTokens> {
    let refresh_token = tokens
        .refresh_token
        .or(fallback_refresh_token)
        .ok_or_else(|| AppError::Auth("Spotify n'a fourni aucun refresh token.".into()))?;

    let stored = StoredTokens {
        access_token: tokens.access_token,
        refresh_token,
        expires_at: now_unix() + tokens.expires_in,
        scope: tokens.scope,
        refreshed_at: now_unix(),
    };
    secure_tokens::save(&stored)?;
    Ok(stored)
}

/// Serializes token refreshes process-wide. Without this, the background
/// poller and a user-triggered action (which also refetches immediately
/// after) can both see the same near-expired token at once and each fire
/// their own refresh request — Spotify may reject the loser as invalid,
/// which previously surfaced as spurious "Session Spotify expirée"
/// disconnects even though the account/refresh token were perfectly fine.
fn refresh_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

/// Runs the full PKCE flow: opens the system browser, waits for the
/// loopback redirect, exchanges the code, and persists tokens to the
/// system keyring.
pub async fn login(client_id: String) -> AppResult<()> {
    if client_id.trim().is_empty() {
        return Err(AppError::Auth(
            "Renseignez d'abord votre Spotify Client ID dans les paramètres.".into(),
        ));
    }

    let verifier = generate_code_verifier();
    let challenge = code_challenge(&verifier);
    let state = generate_state();
    let auth_url = build_authorize_url(&client_id, &challenge, &state)?;

    open::that(&auth_url)
        .map_err(|e| AppError::Auth(format!("Impossible d'ouvrir le navigateur : {e}")))?;

    let callback = tokio::task::spawn_blocking(wait_for_callback)
        .await
        .map_err(|e| AppError::Auth(format!("Le serveur local a planté : {e}")))??;

    if callback.state != state {
        return Err(AppError::Auth(
            "État de connexion invalide (protection CSRF) — réessayez.".into(),
        ));
    }

    let tokens = exchange_code(&client_id, &callback.code, &verifier).await?;
    store_token_response(tokens, None)?;
    Ok(())
}

pub fn logout() -> AppResult<()> {
    // Spotify's Authorization Code + PKCE flow has no public token-revocation
    // endpoint for third-party apps, so "logout" means deleting the local
    // credentials — the refresh token simply stops being used.
    secure_tokens::clear()
}

pub fn is_authenticated() -> AppResult<bool> {
    Ok(secure_tokens::load()?.is_some())
}

/// Returns a currently-valid access token, refreshing it first if it's
/// expired (or close to expiring). Used by every authenticated Spotify API
/// call from Phase 4 onward.
pub async fn valid_access_token(client_id: &str) -> AppResult<String> {
    let stored = secure_tokens::load()?
        .ok_or_else(|| AppError::Auth("Non connecté à Spotify.".into()))?;

    if stored.expires_at - REFRESH_SKEW_SECONDS > now_unix() {
        return Ok(stored.access_token);
    }

    let _guard = refresh_lock().lock().await;

    // Re-check after acquiring the lock: a concurrent caller (e.g. the
    // background poller racing a user action's immediate refetch) may have
    // already refreshed while we were waiting for it.
    let stored = secure_tokens::load()?
        .ok_or_else(|| AppError::Auth("Non connecté à Spotify.".into()))?;
    if stored.expires_at - REFRESH_SKEW_SECONDS > now_unix() {
        return Ok(stored.access_token);
    }

    let tokens = refresh_access_token(client_id, &stored.refresh_token).await?;
    let stored = store_token_response(tokens, Some(stored.refresh_token))?;
    Ok(stored.access_token)
}

/// Unconditionally refreshes the access token, bypassing the expiry check.
/// Used when Spotify rejects a request with 401 despite our locally cached
/// token looking unexpired (e.g. it was revoked externally).
pub async fn force_refresh(client_id: &str) -> AppResult<String> {
    let _guard = refresh_lock().lock().await;

    let stored = secure_tokens::load()?
        .ok_or_else(|| AppError::Auth("Non connecté à Spotify.".into()))?;

    // Another in-flight request may have already force-refreshed moments
    // ago while we waited for the lock (e.g. two near-simultaneous 401s).
    // Reuse that result instead of spending a second refresh call racing
    // against the same refresh token.
    if now_unix() - stored.refreshed_at < 5 {
        return Ok(stored.access_token);
    }

    let tokens = refresh_access_token(client_id, &stored.refresh_token).await?;
    let stored = store_token_response(tokens, Some(stored.refresh_token))?;
    Ok(stored.access_token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_verifier_meets_pkce_length_and_charset_requirements() {
        // RFC 7636: 43-128 characters, unreserved charset (here base64url,
        // a subset of it).
        let verifier = generate_code_verifier();
        assert!(verifier.len() >= 43 && verifier.len() <= 128);
        assert!(verifier
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    #[test]
    fn code_verifiers_are_not_reused() {
        let a = generate_code_verifier();
        let b = generate_code_verifier();
        assert_ne!(a, b);
    }

    #[test]
    fn code_challenge_is_base64url_sha256_of_the_verifier() {
        let verifier = "example-verifier-value-1234567890";
        let challenge = code_challenge(verifier);
        let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge, expected);
        // and it must not contain padding or URL-unsafe characters
        assert!(!challenge.contains('='));
        assert!(!challenge.contains('+'));
        assert!(!challenge.contains('/'));
    }

    #[test]
    fn state_values_are_unique_and_unguessable_length() {
        let a = generate_state();
        let b = generate_state();
        assert_ne!(a, b);
        assert!(a.len() >= 32);
    }

    #[test]
    fn redirect_uri_uses_the_fixed_loopback_port() {
        assert_eq!(redirect_uri(), format!("http://127.0.0.1:{REDIRECT_PORT}/callback"));
    }

    #[test]
    fn authorize_url_contains_required_pkce_and_scope_params() {
        let url = build_authorize_url("my-client-id", "my-challenge", "my-state").unwrap();
        assert!(url.starts_with(AUTHORIZE_URL));
        assert!(url.contains("client_id=my-client-id"));
        assert!(url.contains("response_type=code"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("code_challenge=my-challenge"));
        assert!(url.contains("state=my-state"));
        // no client_secret should ever be part of a PKCE authorize request
        assert!(!url.contains("client_secret"));
    }
}
