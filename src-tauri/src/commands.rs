use tauri::AppHandle;

use crate::errors::AppResult;
use crate::spotify::auth;
use crate::storage::settings;

#[tauri::command]
pub fn get_spotify_client_id(app: AppHandle) -> AppResult<Option<String>> {
    Ok(settings::load(&app)?.spotify_client_id)
}

#[tauri::command]
pub fn set_spotify_client_id(app: AppHandle, client_id: String) -> AppResult<()> {
    let mut current = settings::load(&app)?;
    let trimmed = client_id.trim().to_string();
    current.spotify_client_id = if trimmed.is_empty() { None } else { Some(trimmed) };
    settings::save(&app, &current)
}

#[tauri::command]
pub fn get_spotify_redirect_uri() -> String {
    auth::redirect_uri()
}

#[tauri::command]
pub async fn spotify_login(app: AppHandle) -> AppResult<()> {
    let client_id = settings::load(&app)?
        .spotify_client_id
        .ok_or_else(|| crate::errors::AppError::Auth(
            "Renseignez d'abord votre Spotify Client ID dans les paramètres.".into(),
        ))?;
    auth::login(client_id).await
}

#[tauri::command]
pub fn spotify_logout() -> AppResult<()> {
    auth::logout()
}

#[tauri::command]
pub fn spotify_is_authenticated() -> AppResult<bool> {
    auth::is_authenticated()
}
