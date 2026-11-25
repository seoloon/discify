#![allow(dead_code)]

mod error;
mod palette;
mod settings;

use slint::ComponentHandle;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    WidgetWindow::new()?.run()
}
