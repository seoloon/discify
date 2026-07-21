use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::spotify::auth;
use crate::spotify::client;
use crate::spotify::models::PlaybackState;
use crate::storage::settings;

/// Poll interval while a track is actively playing.
const POLL_ACTIVE: Duration = Duration::from_secs(3);
/// Poll interval while paused or nothing is playing.
const POLL_IDLE: Duration = Duration::from_secs(10);
/// Floor applied to the interval while the widget is hidden — polling
/// continues (so tray/state stays roughly fresh) but much less often.
const POLL_HIDDEN_FLOOR: Duration = Duration::from_secs(30);
/// Interval used while not authenticated / no Client ID configured yet.
const POLL_UNCONFIGURED: Duration = Duration::from_secs(15);

pub const EVENT_NAME: &str = "player://update";

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlayerEvent {
    Playing { state: PlaybackState },
    Idle,
    Error { message: String },
}

/// Shared flag toggled by window show/hide (tray menu today, widget/window
/// lifecycle in Phase 5) so the poller can slow down while nothing needs
/// live data on screen.
#[derive(Clone)]
pub struct WidgetVisibility(pub Arc<AtomicBool>);

impl WidgetVisibility {
    pub fn new(visible: bool) -> Self {
        Self(Arc::new(AtomicBool::new(visible)))
    }

    pub fn set(&self, visible: bool) {
        self.0.store(visible, Ordering::Relaxed);
    }

    fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn spawn(app: AppHandle, widget_visible: WidgetVisibility) {
    tauri::async_runtime::spawn(async move {
        let mut last_track_id: Option<String> = None;
        loop {
            let interval = tick(&app, &mut last_track_id, &widget_visible).await;
            tokio::time::sleep(interval).await;
        }
    });
}

async fn tick(
    app: &AppHandle,
    last_track_id: &mut Option<String>,
    widget_visible: &WidgetVisibility,
) -> Duration {
    let Ok(loaded_settings) = settings::load(app) else {
        return POLL_UNCONFIGURED;
    };
    let Some(client_id) = loaded_settings.spotify_client_id else {
        return POLL_UNCONFIGURED;
    };
    if !auth::is_authenticated().unwrap_or(false) {
        return POLL_UNCONFIGURED;
    }

    let (event, next_interval) = match client::get_playback_state(&client_id).await {
        Ok(Some(state)) => {
            *last_track_id = state.item.as_ref().and_then(|t| t.id.clone());
            let interval = if state.is_playing { POLL_ACTIVE } else { POLL_IDLE };
            (PlayerEvent::Playing { state }, interval)
        }
        Ok(None) => {
            *last_track_id = None;
            (PlayerEvent::Idle, POLL_IDLE)
        }
        Err(e) => (PlayerEvent::Error { message: e.to_string() }, POLL_IDLE),
    };

    let _ = app.emit(EVENT_NAME, event);

    if widget_visible.get() {
        next_interval
    } else {
        next_interval.max(POLL_HIDDEN_FLOOR)
    }
}
