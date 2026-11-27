// SPDX-License-Identifier: GPL-3.0-only
//! Win32 bits winit does not expose: keeping the widget out of the taskbar
//! and Alt-Tab (`WS_EX_TOOLWINDOW`), the screen cursor position and the
//! primary monitor's work area, and whether Windows animations are on.
use slint::winit_030::winit;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetCursorPos, GetWindowLongPtrW, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, STYLESTRUCT, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetWindowLongPtrW, SystemParametersInfoW, WINDOW_EX_STYLE, WM_STYLECHANGING, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    WS_OVERLAPPEDWINDOW,
};

fn hwnd(window: &winit::window::Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Cursor position in physical screen pixels.
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok().map(|_| (p.x, p.y))
}

/// Outer top-left (physical px) that centres a framed window with a `w` x `h`
/// logical client area on the primary monitor's work area.
pub fn centred_on_primary(w: f64, h: f64) -> Option<(i32, i32)> {
    let mut work = RECT::default();
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut work).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).ok()?;
        let dpi = GetDpiForSystem();
        let scale = f64::from(dpi) / 96.0;
        let mut r = RECT { left: 0, top: 0, right: (w * scale).round() as i32, bottom: (h * scale).round() as i32 };
        AdjustWindowRectExForDpi(&mut r, WS_OVERLAPPEDWINDOW, false, WINDOW_EX_STYLE(0), dpi).ok()?;
        let (ow, oh) = (r.right - r.left, r.bottom - r.top);
        Some((work.left + (work.right - work.left - ow) / 2, work.top + (work.bottom - work.top - oh) / 2))
    }
}


/// Windows « Effets d'animation » (Accessibility > Visual effects); on if unreadable.
pub fn animations_enabled() -> bool {
    let mut on = windows::core::BOOL(1);
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_err() || on.as_bool()
}

fn tool_style(ex: u32) -> u32 {
    (ex | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0
}

/// Hide the window from the taskbar and Alt-Tab. winit rewrites `GWL_EXSTYLE`
/// from its own flags on every show/hide/hittest change, so a subclass keeps
/// forcing the tool-window bit back in on each `WM_STYLECHANGING`.
pub fn make_tool_window(window: &winit::window::Window) {
    let Some(hwnd) = hwnd(window) else { return };
    unsafe {
        if !SetWindowSubclass(hwnd, Some(keep_tool_window), 1, 0).as_bool() {
            eprintln!("win32: SetWindowSubclass failed");
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, tool_style(ex) as isize);
    }
}

unsafe extern "system" fn keep_tool_window(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_STYLECHANGING && wparam.0 as i32 == GWL_EXSTYLE.0 {
        let s = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
        s.styleNew = tool_style(s.styleNew);
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
