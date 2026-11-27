// SPDX-License-Identifier: GPL-3.0-only
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("settings error: {0}")]
    Settings(String),
    #[error("windows error: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("{0}")]
    Update(String),
}

pub type Result<T> = std::result::Result<T, Error>;
