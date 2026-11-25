pub mod app;
pub mod autostart;
pub mod error;
pub mod hotkeys;
pub mod media;
pub mod palette;
pub mod settings;
pub mod tray;
pub mod widget_window;
mod win32;

pub mod ui {
    slint::include_modules!();
}
