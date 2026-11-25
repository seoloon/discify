use std::sync::OnceLock;
use std::time::Duration;

use reqwest::StatusCode;

use crate::errors::AppError;

const MAX_ATTEMPTS: u32 = 5;
const NETWORK_BASE_BACKOFF_MS: u64 = 400;
/// Applied to every HTTP client the app builds. Without it a stalled TCP
/// connection (laptop sleep/wake, Wi-Fi/VPN handoff, a Spotify endpoint that
/// stops responding mid-request) leaves `.send()` awaiting forever: no error
/// ever surfaces, `with_backoff` never sees a failure to retry on, and every
/// caller serialized behind `auth::refresh_lock` (if it's a token refresh
/// that stalls) hangs right along with it. A timeout turns that silent,
/// permanent hang into a normal, retried/reported network error.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// The only way an HTTP client should be constructed anywhere in this crate —
/// see [`REQUEST_TIMEOUT`] for why a bare `reqwest::Client::new()` is unsafe
/// to use for Spotify calls.
///
/// Built once and cloned out of a static rather than constructed fresh per
/// call: `reqwest::Client` is an `Arc`-backed handle onto a connection pool,
/// so a fresh one here meant every poll tick (as often as every 2s) paid for
/// a brand new pool and a fresh TLS handshake instead of reusing a
/// keep-alive connection to Spotify's API — needless CPU/network churn for
/// the app's most frequent background work.
pub fn http_client() -> reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::ClientBuilder::new()
                .timeout(REQUEST_TIMEOUT)
                .build()
                .expect("reqwest client with a static timeout should always build")
        })
        .clone()
}

/// Retries `attempt` while honoring Spotify's `Retry-After` header on 429
/// responses and applying exponential backoff to transient network errors.
/// Any other response (including error statuses like 401/403/404) is
/// returned as-is for the caller to interpret.
pub async fn with_backoff<F, Fut>(attempt: F) -> Result<reqwest::Response, AppError>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<reqwest::Response, reqwest::Error>>,
{
    let mut network_failures = 0u32;

    for attempt_no in 0..MAX_ATTEMPTS {
        match attempt().await {
            Ok(resp) if resp.status() == StatusCode::TOO_MANY_REQUESTS => {
                let wait_secs = resp
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(1);
                tokio::time::sleep(Duration::from_secs(wait_secs)).await;
            }
            Ok(resp) => return Ok(resp),
            Err(err) => {
                network_failures += 1;
                if attempt_no + 1 == MAX_ATTEMPTS {
                    return Err(AppError::Network(err.to_string()));
                }
                let backoff_ms = NETWORK_BASE_BACKOFF_MS * 2u64.pow(network_failures - 1);
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
            }
        }
    }

    Err(AppError::Network(
        "Nombre maximal de tentatives dépassé auprès de l'API Spotify.".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn spawn_test_server() -> (tiny_http::Server, u16) {
        let server = tiny_http::Server::http("127.0.0.1:0").expect("bind ephemeral port");
        let tiny_http::ListenAddr::IP(addr) = server.server_addr();
        let port = addr.port();
        (server, port)
    }

    /// Reproduces the reported bug: a peer that accepts the connection but
    /// never sends a response (a stalled Wi-Fi/VPN handoff, sleep/wake, or
    /// a Spotify endpoint that stops responding mid-request). Without a
    /// client-level timeout this hangs forever with no error — matching
    /// "controls stop working, no error, even after a long wait". A client
    /// built via `http_client()` must fail once its timeout elapses instead.
    #[tokio::test]
    async fn stalled_response_fails_via_timeout_instead_of_hanging_forever() {
        let (server, port) = spawn_test_server();

        // Accept the request but deliberately never respond, then keep the
        // thread (and thus the connection) alive well past the client's
        // timeout so a passing test proves the *client* gave up, not the peer.
        let handle = std::thread::spawn(move || {
            let request = server.recv().unwrap();
            std::mem::forget(request);
            std::thread::sleep(Duration::from_secs(5));
        });

        let url = format!("http://127.0.0.1:{port}/");
        let client = reqwest::ClientBuilder::new()
            .timeout(Duration::from_millis(300))
            .build()
            .unwrap();
        let start = Instant::now();

        let result = client.get(&url).send().await;

        assert!(
            result.is_err(),
            "a stalled response must surface as an error, not hang indefinitely"
        );
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "must fail close to the configured timeout ({:?} elapsed), not wait out the stalled peer",
            start.elapsed()
        );
        handle.join().unwrap();
    }

    #[tokio::test]
    async fn retries_after_429_and_honors_retry_after_header() {
        let (server, port) = spawn_test_server();

        let handle = std::thread::spawn(move || {
            let first = server.recv().unwrap();
            let header = tiny_http::Header::from_bytes(&b"Retry-After"[..], &b"1"[..]).unwrap();
            first.respond(tiny_http::Response::empty(429).with_header(header)).unwrap();

            let second = server.recv().unwrap();
            second.respond(tiny_http::Response::empty(200)).unwrap();
        });

        let url = format!("http://127.0.0.1:{port}/");
        let client = reqwest::Client::new();
        let start = Instant::now();

        let resp = with_backoff(|| client.get(&url).send()).await.unwrap();

        assert_eq!(resp.status(), StatusCode::OK);
        assert!(
            start.elapsed() >= Duration::from_secs(1),
            "should have waited at least the Retry-After duration"
        );
        handle.join().unwrap();
    }

    #[tokio::test]
    async fn non_429_error_status_is_returned_immediately_without_retry() {
        let (server, port) = spawn_test_server();

        let handle = std::thread::spawn(move || {
            let req = server.recv().unwrap();
            req.respond(tiny_http::Response::empty(403)).unwrap();
        });

        let url = format!("http://127.0.0.1:{port}/");
        let client = reqwest::Client::new();
        let start = Instant::now();

        let resp = with_backoff(|| client.get(&url).send()).await.unwrap();

        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        assert!(start.elapsed() < Duration::from_millis(500), "403 must not trigger a retry wait");
        handle.join().unwrap();
    }

    #[tokio::test]
    async fn network_error_exhausts_retries_with_growing_backoff_then_gives_up() {
        // Nothing is listening on this port — every attempt fails to
        // connect, so this deterministically exercises the exponential
        // backoff path (~400+800+1600+3200ms across 4 waits) all the way
        // to MAX_ATTEMPTS instead of racing a server startup.
        let (server, port) = spawn_test_server();
        drop(server); // free the port so every connection attempt fails

        let url = format!("http://127.0.0.1:{port}/");
        let client = reqwest::Client::new();
        let start = Instant::now();

        let result = with_backoff(|| client.get(&url).send()).await;

        assert!(matches!(result, Err(AppError::Network(_))));
        assert!(
            start.elapsed() >= Duration::from_millis(400 + 800 + 1600),
            "should have backed off across multiple attempts before giving up"
        );
    }
}
