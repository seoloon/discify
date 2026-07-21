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
