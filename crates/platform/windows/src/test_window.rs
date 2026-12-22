/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:54:34.375151
+ Revised: 	2026/12/22 20:54:34.375151
*/

//! A real, never-shown top-level window for the tests of the modules that act on windows.

use crate::wide;
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_OVERLAPPED};

/// A top-level window of this test, never shown; destroyed on drop.
pub struct Hidden(pub isize);

impl Hidden {
    pub fn new() -> Self {
        let class = wide("STATIC");
        // SAFETY: a system window class, no parent, no menu, no creation data.
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPED,
                0,
                0,
                100,
                100,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null(), "no test window: {}", std::io::Error::last_os_error());
        Self(hwnd as isize)
    }
}

impl Drop for Hidden {
    fn drop(&mut self) {
        // SAFETY: the window this test created.
        unsafe { DestroyWindow(self.0 as _) };
    }
}
