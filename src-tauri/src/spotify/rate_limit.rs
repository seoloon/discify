use std::time::Duration;

use reqwest::StatusCode;

use crate::errors::AppError;

const MAX_ATTEMPTS: u32 = 5;
const NETWORK_BASE_BACKOFF_MS: u64 = 400;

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
