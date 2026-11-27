// SPDX-License-Identifier: GPL-3.0-only
//! The settings window (docs/design/reglages.md): created on demand by
//! `show()`, dropped on close so it costs nothing while closed. A standard
//! framed window (taskbar button, Alt-Tab), fixed 720x560, centred on the
//! primary monitor. Every control goes through `settings::try_update` (the
//! validating setters) and is applied live to the widget; the window is then
//! refilled from the saved settings. Slider drags apply on every step but
//! are written to disk at most every `SAVE_EVERY`, and on release/close.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::winit_030::WinitWindowAccessor;
use slint::{CloseRequestResponse, ComponentHandle, Model, PhysicalPosition, Timer, TimerMode, VecModel};

use crate::error::Result;
use crate::media::{Source, SourceStatus};
use crate::settings::{self, Settings};
use crate::ui::{Prefs, SettingsWindow, SourceRow, Tokens};
use crate::{app, autostart, tray, update, widget_window, win32};

const SAVE_EVERY: Duration = Duration::from_millis(150);

struct Open {
    ui: SettingsWindow,
    /// Updated in place: a new model would rebuild the rows and lose focus.
    sources: Rc<VecModel<SourceRow>>,
}

thread_local! {
    /// The open window only: a closing one is taken out at once.
    static WINDOW: RefCell<Option<Open>> = const { RefCell::new(None) };
    static SAVE_TIMER: Timer = Timer::default();
}

/// Open the window, or bring it to the front if it is already open.
pub fn show() {
    let raised = WINDOW.with_borrow(|w| {
        w.as_ref().map(|o| {
            o.ui.window().set_minimized(false);
            o.ui.window().with_winit_window(|w| w.focus_window());
        })
    });
    if raised.is_some() {
        return;
    }
    let ui = match SettingsWindow::new() {
        Ok(ui) => ui,
        Err(e) => return eprintln!("settings: cannot create window: {e}"),
    };
    let p = ui.global::<Prefs>();
    p.on_toggle(|id, v| changed(|| on_toggle(&id, v)));
    p.on_choose(|id, v| changed(|| on_choose(&id, &v)));
    p.on_slide(|id, v| changed(|| on_slide(&id, v)));
    p.on_action(|id| changed(|| on_action(&id)));
    p.on_slide_done(flush);
    p.on_source_enabled(|i, v| {
        changed(|| {
            if save_with(|s| s.sources.enabled.set(usize::try_from(i).unwrap_or(usize::MAX), v)) {
                app::apply_sources();
            }
        })
    });
    ui.window().on_close_requested(|| {
        flush();
        // Out of WINDOW now (a `show()` before the drop opens a fresh window);
        // dropped once this handler has returned, not from inside it.
        let closing = WINDOW.with_borrow_mut(Option::take);
        Timer::single_shot(Duration::ZERO, move || drop(closing));
        CloseRequestResponse::HideWindow
    });
    let sources = Rc::new(VecModel::default());
    p.set_sources(sources.clone().into());
    let open = Open { ui, sources };
    fill(&open);
    if let Some((x, y)) = win32::centred_on_primary(720.0, 560.0) {
        open.ui.window().set_position(PhysicalPosition::new(x, y));
    }
    if let Err(e) = open.ui.show() {
        return eprintln!("settings: cannot show window: {e}");
    }
    WINDOW.with_borrow_mut(|w| *w = Some(open));
}

/// Refill the open window from the settings and the live snapshot (no-op when closed).
pub fn refresh() {
    WINDOW.with_borrow(|w| w.as_ref().map(fill));
}

/// Run a control's change, then keep the tray checkboxes and this window
/// truthful (a rejected or failed change snaps the control back).
fn changed(apply: impl FnOnce()) {
    apply();
    tray::sync();
    refresh();
    crate::funky::refresh();
}

/// Write slider changes now (release, close, or `SAVE_EVERY` after the first step).
fn flush() {
    SAVE_TIMER.with(Timer::stop);
    if let Err(e) = settings::flush() {
        eprintln!("settings: not saved: {e}");
    }
}

/// Apply at once (cache), write within `SAVE_EVERY`.
fn save_soon(f: impl FnOnce(&mut Settings) -> Result<()>) -> bool {
    let ok = settings::try_update_deferred(f).inspect_err(|e| eprintln!("settings: not applied: {e}")).is_ok();
    if ok {
        SAVE_TIMER.with(|t| {
            if !t.running() {
                t.start(TimerMode::SingleShot, SAVE_EVERY, flush);
            }
        });
    }
    ok
}

fn save(f: impl FnOnce(&mut Settings) -> Result<()>) -> bool {
    settings::try_update(f).inspect_err(|e| eprintln!("settings: not saved: {e}")).is_ok()
}

fn save_with(f: impl FnOnce(&mut Settings)) -> bool {
    save(|s| {
        f(s);
        Ok(())
    })
}

