// SPDX-License-Identifier: GPL-3.0-only
//! Tray icon and menu: same entries, labels and order as legacy `lib.rs`.
use std::cell::RefCell;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::core::w;

use crate::{settings, settings_window, widget_window};

struct Tray {
    _icon: TrayIcon,
    lock: CheckMenuItem,
    click_through: CheckMenuItem,
    funky: CheckMenuItem,
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

/// Build the tray on the UI thread. Menu clicks arrive on tray-icon's own
/// window proc and are re-posted onto the Slint event loop (no polling).
pub fn init() -> Result<(), Box<dyn std::error::Error>> {
    let s = settings::load();
    let lock = CheckMenuItem::with_id("toggle_lock", "Lock widget", true, s.window.locked, None);
    let click_through =
        CheckMenuItem::with_id("toggle_click_through", "Click-through", true, s.window.click_through, None);
    let funky = CheckMenuItem::with_id("toggle_funky", "🪩 Funky Mode", true, s.appearance.funky_mode, None);
    let menu = Menu::with_items(&[
        &MenuItem::with_id("show_widget", "Show widget", true, None),
        &MenuItem::with_id("hide_widget", "Hide widget", true, None),
        &MenuItem::with_id("open_settings", "Open settings", true, None),
        &PredefinedMenuItem::separator(),
        &lock,
        &click_through,
        &funky,
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("quit", "Quit", true, None),
    ])?;

    let tray = TrayIconBuilder::new()
        .with_icon(tray_icon()?)
        .with_menu(Box::new(menu))
        .with_tooltip("Discify")
        .with_menu_on_left_click(true)
        .build()?;

    MenuEvent::set_event_handler(Some(|e: MenuEvent| {
        let _ = slint::invoke_from_event_loop(move || on_menu(e.id.as_ref()));
    }));
    TRAY.with_borrow_mut(|t| *t = Some(Tray { _icon: tray, lock, click_through, funky }));
    Ok(())
}

/// White mark on a dark taskbar, black on a light one (docs/design/branding.md),
/// at the PNG size closest above the tray's 16 px x DPI scale.
/// shortcut: read once at startup, a taskbar theme/DPI change needs a restart.
fn tray_icon() -> Result<Icon, Box<dyn std::error::Error>> {
    macro_rules! png {
        ($c:literal, $s:literal) => {
            ($s, &include_bytes!(concat!("../assets/brand/png/tray-", $c, "-", $s, ".png"))[..])
        };
    }
    let white = [png!("white", 16), png!("white", 20), png!("white", 24), png!("white", 32), png!("white", 48)];
    let black = [png!("black", 16), png!("black", 20), png!("black", 24), png!("black", 32), png!("black", 48)];
    let set = if taskbar_is_light() { black } else { white };
    let want = 16 * unsafe { GetDpiForSystem() } / 96;
    let bytes = pick_size(&set, want);
    let png = image::load_from_memory(bytes)?.to_rgba8();
    Ok(Icon::from_rgba(png.to_vec(), png.width(), png.height())?)
}

/// Smallest icon at least `want` px, else the largest.
fn pick_size<'a>(set: &[(u32, &'a [u8])], want: u32) -> &'a [u8] {
    set.iter().find(|(s, _)| *s >= want).unwrap_or(&set[set.len() - 1]).1
}

/// `SystemUsesLightTheme` = 1 means a light taskbar; missing = dark (Windows default).
fn taskbar_is_light() -> bool {
    let mut value = 0u32;
    let mut size = 4u32;
    let found = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    found.is_ok() && value == 1
}

/// Save the widget position, remove the tray icon and end the event loop.
pub fn quit() {
    widget_window::save_position();
    // Drop the icon now so no ghost icon stays in the tray.
    TRAY.with_borrow_mut(Option::take);
    let _ = slint::quit_event_loop();
}

/// Apply a check item's new state; put the checkbox back if `apply` fails
/// (legacy lib.rs does the same for lock, click-through and Funky).
fn toggle_check(item: impl Fn(&Tray) -> &CheckMenuItem, apply: impl FnOnce(bool) -> bool) {
    let Some(next) = TRAY.with_borrow(|t| t.as_ref().map(|t| item(t).is_checked())) else { return };
    if !apply(next) {
        TRAY.with_borrow(|t| {
            if let Some(t) = t {
                item(t).set_checked(!next);
            }
        });
    }
}

fn on_menu(id: &str) {
    match id {
        "show_widget" => widget_window::show(),
        "hide_widget" => widget_window::hide(),
        "open_settings" => settings_window::show(),
        "toggle_lock" => toggle_check(|t| &t.lock, widget_window::set_locked),
        "toggle_click_through" => toggle_check(|t| &t.click_through, widget_window::set_click_through),
        "toggle_funky" => toggle_check(|t| &t.funky, set_funky_mode),
        "quit" => quit(),
        _ => {}
    }
    settings_window::refresh();
}

/// Flip Funky Mode (hotkey).
pub fn toggle_funky() {
    if set_funky_mode(!settings::load().appearance.funky_mode) {
        sync();
        settings_window::refresh();
    }
}

/// The one path that turns Funky Mode on/off (tray, hotkey, settings window):
/// saves it, then creates or removes the overlays.
pub fn set_funky_mode(enabled: bool) -> bool {
    let saved =
        settings::update(|s| s.appearance.funky_mode = enabled).inspect_err(|e| eprintln!("tray: funky mode not saved: {e}")).is_ok();
    if saved {
        crate::funky::sync(enabled);
    }
    saved
}

/// Keep the checkboxes truthful after a change made elsewhere.
pub fn sync() {
    let s = settings::load();
    TRAY.with_borrow(|t| {
        if let Some(t) = t {
            t.lock.set_checked(s.window.locked);
            t.click_through.set_checked(s.window.click_through);
            t.funky.set_checked(s.appearance.funky_mode);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_size_takes_smallest_icon_not_below_the_target() {
        let set: [(u32, &[u8]); 3] = [(16, b"a"), (24, b"b"), (32, b"c")];
        assert_eq!(pick_size(&set, 16), b"a");
        assert_eq!(pick_size(&set, 20), b"b"); // 125 %
        assert_eq!(pick_size(&set, 32), b"c");
        assert_eq!(pick_size(&set, 64), b"c"); // above every size: largest
    }
}
