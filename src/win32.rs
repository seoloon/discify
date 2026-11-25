//! Win32 bits winit does not expose: keeping the widget out of the taskbar
//! and Alt-Tab (`WS_EX_TOOLWINDOW`), and the screen cursor position.
use slint::winit_030::winit;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetCursorPos, GetWindowLongPtrW, STYLESTRUCT, SetWindowLongPtrW, WM_STYLECHANGING, WS_EX_APPWINDOW,
    WS_EX_TOOLWINDOW,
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
