use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Auth(String),
    #[error("{0}")]
    Spotify(String),
    #[error("Stockage sécurisé indisponible : {0}")]
    Keyring(String),
    #[error("Erreur réseau : {0}")]
    Network(String),
    #[error("Paramètres invalides : {0}")]
    Settings(String),
}

// Tauri commands serialize `Err` as the string sent to the frontend, so
// AppError must implement Serialize even though it's not app data.
impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        AppError::Network(err.to_string())
    }
}

impl From<keyring::Error> for AppError {
    fn from(err: keyring::Error) -> Self {
        AppError::Keyring(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Settings(err.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Settings(err.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
