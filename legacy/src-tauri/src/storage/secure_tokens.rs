use keyring::Entry;
use serde::{Deserialize, Serialize};

use crate::errors::AppResult;

const SERVICE: &str = "com.seoloon.discify";
const ACCOUNT: &str = "spotify-tokens";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredTokens {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix timestamp (seconds) after which `access_token` must be refreshed.
    pub expires_at: i64,
    pub scope: String,
    /// Unix timestamp (seconds) this token was last (re)issued. Lets a
    /// refresh call that just lost a race against a concurrent one detect
    /// "someone else already handled this" instead of hitting Spotify's
    /// token endpoint again. Defaults to 0 (treated as "long ago") for
    /// tokens stored before this field existed.
    #[serde(default)]
    pub refreshed_at: i64,
}

fn entry() -> AppResult<Entry> {
    Ok(Entry::new(SERVICE, ACCOUNT)?)
}

pub fn save(tokens: &StoredTokens) -> AppResult<()> {
    let json = serde_json::to_string(tokens)?;
    entry()?.set_password(&json)?;
    Ok(())
}

pub fn load() -> AppResult<Option<StoredTokens>> {
    match entry()?.get_password() {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(err) => Err(err.into()),
    }
}

pub fn clear() -> AppResult<()> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(err.into()),
    }
}
