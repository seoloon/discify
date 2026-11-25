//! Tray icon and menu: same entries, labels and order as legacy `lib.rs`.
use std::cell::RefCell;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::core::w;

use crate::{settings, widget_window};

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
    let lock = CheckMenuItem::with_id("toggle_lock", "Verrouiller le widget", true, s.window.locked, None);
    let click_through =
        CheckMenuItem::with_id("toggle_click_through", "Click-through", true, s.window.click_through, None);
    let funky = CheckMenuItem::with_id("toggle_funky", "🪩 Funky Mode", true, s.appearance.funky_mode, None);
    let menu = Menu::with_items(&[
        &MenuItem::with_id("show_widget", "Afficher le widget", true, None),
        &MenuItem::with_id("hide_widget", "Masquer le widget", true, None),
        &MenuItem::with_id("open_settings", "Ouvrir les paramètres", true, None),
        &PredefinedMenuItem::separator(),
        &lock,
        &click_through,
        &funky,
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("quit", "Quitter", true, None),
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

fn checked(f: impl FnOnce(&Tray) -> &CheckMenuItem) -> bool {
    TRAY.with_borrow(|t| t.as_ref().is_some_and(|t| f(t).is_checked()))
}

fn on_menu(id: &str) {
    match id {
        "show_widget" => widget_window::show(),
        "hide_widget" => widget_window::hide(),
        // shortcut: no settings window until Task 6.
        "open_settings" => eprintln!("tray: settings window not implemented yet"),
        "toggle_lock" => widget_window::set_locked(checked(|t| &t.lock)),
        "toggle_click_through" => widget_window::set_click_through(checked(|t| &t.click_through)),
        "toggle_funky" => set_funky(checked(|t| &t.funky)),
        "quit" => {
            widget_window::save_position();
            let _ = slint::quit_event_loop();
        }
        _ => {}
    }
}

/// Flip Funky Mode (hotkey). The overlay itself is Task 7.
pub fn toggle_funky() {
    let next = !settings::load().appearance.funky_mode;
    set_funky(next);
    set_funky_checked(next);
}

fn set_funky(enabled: bool) {
    if let Err(e) = settings::update(|s| s.appearance.funky_mode = enabled) {
        eprintln!("tray: funky mode not saved: {e}");
        set_funky_checked(!enabled);
    }
}

/// Keep the tray checkbox truthful when Funky Mode changes elsewhere.
pub fn set_funky_checked(checked: bool) {
    TRAY.with_borrow(|t| {
        if let Some(t) = t {
            t.funky.set_checked(checked);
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