fn on_toggle(id: &str, v: bool) {
    let applied = match id {
        "glow" => save_with(|s| s.appearance.cover_glow = v),
        "blur" => save_with(|s| s.appearance.cover_blur = v),
        "magic" => save_with(|s| s.appearance.magic_colors = v),
        "dynamic-bg" => save_with(|s| s.appearance.dynamic_background = v),
        "funky" => tray::set_funky_mode(v),
        "beat" => save_with(|s| s.appearance.funky_mode_beat_emphasis_enabled = v),
        "strobe" => save_with(|s| s.appearance.funky_mode_strobe = v),
        "lasers" => save_with(|s| s.appearance.funky_mode_burn_eyes = v),
        "tempo" => save_with(|s| s.appearance.funky_mode_tempo_indicator = v),
        "lock" => widget_window::set_locked(v),
        "click-through" => widget_window::set_click_through(v),
        "resizable" => widget_window::set_resizable(v),
        "hide-on-pause" => save_with(|s| s.window.hide_on_pause = v),
        "autostart" => set_autostart(v),
        "auto-update" => save_with(|s| s.window.auto_check_updates = v),
        _ => {
            eprintln!("settings: unknown toggle {id}");
            false
        }
    };
    if applied {
        match id {
            "glow" | "blur" | "magic" | "dynamic-bg" => app::apply_theme(),
            "hide-on-pause" => widget_window::reevaluate_auto_hide(),
            _ => {}
        }
    }
}

/// Registry first, then the setting; the registry is put back if saving fails.
fn set_autostart(enabled: bool) -> bool {
    if let Err(e) = autostart::set(enabled) {
        eprintln!("autostart: cannot update: {e}");
        return false;
    }
    let saved = save_with(|s| s.window.launch_with_session = enabled);
    if !saved {
        let _ = autostart::set(!enabled);
    }
    saved
}

fn on_choose(id: &str, v: &str) {
    let applied = match id {
        "layout" => save(|s| s.appearance.set_player_layout(v)),
        "cover-shape" => save(|s| s.appearance.set_cover_shape(v)),
        "theme" => save(|s| s.appearance.set_theme_mode(v)),
        "tint" => save(|s| s.appearance.set_tint_color(v)),
        "funky-source" => save(|s| s.appearance.set_funky_color_source(v)),
        "funky-color" => save(|s| s.appearance.set_funky_custom_color(v)),
        "funky-style" => save(|s| s.appearance.set_funky_style(v)),
        "finish" => save(|s| s.appearance.set_finish(v)),
        "priority" => save(|s| s.sources.set_priority(v)),
        _ => {
            eprintln!("settings: unknown choice {id}");
            false
        }
    };
    if applied {
        match id {
            "layout" => widget_window::apply_layout(v),
            "cover-shape" | "theme" | "tint" | "finish" => app::apply_theme(),
            "priority" => app::apply_sources(),
            _ => {}
        }
    }
}

/// Slider values arrive in display units (% or seconds).
fn on_slide(id: &str, v: f32) {
    let applied = match id {
        "opacity" => save_soon(|s| s.appearance.set_opacity(v / 100.0)),
        "intensity" => save_soon(|s| s.appearance.set_funky_intensity(v / 100.0)),
        "speed" => save_soon(|s| s.appearance.set_funky_speed(v / 100.0)),
        "force" => save_soon(|s| s.appearance.set_funky_beat_emphasis(v / 100.0)),
        // `as` saturates (negative/NaN -> 0); the setter caps the maximum.
        "delay" => save_soon(|s| {
            s.window.set_hide_on_pause_delay(v.round() as u32);
            Ok(())
        }),
        _ => {
            eprintln!("settings: unknown slider {id}");
            false
        }
    };
    if applied {
        match id {
            "opacity" => app::apply_theme(),
            "delay" => widget_window::reevaluate_auto_hide(),
            _ => {}
        }
    }
}

fn on_action(id: &str) {
    match id {
        "reset-size" => {
            widget_window::reset_scale();
        }
        "reload" => reload(),
        "check-update" => update::check(),
        "restart" => update::restart(),
        _ => eprintln!("settings: unknown action {id}"),
    }
}

/// "Reload widget": fresh widget window and media thread, same process.
/// If the window cannot be rebuilt the old one stays; the media thread restarts anyway.
fn reload() {
    match widget_window::rebuild() {
        Ok(()) => app::rebind(),
        Err(e) => eprintln!("settings: widget not rebuilt: {e}"),
    }
    crate::media::restart();
}

fn status_text(s: SourceStatus) -> &'static str {
    match s {
        SourceStatus::Playing => "Playing",
        SourceStatus::Idle => "Idle",
        SourceStatus::NotDetected => "Not detected",
        SourceStatus::Ignored => "Ignored",
    }
}

