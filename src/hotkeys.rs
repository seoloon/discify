// SPDX-License-Identifier: GPL-3.0-only
//! Global shortcuts: Ctrl+Alt+D toggles the widget, Ctrl+Alt+F toggles Funky Mode.
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::{tray, widget_window};

/// Register both shortcuts; failures are logged, never fatal. Call on the UI
/// thread (the hotkeys' hidden window is pumped by the Slint event loop).
pub fn init() {
    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => m,
        Err(e) => return eprintln!("Impossible d'initialiser les raccourcis globaux : {e}"),
    };
    let mods = Some(Modifiers::CONTROL | Modifiers::ALT);
    let widget = HotKey::new(mods, Code::KeyD);
    let funky = HotKey::new(mods, Code::KeyF);
    for (hotkey, name) in [(widget, "Ctrl+Alt+D"), (funky, "Ctrl+Alt+F")] {
        if let Err(e) = manager.register(hotkey) {
            eprintln!("Impossible d'enregistrer le raccourci global {name} : {e}");
        }
    }
    let (widget, funky) = (widget.id(), funky.id());
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state != HotKeyState::Pressed {
            return;
        }
        let _ = slint::invoke_from_event_loop(move || match e.id {
            id if id == widget => widget_window::toggle(),
            id if id == funky => tray::toggle_funky(),
            _ => {}
        });
    }));
    // Registered for the whole process lifetime; dropping would unregister.
    std::mem::forget(manager);
}
