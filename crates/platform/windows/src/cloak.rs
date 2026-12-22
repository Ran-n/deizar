/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 10:42:18.386593
+ Revised: 	2026/12/22 20:54:34.403636
*/

//! Keeping a window off the screen while it is still drawn: a cloaked window is composed and painted
//! as usual but not shown, nor in the taskbar or Alt+Tab, until it is uncloaked.

use std::io;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DWMWA_CLOAKED, DwmGetWindowAttribute, DwmSetWindowAttribute};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, GWL_STYLE, GetWindowLongPtrW, IsWindowVisible, SetWindowsHookExW, WH_CALLWNDPROC,
    WM_CREATE, WM_SHOWWINDOW, WS_CAPTION, WS_CHILD,
};

/// Cloaks (`true`) or uncloaks the top-level window `hwnd` of this process.
#[expect(clippy::fn_params_excessive_bools, reason = "the state being set, not a switch between two behaviours")]
pub fn set_cloaked(hwnd: isize, cloaked: bool) -> io::Result<()> {
    let value = i32::from(cloaked);
    // SAFETY: a window handle and a BOOL of the size given.
    let result = unsafe {
        DwmSetWindowAttribute(hwnd as HWND, DWMWA_CLOAK as u32, (&raw const value).cast(), size_of::<i32>() as u32)
    };
    if result < 0 { Err(io::Error::from_raw_os_error(result)) } else { Ok(()) }
}

/// Whether the window `hwnd` is cloaked, by this process or by Windows.
pub fn is_cloaked(hwnd: isize) -> io::Result<bool> {
    let mut cloaked: u32 = 0;
    // SAFETY: a window handle and a u32 of the size given to fill.
    let result = unsafe {
        DwmGetWindowAttribute(hwnd as HWND, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), size_of::<u32>() as u32)
    };
    if result < 0 { Err(io::Error::from_raw_os_error(result)) } else { Ok(cloaked != 0) }
}

/// Whether the window `hwnd` is shown (cloaked or not): what it draws then reaches its surface.
pub fn is_shown(hwnd: isize) -> bool {
    // SAFETY: any window handle; a stale one answers false.
    unsafe { IsWindowVisible(hwnd as HWND) != 0 }
}

/// Cloaks every top-level window this thread creates or shows, from the first `WM_CREATE` on, for the
/// UI tests: the window renders and takes posted messages, but never reaches the screen, the taskbar or
/// Alt+Tab. Never used by the app itself; the hook stays for the process' life.
pub fn hide_windows_of_this_thread() -> io::Result<()> {
    unsafe extern "system" fn watch(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        // a non-negative code carries a message about to reach a window procedure
        if code >= 0 {
            // SAFETY: for WH_CALLWNDPROC, `lparam` points to the CWPSTRUCT of the message.
            let message = unsafe { &*(lparam as *const CWPSTRUCT) };
            cloak_if_top_level(message);
        }
        // SAFETY: passes the message on, as every hook must.
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }
    // SAFETY: a hook procedure in this module, on this thread only.
    let hook = unsafe { SetWindowsHookExW(WH_CALLWNDPROC, Some(watch), std::ptr::null_mut(), GetCurrentThreadId()) };
    if hook.is_null() { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// Cloaks the window a creation or show message is for, when it is a top-level window with a title bar:
/// the helper windows of the UI toolkit have none, and DWM refuses to cloak them.
fn cloak_if_top_level(message: &CWPSTRUCT) {
    let showing = message.message == WM_SHOWWINDOW && message.wParam != 0;
    if message.message != WM_CREATE && !showing {
        return;
    }
    // SAFETY: a window handle Windows is delivering a message to.
    let style = unsafe { GetWindowLongPtrW(message.hwnd, GWL_STYLE) } as u32;
    if style & WS_CHILD == 0
        && style & WS_CAPTION == WS_CAPTION
        && let Err(error) = set_cloaked(message.hwnd as isize, true)
    {
        // inside a window hook there is no caller to hand the error to
        log::warn!("the test window could not be cloaked: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::{is_cloaked, is_shown, set_cloaked};
    use crate::test_window::Hidden;

    #[test]
    fn a_window_is_cloaked_and_uncloaked() {
        let window = Hidden::new();
        assert!(!is_shown(window.0), "created hidden");
        assert!(!is_cloaked(window.0).unwrap());
        set_cloaked(window.0, true).unwrap();
        assert!(is_cloaked(window.0).unwrap());
        set_cloaked(window.0, false).unwrap();
        assert!(!is_cloaked(window.0).unwrap());
    }

    #[test]
    fn a_window_that_is_gone_is_an_error() {
        let gone = Hidden::new().0;
        assert!(is_cloaked(gone).is_err());
        assert!(set_cloaked(gone, true).is_err());
        assert!(!is_shown(gone));
    }
}