fn fill(open: &Open) {
    let ui = &open.ui;
    let s = settings::load();
    let (a, w) = (&s.appearance, &s.window);
    let p = ui.global::<Prefs>();
    // Swatch hexes live in Tokens.accent-swatches; anything else is a custom colour.
    let swatches = ui.global::<Tokens>().get_accent_swatches();
    let is_swatch = |hex: &str| swatches.iter().any(|sw| sw.hex.eq_ignore_ascii_case(hex));
    let colour = |hex: &str| app::hex_to_color(hex).unwrap_or_default();

    p.set_layout(a.player_layout.as_str().into());
    p.set_cover_shape(a.cover_shape.as_str().into());
    p.set_glow(a.cover_glow);
    p.set_blur(a.cover_blur);
    p.set_magic(a.magic_colors);
    p.set_dynamic_bg(a.dynamic_background);
    p.set_theme(a.theme_mode.as_str().into());
    p.set_tint(a.tint_color.to_ascii_lowercase().into());
    p.set_tint_color(colour(&a.tint_color));
    p.set_tint_custom(!is_swatch(&a.tint_color));
    p.set_opacity((a.opacity * 100.0).round());
    p.set_finish(a.finish.as_str().into());
    p.set_funky(a.funky_mode);
    p.set_funky_source(a.funky_mode_color_source.as_str().into());
    p.set_funky_color(a.funky_mode_custom_color.to_ascii_lowercase().into());
    p.set_funky_color_value(colour(&a.funky_mode_custom_color));
    p.set_funky_color_custom(!is_swatch(&a.funky_mode_custom_color));
    p.set_intensity((a.funky_mode_intensity * 100.0).round());
    p.set_speed((a.funky_mode_speed * 100.0).round());
    p.set_beat(a.funky_mode_beat_emphasis_enabled);
    p.set_force((a.funky_mode_beat_emphasis * 100.0).round());
    p.set_strobe(a.funky_mode_strobe);
    p.set_lasers(a.funky_mode_burn_eyes);
    p.set_funky_style(a.funky_mode_style.as_str().into());
    p.set_tempo(a.funky_mode_tempo_indicator);
    p.set_lock(w.locked);
    p.set_click_through(w.click_through);
    p.set_resizable(w.resizable);
    p.set_hide_on_pause(w.hide_on_pause);
    p.set_delay(w.hide_on_pause_delay_seconds as f32);
    p.set_autostart(w.launch_with_session);
    p.set_auto_update(w.auto_check_updates);
    p.set_version(update::VERSION.into());
    let status = update::status();
    p.set_update_status(update::status_text(&status).into());
    p.set_update_ready(matches!(status, update::Status::Ready(_)));

    let now = app::now_playing();
    let enabled = s.sources.enabled.as_array();
    let rows: Vec<SourceRow> = Source::ALL
        .iter()
        .map(|&src| {
            let i = src.index();
            // Before the first snapshot statuses are unknown; a disabled app is always Ignored.
            let status = if enabled[i] { now.sources[i] } else { SourceStatus::Ignored };
            SourceRow {
                name: src.name().into(),
                letter: src.name()[..1].into(),
                enabled: enabled[i],
                status: status_text(status).into(),
                playing: status == SourceStatus::Playing,
            }
        })
        .collect();
    sync_model(&open.sources, rows);
    p.set_priority(s.sources.priority.as_str().into());

    p.set_has_track(now.title.is_some());
    p.set_now_title(now.title.unwrap_or_default().into());
    p.set_now_source(now.source.map_or("", Source::name).into());
    p.set_has_cover(now.cover.is_some());
    p.set_now_cover(now.cover.unwrap_or_default());
}

/// Rows of `new` that differ from `old` (or are new).
fn changed_rows<T: PartialEq>(old: &[T], new: &[T]) -> Vec<usize> {
    (0..new.len()).filter(|&i| old.get(i) != Some(&new[i])).collect()
}

/// Update `model` in place, touching only changed rows, so the repeater keeps
/// its instances (and keyboard focus / screen-reader position).
fn sync_model<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    let old: Vec<T> = model.iter().collect();
    if old.len() != rows.len() {
        return model.set_vec(rows);
    }
    for i in changed_rows(&old, &rows) {
        model.set_row_data(i, rows[i].clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changed_rows_are_rewritten() {
        assert_eq!(changed_rows(&[1, 2, 3, 4], &[1, 2, 3, 4]), Vec::<usize>::new());
        assert_eq!(changed_rows(&[1, 2, 3, 4], &[1, 9, 3, 8]), [1, 3]);
        assert_eq!(changed_rows::<i32>(&[], &[5, 6]), [0, 1]);
    }

    #[test]
    fn sync_model_keeps_unchanged_rows_and_resizes_when_needed() {
        let model = VecModel::from(vec![1, 2, 3, 4]);
        sync_model(&model, vec![1, 7, 3, 4]);
        assert_eq!(model.iter().collect::<Vec<_>>(), [1, 7, 3, 4]);
        sync_model(&model, vec![1, 2]);
        assert_eq!(model.iter().collect::<Vec<_>>(), [1, 2]);
    }
}
