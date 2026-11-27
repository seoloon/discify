// SPDX-License-Identifier: GPL-3.0-only
//! The widget window: visibility (manual + hide-on-pause), drag, lock,
//! click-through, position persistence, layout size and uniform corner
//! resize. Port of legacy `window/{widget,position}.rs`, `widget/App.svelte`
//! and `spotify/playback.rs`'s hide-on-pause.
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;
use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, PhysicalPosition, Timer, TimerMode};

use crate::settings::{self, SIZE_SCALE_RANGE};
use crate::ui::WidgetWindow;
use crate::{app, layouts, media, win32};

/// Position is saved once the window has stopped moving for this long.
const SAVE_DEBOUNCE: Duration = Duration::from_millis(500);
/// Legacy `REVEAL_ANIM`; must match the `animate` duration in widget.slint.
const REVEAL_ANIM: Duration = Duration::from_millis(240);

thread_local! {
    /// Replaced by `rebuild`.
    static UI: RefCell<Option<WidgetWindow>> = const { RefCell::new(None) };
    static AUTO_HIDE: RefCell<AutoHide> = RefCell::new(AutoHide::default());
    static AUTO_HIDE_TIMER: Timer = Timer::default();
    static FADE_TIMER: Timer = Timer::default();
    static SAVE_TIMER: Timer = Timer::default();
    static CREATING_WIDGET: Cell<bool> = const { Cell::new(false) };
    static CREATING_OVERLAY: Cell<bool> = const { Cell::new(false) };
    /// `window.size_scale`, clamped.
    static SCALE: Cell<f64> = const { Cell::new(1.0) };
    static RESIZE: Cell<Option<Resize>> = const { Cell::new(None) };
}

/// Select the winit backend. Its window-attributes hook is backend-wide, so it
/// asks `skips_taskbar()`: only the widget (created through `create()`) and
/// the Funky overlays lose their taskbar button; other windows (settings)
/// keep theirs. Overlays are also never activated when shown.
pub fn select_backend() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|attrs| {
            attrs.with_skip_taskbar(skips_taskbar()).with_active(!CREATING_OVERLAY.get())
        })
        .select()
}

fn skips_taskbar() -> bool {
    CREATING_WIDGET.get() || CREATING_OVERLAY.get()
}

/// Run `f` (which must create the window adapter) with the hook in "Funky overlay" mode.
pub fn while_creating_overlay<T>(f: impl FnOnce() -> T) -> T {
    CREATING_OVERLAY.set(true);
    let out = f();
    CREATING_OVERLAY.set(false);
    out
}

/// Connected monitors: physical position and size, and scale factor.
pub fn monitors() -> Vec<(i32, i32, u32, u32, f64)> {
    with_winit(|w| {
        w.available_monitors()
            .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height, m.scale_factor()))
            .collect()
    })
    .unwrap_or_default()
}

/// Run `f` with the hook in "widget" mode. Slint builds the window attributes
/// (and calls the hook) synchronously when the window adapter is created.
fn while_creating_widget<T>(f: impl FnOnce() -> T) -> T {
    CREATING_WIDGET.set(true);
    let out = f();
    CREATING_WIDGET.set(false);
    out
}

/// Create the widget window (no taskbar button).
pub fn create() -> Result<WidgetWindow, slint::PlatformError> {
    while_creating_widget(|| {
        let ui = WidgetWindow::new()?;
        let _ = ui.window(); // force the adapter (and the hook) to run inside the scope
        Ok(ui)
    })
}

pub(crate) fn with_ui<R>(f: impl FnOnce(&WidgetWindow) -> R) -> Option<R> {
    UI.with_borrow(|ui| ui.as_ref().map(f))
}

fn with_winit<R>(f: impl FnOnce(&winit::window::Window) -> R) -> Option<R> {
    with_ui(|ui| ui.window().with_winit_window(f)).flatten()
}

