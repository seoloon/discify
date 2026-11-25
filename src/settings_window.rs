//! The settings window (docs/design/reglages.md): created on demand by
//! `show()`, dropped on close so it costs nothing while closed. A standard
//! framed window (taskbar button, Alt-Tab), fixed 720x560, centred on the
//! primary monitor. Every control goes through `settings::try_update` (the
//! validating setters) and is applied live to the widget; the window is then
//! refilled from the saved settings.
use std::cell::RefCell;
use std::time::Duration;

use slint::winit_030::WinitWindowAccessor;
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, PhysicalPosition, Timer, VecModel};

use crate::error::Result;
use crate::media::{Source, SourceStatus};
use crate::settings::{self, Settings};
use crate::ui::{Prefs, SettingsWindow, SourceRow, Tokens};
use crate::{app, autostart, tray, widget_window, win32};

thread_local! {
    static WINDOW: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
}

/// Open the window, or bring it to the front if it is already open.
pub fn show() {
    let raised = WINDOW.with_borrow(|w| {
        w.as_ref().map(|ui| {
            ui.window().set_minimized(false);
            ui.window().with_winit_window(|w| w.focus_window());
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
    p.on_source_enabled(|i, v| {
        changed(|| {
            if save_with(|s| s.sources.enabled.set(usize::try_from(i).unwrap_or(usize::MAX), v)) {
                app::apply_sources();
            }
        })
    });
    ui.window().on_close_requested(|| {
        // Dropped once this handler has returned, not from inside it.
        Timer::single_shot(Duration::ZERO, || drop(WINDOW.with_borrow_mut(Option::take)));
        CloseRequestResponse::HideWindow
    });
    fill(&ui);
    if let Some((x, y)) = win32::centred_on_primary(720.0, 560.0) {
        ui.window().set_position(PhysicalPosition::new(x, y));
    }
    if let Err(e) = ui.show() {
        return eprintln!("settings: cannot show window: {e}");
    }
    WINDOW.with_borrow_mut(|w| *w = Some(ui));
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
        eprintln!("Impossible de mettre à jour le lancement au démarrage : {e}");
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
        "priority" => save(|s| s.sources.set_priority(v)),
        _ => {
            eprintln!("settings: unknown choice {id}");
            false
        }
    };
    if applied {
        match id {
            "layout" => widget_window::apply_layout(v),
            "cover-shape" | "theme" | "tint" => app::apply_theme(),
            "priority" => app::apply_sources(),
            _ => {}
        }
    }
}

/// Slider values arrive in display units (% or seconds).
fn on_slide(id: &str, v: f32) {
    let applied = match id {
        "opacity" => save(|s| s.appearance.set_opacity(v / 100.0)),
        "intensity" => save(|s| s.appearance.set_funky_intensity(v / 100.0)),
        "speed" => save(|s| s.appearance.set_funky_speed(v / 100.0)),
        "force" => save(|s| s.appearance.set_funky_beat_emphasis(v / 100.0)),
        // `as` saturates (negative/NaN -> 0); the setter caps the maximum.
        "delay" => save_with(|s| s.window.set_hide_on_pause_delay(v.round() as u32)),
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
        _ => eprintln!("settings: unknown action {id}"),
    }
}

/// « Recharger le widget »: fresh widget window and media thread, same process.
fn reload() {
    if let Err(e) = widget_window::rebuild() {
        return eprintln!("settings: widget not rebuilt: {e}");
    }
    app::rebind();
    crate::media::restart();
}

fn status_text(s: SourceStatus) -> &'static str {
    match s {
        SourceStatus::Playing => "En lecture",
        SourceStatus::Idle => "Inactif",
        SourceStatus::NotDetected => "Non détecté",
        SourceStatus::Ignored => "Ignorée",
    }
}

fn fill(ui: &SettingsWindow) {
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

    let now = app::now_playing();
    let enabled = s.sources.enabled.as_array();
    let rows: Vec<SourceRow> = Source::ALL
        .iter()
        .map(|&src| {
            let i = src.index();
            // Before the first snapshot statuses are unknown; a disabled app is always Ignorée.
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
    p.set_sources(ModelRc::new(VecModel::from(rows)));
    p.set_priority(s.sources.priority.as_str().into());

    p.set_has_track(now.title.is_some());
    p.set_now_title(now.title.unwrap_or_default().into());
    p.set_now_source(now.source.map_or("", Source::name).into());
    p.set_has_cover(now.cover.is_some());
    p.set_now_cover(now.cover.unwrap_or_default());
}
