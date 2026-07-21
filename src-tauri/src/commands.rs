use tauri::{AppHandle, Manager};

use crate::errors::{AppError, AppResult};
use crate::spotify::auth;
use crate::spotify::client;
use crate::spotify::models::{Device, PlaybackState};
use crate::storage::settings::{self, WindowSettings};
use crate::window::widget;

const WIDGET_LABEL: &str = "widget";

fn require_widget_window(app: &AppHandle) -> AppResult<tauri::WebviewWindow> {
    app.get_webview_window(WIDGET_LABEL)
        .ok_or_else(|| AppError::Settings("Fenêtre widget introuvable.".into()))
}

fn require_client_id(app: &AppHandle) -> AppResult<String> {
    settings::load(app)?
        .spotify_client_id
        .ok_or_else(|| AppError::Auth("Non connecté à Spotify.".into()))
}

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
    let client_id = require_client_id(&app)?;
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

#[tauri::command]
pub async fn player_get_state(app: AppHandle) -> AppResult<Option<PlaybackState>> {
    let client_id = require_client_id(&app)?;
    client::get_playback_state(&client_id).await
}

#[tauri::command]
pub async fn player_play(app: AppHandle, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::play(&client_id, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_pause(app: AppHandle, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::pause(&client_id, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_next(app: AppHandle, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::next(&client_id, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_previous(app: AppHandle, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::previous(&client_id, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_seek(app: AppHandle, position_ms: i64, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::seek(&client_id, position_ms, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_set_volume(
    app: AppHandle,
    volume_percent: u8,
    device_id: Option<String>,
) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::set_volume(&client_id, volume_percent, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_set_shuffle(app: AppHandle, state: bool, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::set_shuffle(&client_id, state, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_set_repeat(app: AppHandle, mode: String, device_id: Option<String>) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::set_repeat(&client_id, &mode, device_id.as_deref()).await
}

#[tauri::command]
pub async fn player_get_devices(app: AppHandle) -> AppResult<Vec<Device>> {
    let client_id = require_client_id(&app)?;
    client::get_devices(&client_id).await
}

#[tauri::command]
pub async fn player_transfer_device(app: AppHandle, device_id: String, play: bool) -> AppResult<()> {
    let client_id = require_client_id(&app)?;
    client::transfer_playback(&client_id, &device_id, play).await
}

#[tauri::command]
pub fn get_window_behavior(app: AppHandle) -> AppResult<WindowSettings> {
    Ok(settings::load(&app)?.window)
}

#[tauri::command]
pub fn set_widget_locked(app: AppHandle, locked: bool) -> AppResult<()> {
    widget::set_locked(&app, locked)
}

#[tauri::command]
pub fn set_widget_click_through(app: AppHandle, enabled: bool) -> AppResult<()> {
    let window = require_widget_window(&app)?;
    widget::set_click_through(&app, &window, enabled)
}

#[tauri::command]
pub fn set_widget_resizable(app: AppHandle, enabled: bool) -> AppResult<()> {
    let window = require_widget_window(&app)?;
    widget::set_resizable(&app, &window, enabled)
}