/// Apply saved settings, wire callbacks and show the widget. Called at
/// startup and by `rebuild`.
pub fn init(ui: WidgetWindow) -> Result<(), slint::PlatformError> {
    let s = settings::load();
    ui.set_locked(s.window.locked);
    ui.set_resizable(s.window.resizable);
    set_layout_props(&ui, &s.appearance.player_layout);
    SCALE.set(s.window.size_scale.clamp(SIZE_SCALE_RANGE.0, SIZE_SCALE_RANGE.1));
    if let Some(p) = s.window.position {
        ui.window().set_position(PhysicalPosition::new(p.x, p.y));
    }

    ui.on_drag_started(|| {
        if let Some(Err(e)) = with_winit(|w| w.drag_window()) {
            eprintln!("widget: drag failed: {e}");
        }
    });
    ui.on_resize_started(resize_started);
    ui.on_resize_moved(resize_moved);
    ui.on_resize_ended(resize_ended);
    ui.on_play_pause(|| media::send(if app::is_playing() { media::Command::Pause } else { media::Command::Play }));
    ui.on_next(|| media::send(media::Command::Next));
    ui.on_previous(|| media::send(media::Command::Previous));
    ui.on_seek(|fraction| {
        if let Some(target) = app::duration().and_then(|d| seek_target(d, fraction)) {
            media::send(media::Command::Seek(target));
        }
    });

    ui.show()?;
    let weak = ui.as_weak();
    slint::spawn_local(async move {
        let Some(ui) = weak.upgrade() else { return };
        let Ok(w) = ui.window().winit_window().await else {
            eprintln!("widget: no winit window");
            return;
        };
        win32::make_tool_window(&w);
        if let Err(e) = w.set_cursor_hittest(!settings::load().window.click_through) {
            eprintln!("widget: click-through failed: {e}");
        }
        // Deferred: Slint's own first sizing of the new window runs after this
        // future and would undo a scaled size requested now.
        Timer::single_shot(Duration::ZERO, apply_scale);
        ui.window().on_winit_window_event(|_, ev| {
            match ev {
                winit::event::WindowEvent::Moved(_) => {
                    SAVE_TIMER.with(|t| t.start(TimerMode::SingleShot, SAVE_DEBOUNCE, save_position))
                }
                // Slint then resets its scale factor to the monitor's: re-apply size_scale after it.
                winit::event::WindowEvent::ScaleFactorChanged { .. } => Timer::single_shot(Duration::ZERO, apply_scale),
                _ => {}
            }
            EventResult::Propagate
        });
    })
    .map_err(|e| slint::PlatformError::Other(e.to_string()))?;

    UI.with_borrow_mut(|cell| *cell = Some(ui));
    Ok(())
}

/// « Recharger le widget » (legacy `widget::reload`): build a fresh window,
/// shown, then drop the old one. On failure the old widget stays. The caller
/// re-binds the data (`app::rebind`).
pub fn rebuild() -> Result<(), slint::PlatformError> {
    save_position();
    let new = create()?;
    RESIZE.set(None);
    FADE_TIMER.with(Timer::stop);
    AUTO_HIDE.with_borrow_mut(|a| a.manual(Instant::now()));
    let old = UI.with_borrow_mut(Option::take);
    if let Some(old) = &old {
        let _ = old.hide();
    }
    if let Err(e) = init(new) {
        if let Some(old) = old {
            let _ = old.show();
            UI.with_borrow_mut(|cell| *cell = Some(old));
        }
        return Err(e);
    }
    Ok(())
}

/// Seek position for a 0..1 bar fraction; `None` for NaN/infinite input.
fn seek_target(duration: Duration, fraction: f32) -> Option<Duration> {
    fraction.is_finite().then(|| duration.mul_f32(fraction.clamp(0.0, 1.0)))
}

/// Legacy `position::restore` fallback: if the saved spot lies on no
/// connected monitor, centre the widget on the primary one.
fn keep_on_screen(w: &winit::window::Window, size: (u32, u32)) {
    let rect = |m: winit::monitor::MonitorHandle| (m.position().x, m.position().y, m.size().width, m.size().height);
    let monitors: Vec<MonitorRect> = w.available_monitors().map(rect).collect();
    let Ok(pos) = w.outer_position() else { return };
    let target = compute_restore_position(&monitors, w.primary_monitor().map(rect), pos.x, pos.y, size.0, size.1);
    if target != (pos.x, pos.y) {
        w.set_outer_position(winit::dpi::PhysicalPosition::new(target.0, target.1));
    }
}

pub fn save_position() {
    let Some(p) = with_ui(|ui| ui.window().position()) else { return };
    if let Err(e) = settings::update(|s| s.window.position = Some(settings::WindowPosition { x: p.x, y: p.y })) {
        eprintln!("widget: position not saved: {e}");
    }
}

