// SPDX-License-Identifier: GPL-3.0-only
pub mod app;
pub mod audio;
pub mod autostart;
pub mod cover_fx;
pub mod error;
pub mod funky;
pub mod hotkeys;
pub mod layouts;
pub mod media;
pub mod palette;
pub mod settings;
pub mod settings_window;
pub mod tray;
pub mod update;
mod update_prompt;
pub mod widget_window;
mod win32;

pub mod ui {
    slint::include_modules!();
}
