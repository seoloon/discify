use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::spotify::auth;
use crate::spotify::client;
use crate::spotify::models::PlaybackState;
use crate::storage::settings::{self, WindowSettings};

/// Poll interval while a track is actively playing.
const POLL_ACTIVE: Duration = Duration::from_secs(2);
/// Poll interval while paused or nothing is playing.
const POLL_IDLE: Duration = Duration::from_secs(8);
/// Floor applied to the interval while the widget is hidden — polling
/// continues (so tray/state stays roughly fresh) but much less often.
const POLL_HIDDEN_FLOOR: Duration = Duration::from_secs(30);
/// Interval used while not authenticated / no Client ID configured yet.
const POLL_UNCONFIGURED: Duration = Duration::from_secs(15);
/// How long after pausing the poller keeps the fast (`POLL_ACTIVE`) cadence
/// purely to catch a quick resume — see the `auto_hidden` branch in `tick`.
/// Past this, a resume is no longer assumed imminent, so polling backs off
/// to `POLL_HIDDEN_FLOOR` instead of hammering the API indefinitely (a
/// paused-and-forgotten session left running for hours must not burn
/// through Spotify's rate limit or look like abusive traffic).
const FAST_RESUME_WINDOW: Duration = Duration::from_secs(120);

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

/// Tracks state for the "hide on pause" feature across poll ticks — how
/// long playback has been paused, and whether *we* were the ones who hid
/// the widget (so we know to show it back on resume, without fighting a
/// manual hide from the tray).
#[derive(Default)]
struct HideOnPauseState {
    paused_since: Option<Instant>,
    auto_hidden: bool,
}

impl HideOnPauseState {
    /// How long playback has been continuously paused. `paused_since` is set
    /// once when the pause starts and only cleared on resume (see
    /// `apply_hide_on_pause`), so this covers the whole pause, not just the
    /// time since the widget was actually hidden.
    fn paused_for(&self) -> Duration {
        self.paused_since.map(|since| since.elapsed()).unwrap_or_default()
    }
}

pub fn spawn(app: AppHandle, widget_visible: WidgetVisibility) {
    tauri::async_runtime::spawn(async move {
        let mut last_track_id: Option<String> = None;
        let mut hide_state = HideOnPauseState::default();
        // The widget starts hidden (see tauri.conf.json) so autostarting
        // with the session never flashes it before Spotify is even open.
        // `reveal_pending` stays true until the first tick that sees music
        // actually playing — at that point it's a one-shot, and visibility
        // reverts to being governed by hide-on-pause / manual show-hide.
        let mut reveal_pending = !widget_visible.get();
        loop {
            let interval = tick(&app, &mut last_track_id, &widget_visible, &mut hide_state, &mut reveal_pending).await;
            tokio::time::sleep(interval).await;
        }
    });
}

async fn tick(
    app: &AppHandle,
    last_track_id: &mut Option<String>,
    widget_visible: &WidgetVisibility,
    hide_state: &mut HideOnPauseState,
    reveal_pending: &mut bool,
) -> Duration {
    let Ok(loaded_settings) = settings::load(app) else {
        return POLL_UNCONFIGURED;
    };
    let window_settings = loaded_settings.window;
    let Some(client_id) = loaded_settings.spotify_client_id else {
        return POLL_UNCONFIGURED;
    };
    if !auth::is_authenticated().unwrap_or(false) {
        return POLL_UNCONFIGURED;
    }

    let (event, next_interval, is_playing) = match client::get_playback_state(&client_id).await {
        Ok(Some(state)) => {
            *last_track_id = state.item.as_ref().and_then(|t| t.id.clone());
            let playing = state.is_playing;
            let interval = if playing { POLL_ACTIVE } else { POLL_IDLE };
            (PlayerEvent::Playing { state }, interval, playing)
        }
        Ok(None) => {
            *last_track_id = None;
            (PlayerEvent::Idle, POLL_IDLE, false)
        }
        Err(e) => (PlayerEvent::Error { message: e.to_string() }, POLL_IDLE, false),
    };

    apply_initial_reveal(app, is_playing, reveal_pending, widget_visible);
    apply_hide_on_pause(app, &window_settings, is_playing, hide_state, widget_visible);

    let _ = app.emit(EVENT_NAME, event);

    if hide_state.auto_hidden && hide_state.paused_for() < FAST_RESUME_WINDOW {
        // Just paused and hidden by our own hide-on-pause automation:
        // showing back is only ever gated on *detecting* the resume, since
        // `apply_hide_on_pause` above already reveals it the instant
        // `is_playing` flips true with no extra delay of its own. Poll at
        // the fast cadence here instead of falling through to the generic
        // hidden-widget throttle below, so resuming playback feels
        // immediate rather than lagging behind by up to `POLL_HIDDEN_FLOOR`.
        // Only for a bounded window, though — see `FAST_RESUME_WINDOW`.
        POLL_ACTIVE
    } else if widget_visible.get() {
        next_interval
    } else {
        next_interval.max(POLL_HIDDEN_FLOOR)
    }
}

/// One-shot: the first time playback is actually detected, shows the widget
/// if it isn't already visible (e.g. shown manually via the tray while
/// waiting). Does nothing on every subsequent tick once resolved, so it
/// never fights a later manual hide or the hide-on-pause automation.
fn apply_initial_reveal(
    app: &AppHandle,
    is_playing: bool,
    reveal_pending: &mut bool,
    widget_visible: &WidgetVisibility,
) {
    if !*reveal_pending {
        return;
    }
    if widget_visible.get() {
        *reveal_pending = false;
        return;
    }
    if is_playing {
        if let Some(w) = app.get_webview_window(crate::WIDGET_LABEL) {
            let _ = w.show();
            widget_visible.set(true);
        }
        *reveal_pending = false;
    }
}

fn apply_hide_on_pause(
    app: &AppHandle,
    window_settings: &WindowSettings,
    is_playing: bool,
    hide_state: &mut HideOnPauseState,
    widget_visible: &WidgetVisibility,
) {
    if is_playing || !window_settings.hide_on_pause {
        hide_state.paused_since = None;
        if hide_state.auto_hidden {
            if let Some(w) = app.get_webview_window(crate::WIDGET_LABEL) {
                let _ = w.show();
                widget_visible.set(true);
            }
            hide_state.auto_hidden = false;
        }
        return;
    }

    let since = hide_state.paused_since.get_or_insert_with(Instant::now);
    let delay = Duration::from_secs(window_settings.hide_on_pause_delay_seconds as u64);
    if !hide_state.auto_hidden && since.elapsed() >= delay {
        if let Some(w) = app.get_webview_window(crate::WIDGET_LABEL) {
            let _ = w.hide();
            widget_visible.set(false);
            hide_state.auto_hidden = true;
        }
    }
}