pub fn is_visible() -> bool {
    with_ui(|ui| ui.window().is_visible()).unwrap_or(false)
}

/// Manual show (tray, hotkey).
pub fn show() {
    AUTO_HIDE.with_borrow_mut(|a| a.manual(Instant::now()));
    reveal();
    with_winit(|w| w.focus_window());
    reevaluate_auto_hide();
}

/// Manual hide (tray, hotkey): instant, like legacy `window.hide()`.
pub fn hide() {
    AUTO_HIDE.with_borrow_mut(|a| a.manual(Instant::now()));
    FADE_TIMER.with(Timer::stop);
    with_ui(|ui| ui.hide());
    app::visibility_changed();
}

pub fn toggle() {
    if is_visible() { hide() } else { show() }
}

fn reveal() {
    FADE_TIMER.with(Timer::stop);
    with_ui(|ui| {
        if let Err(e) = ui.show() {
            eprintln!("widget: show failed: {e}");
        }
        ui.set_revealed(true);
    });
    app::visibility_changed();
}

/// Hide-on-pause exit: fade out, then hide the native window.
fn fade_out() {
    with_ui(|ui| ui.set_revealed(false));
    FADE_TIMER.with(|t| {
        t.start(TimerMode::SingleShot, REVEAL_ANIM, || {
            with_ui(|ui| ui.hide());
            app::visibility_changed();
        })
    });
}

/// Returns false (nothing changed) if the setting could not be saved.
pub fn set_locked(locked: bool) -> bool {
    if let Err(e) = settings::update(|s| s.window.locked = locked) {
        eprintln!("widget: lock not saved: {e}");
        return false;
    }
    with_ui(|ui| ui.set_locked(locked));
    true
}

/// Returns false (nothing changed) if it could not be applied or saved.
pub fn set_click_through(enabled: bool) -> bool {
    if let Some(Err(e)) = with_winit(|w| w.set_cursor_hittest(!enabled)) {
        eprintln!("widget: click-through failed: {e}");
        return false;
    }
    if let Err(e) = settings::update(|s| s.window.click_through = enabled) {
        eprintln!("widget: click-through not saved: {e}");
        let _ = with_winit(|w| w.set_cursor_hittest(enabled));
        return false;
    }
    true
}

/// Returns false (nothing changed) if the setting could not be saved.
pub fn set_resizable(enabled: bool) -> bool {
    if let Err(e) = settings::update(|s| s.window.resizable = enabled) {
        eprintln!("widget: resizable not saved: {e}");
        return false;
    }
    with_ui(|ui| ui.set_resizable(enabled));
    true
}

/// « Taille d'origine »: `size_scale` back to 1, saved and applied.
pub fn reset_scale() -> bool {
    if let Err(e) = settings::try_update(|s| s.window.set_size_scale(1.0)) {
        eprintln!("widget: size not saved: {e}");
        return false;
    }
    set_scale(1.0);
    true
}

/// Live uniform scale (clamped); persisting `size_scale` is the caller's job.
pub fn set_scale(scale: f64) {
    SCALE.set(scale.clamp(SIZE_SCALE_RANGE.0, SIZE_SCALE_RANGE.1));
    apply_scale();
}

/// Switch the preset; the window takes its size (times `size_scale`).
pub fn apply_layout(id: &str) {
    with_ui(|ui| set_layout_props(ui, id));
    apply_scale();
    app::visibility_changed(); // capture follows the layout (Shell has no waveform)
}

fn set_layout_props(ui: &WidgetWindow, id: &str) {
    let id = layouts::find(id);
    let (w, h) = layouts::window_size(id);
    ui.set_layout(id.into());
    ui.set_base_width(w as f32);
    ui.set_base_height(h as f32);
}

/// Apply `SCALE` through Slint's scale factor (monitor DPI x size_scale):
/// the software renderer ignores `transform-scale`, and this keeps text
/// crisp. Resizes the native window and re-clamps it onto a monitor.
/// Relies on Slint 1.19.1 internals (pinned in Cargo.toml): re-verify
/// scaling before bumping Slint.
fn apply_scale() {
    let Some((w, h)) = with_ui(|ui| layouts::window_size(&ui.get_layout())) else { return };
    let Some(dpi) = with_winit(|w| w.scale_factor()) else { return };
    let sf = dpi * SCALE.get();
    with_ui(|ui| ui.window().dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: sf as f32 }));
    let size = ((w * sf).round() as u32, (h * sf).round() as u32);
    with_winit(|win| {
        // Slint pins min = max = the window size in physical px at the old
        // factor, and only refreshes that when the logical size changes.
        // Each winit set_*_inner_size re-requests the current size, so the
        // real request must come last.
        let phys = winit::dpi::PhysicalSize::new(size.0, size.1);
        win.set_min_inner_size(Some(phys));
        win.set_max_inner_size(Some(phys));
        let _ = win.request_inner_size(phys);
        keep_on_screen(win, size);
    });
}

#[derive(Clone, Copy)]
struct Resize {
    corner: i32,
    /// Opposite corner in physical screen px: it stays put.
    anchor: (i32, i32),
    /// Unscaled layout size in physical px (logical x monitor DPI).
    base: (f64, f64),
    scale: f64,
}

/// Legacy `handleResizePointerDown`. Corners: 0 nw, 1 ne, 2 sw, 3 se.
fn resize_started(corner: i32) {
    let s = settings::load().window;
    if s.locked || !s.resizable {
        return;
    }
    let Some((pos, size, dpi)) = with_winit(|w| Some((w.outer_position().ok()?, w.outer_size(), w.scale_factor()))).flatten()
    else {
        return;
    };
    let Some((bw, bh)) = with_ui(|ui| layouts::window_size(&ui.get_layout())) else { return };
    let left = corner == 0 || corner == 2;
    let top = corner < 2;
    let anchor = (pos.x + if left { size.width as i32 } else { 0 }, pos.y + if top { size.height as i32 } else { 0 });
    RESIZE.set(Some(Resize { corner, anchor, base: (bw * dpi, bh * dpi), scale: SCALE.get() }));
}

fn resize_moved() {
    let (Some(mut r), Some(cursor)) = (RESIZE.get(), win32::cursor_pos()) else { return };
    let (scale, origin) = resize_step(r.corner, r.anchor, cursor, r.base);
    r.scale = scale;
    RESIZE.set(Some(r));
    SCALE.set(scale);
    apply_scale();
    with_winit(|w| w.set_outer_position(winit::dpi::PhysicalPosition::new(origin.0, origin.1)));
}

/// Persist the final scale once, on release.
fn resize_ended() {
    let Some(r) = RESIZE.take() else { return };
    if let Err(e) = settings::try_update(|s| s.window.set_size_scale(r.scale)) {
        eprintln!("widget: size not saved: {e}");
    }
}

/// Legacy `handleResizePointerMove`: scale = cursor-to-anchor distance over
/// the unscaled diagonal (clamped); the window grows away from the anchor.
/// Returns the scale and the new top-left corner.
fn resize_step(corner: i32, anchor: (i32, i32), cursor: (i32, i32), base: (f64, f64)) -> (f64, (i32, i32)) {
    let dist = ((cursor.0 - anchor.0) as f64).hypot((cursor.1 - anchor.1) as f64);
    let scale = (dist / base.0.hypot(base.1)).clamp(SIZE_SCALE_RANGE.0, SIZE_SCALE_RANGE.1);
    let (w, h) = ((base.0 * scale).round() as i32, (base.1 * scale).round() as i32);
    let x = if corner == 0 || corner == 2 { anchor.0 - w } else { anchor.0 };
    let y = if corner < 2 { anchor.1 - h } else { anchor.1 };
    (scale, (x, y))
}

/// Re-run hide-on-pause after playback or its settings changed.
pub fn reevaluate_auto_hide() {
    let w = settings::load().window;
    let delay = Duration::from_secs(w.hide_on_pause_delay_seconds.into());
    let decision = AUTO_HIDE.with_borrow_mut(|a| a.update(Instant::now(), app::is_playing(), w.hide_on_pause, delay, is_visible()));
    AUTO_HIDE_TIMER.with(Timer::stop);
    match decision {
        Decision::Show => reveal(),
        Decision::Hide => fade_out(),
        Decision::WaitFor(d) => AUTO_HIDE_TIMER.with(|t| t.start(TimerMode::SingleShot, d, reevaluate_auto_hide)),
        Decision::Nothing => {}
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Show,
    Hide,
    /// Ask again after this long.
    WaitFor(Duration),
    Nothing,
}

/// Hide-on-pause state (legacy `HideOnPauseState`): how long playback has
/// been paused, and whether *we* hid the widget, so resuming only brings back
/// a widget the automation hid, never one the user hid.
#[derive(Default)]
pub struct AutoHide {
    paused_since: Option<Instant>,
    auto_hidden: bool,
}

impl AutoHide {
    pub fn update(&mut self, now: Instant, playing: bool, enabled: bool, delay: Duration, visible: bool) -> Decision {
        if playing || !enabled {
            self.paused_since = None;
            return if std::mem::take(&mut self.auto_hidden) { Decision::Show } else { Decision::Nothing };
        }
        let since = *self.paused_since.get_or_insert(now);
        // Legacy also "auto-hid" an already user-hidden widget, then showed
        // it on resume; we leave a user-hidden widget alone.
        if self.auto_hidden || !visible {
            return Decision::Nothing;
        }
        match delay.checked_sub(now - since) {
            Some(left) if !left.is_zero() => Decision::WaitFor(left),
            _ => {
                self.auto_hidden = true;
                Decision::Hide
            }
        }
    }

    /// The user showed or hid the widget: forget our own hide and restart
    /// the pause delay.
    pub fn manual(&mut self, now: Instant) {
        self.auto_hidden = false;
        if self.paused_since.is_some() {
            self.paused_since = Some(now);
        }
    }
}

type MonitorRect = (i32, i32, u32, u32);

/// Legacy `compute_restore_position`, unchanged.
fn compute_restore_position(
    monitors: &[MonitorRect],
    primary: Option<MonitorRect>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> (i32, i32) {
    let (w, h) = (width as i32, height as i32);
    let visible = monitors
        .iter()
        .any(|&(mx, my, mw, mh)| x + w > mx && x < mx + mw as i32 && y + h > my && y < my + mh as i32);
    match primary {
        Some((mx, my, mw, mh)) if !visible => (mx + (mw as i32 - w) / 2, my + (mh as i32 - h) / 2),
        _ => (x, y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HD: MonitorRect = (0, 0, 1920, 1080);
    const WIDGET: (u32, u32) = (320, 100);

    #[test]
    fn position_within_a_monitor_is_kept_unchanged() {
        let result = compute_restore_position(&[HD], Some(HD), 600, 350, WIDGET.0, WIDGET.1);
        assert_eq!(result, (600, 350));
    }

    #[test]
    fn position_off_all_monitors_falls_back_to_centered_primary() {
        let result = compute_restore_position(&[HD], Some(HD), 9999, 9999, WIDGET.0, WIDGET.1);
        assert_eq!(result, (800, 490)); // (1920-320)/2, (1080-100)/2
    }

    #[test]
    fn position_on_a_secondary_monitor_is_kept() {
        let secondary: MonitorRect = (1920, 0, 1920, 1080);
        let result = compute_restore_position(&[HD, secondary], Some(HD), 2000, 100, WIDGET.0, WIDGET.1);
        assert_eq!(result, (2000, 100));
    }

    #[test]
    fn disconnected_monitor_falls_back_even_with_other_monitors_present() {
        let result = compute_restore_position(&[HD], Some(HD), 3000, 3000, WIDGET.0, WIDGET.1);
        assert_eq!(result, (800, 490));
    }

    #[test]
    fn no_primary_monitor_available_keeps_original_position() {
        let result = compute_restore_position(&[], None, 9999, 9999, WIDGET.0, WIDGET.1);
        assert_eq!(result, (9999, 9999));
    }

    #[test]
    fn position_on_a_monitor_left_of_primary_is_kept() {
        let left: MonitorRect = (-1920, 0, 1920, 1080);
        let result = compute_restore_position(&[HD, left], Some(HD), -1000, 200, WIDGET.0, WIDGET.1);
        assert_eq!(result, (-1000, 200));
    }

    #[test]
    fn only_windows_created_as_the_widget_skip_the_taskbar() {
        assert!(!skips_taskbar());
        assert!(while_creating_widget(skips_taskbar));
        assert!(!skips_taskbar());
    }

    #[test]
    fn resize_from_a_corner_keeps_the_opposite_corner_fixed() {
        let base = (360.0_f64, 110.0_f64);
        // se: the anchor is the top-left, which stays the origin
        let (scale, origin) = resize_step(3, (100, 100), (100 + 540, 100 + 165), base);
        assert!((scale - 1.5).abs() < 0.01, "{scale}");
        assert_eq!(origin, (100, 100));
        // nw: the anchor is the bottom-right; the origin moves by the new size
        let (scale, origin) = resize_step(0, (1000, 500), (1000 - 360, 500 - 110), base);
        assert!((scale - 1.0).abs() < 1e-9);
        assert_eq!(origin, (640, 390));
        // clamped to SIZE_SCALE_RANGE
        assert_eq!(resize_step(3, (0, 0), (0, 0), base).0, SIZE_SCALE_RANGE.0);
        assert_eq!(resize_step(3, (0, 0), (5000, 0), base).0, SIZE_SCALE_RANGE.1);
    }

    #[test]
    fn seek_target_clamps_and_rejects_non_finite_fractions() {
        let d = Duration::from_secs(200);
        assert_eq!(seek_target(d, 0.5), Some(Duration::from_secs(100)));
        assert_eq!(seek_target(d, -1.0), Some(Duration::ZERO));
        assert_eq!(seek_target(d, 2.0), Some(d));
        assert_eq!(seek_target(d, f32::NAN), None);
        assert_eq!(seek_target(d, f32::INFINITY), None);
    }

    const DELAY: Duration = Duration::from_secs(30);
    const S: Duration = Duration::from_secs(1);

    #[test]
    fn paused_widget_hides_only_after_the_delay() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        assert_eq!(a.update(t0, false, true, DELAY, true), Decision::WaitFor(DELAY));
        assert_eq!(a.update(t0 + 10 * S, false, true, DELAY, true), Decision::WaitFor(20 * S));
        assert_eq!(a.update(t0 + DELAY, false, true, DELAY, true), Decision::Hide);
        // already hidden by us: nothing more to do while still paused
        assert_eq!(a.update(t0 + DELAY + S, false, true, DELAY, false), Decision::Nothing);
    }

    #[test]
    fn resume_shows_a_widget_we_hid() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        a.update(t0, false, true, DELAY, true);
        a.update(t0 + DELAY, false, true, DELAY, true);
        assert_eq!(a.update(t0 + DELAY + S, true, true, DELAY, false), Decision::Show);
        assert_eq!(a.update(t0 + DELAY + 2 * S, true, true, DELAY, true), Decision::Nothing);
    }

    #[test]
    fn disabling_the_setting_shows_a_widget_we_hid() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        a.update(t0, false, true, DELAY, true);
        a.update(t0 + DELAY, false, true, DELAY, true);
        assert_eq!(a.update(t0 + DELAY + S, false, false, DELAY, false), Decision::Show);
    }

    #[test]
    fn playing_or_disabled_never_hides() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        assert_eq!(a.update(t0, true, true, DELAY, true), Decision::Nothing);
        assert_eq!(a.update(t0 + 2 * DELAY, true, true, DELAY, true), Decision::Nothing);
        assert_eq!(a.update(t0, false, false, DELAY, true), Decision::Nothing);
        assert_eq!(a.update(t0 + 2 * DELAY, false, false, DELAY, true), Decision::Nothing);
    }

    #[test]
    fn manual_hide_is_not_undone_by_resume() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        a.update(t0, false, true, DELAY, true);
        a.update(t0 + DELAY, false, true, DELAY, true); // auto-hidden
        a.manual(t0 + DELAY + S); // user hides it again from the tray
        assert_eq!(a.update(t0 + DELAY + 2 * S, true, true, DELAY, false), Decision::Nothing);
    }

    #[test]
    fn user_hidden_widget_is_left_alone_while_paused_and_on_resume() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        assert_eq!(a.update(t0, false, true, DELAY, false), Decision::Nothing);
        assert_eq!(a.update(t0 + 2 * DELAY, false, true, DELAY, false), Decision::Nothing);
        assert_eq!(a.update(t0 + 2 * DELAY + S, true, true, DELAY, false), Decision::Nothing);
    }

    #[test]
    fn manual_show_while_paused_restarts_the_delay() {
        let (mut a, t0) = (AutoHide::default(), Instant::now());
        a.update(t0, false, true, DELAY, true);
        a.update(t0 + DELAY, false, true, DELAY, true); // auto-hidden
        let t1 = t0 + DELAY + 5 * S;
        a.manual(t1); // user shows it from the tray
        assert_eq!(a.update(t1, false, true, DELAY, true), Decision::WaitFor(DELAY));
        assert_eq!(a.update(t1 + DELAY, false, true, DELAY, true), Decision::Hide);
    }
}
