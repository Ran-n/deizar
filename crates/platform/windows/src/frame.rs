/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:38:01.784005
+ Revised: 	2026/12/22 23:38:01.784005
*/

//! What Windows draws around a window: whether its title bar is dark. The app sets it through its
//! windowing backend (`ui/workspace/src/theme.rs`); this reads it back, for the tests that check it.

use std::io;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmGetWindowAttribute};

/// Whether the title bar of `hwnd` is drawn dark.
pub fn has_dark_title_bar(hwnd: isize) -> io::Result<bool> {
    let mut value = 0i32;
    // SAFETY: a window handle and room for the 4-byte BOOL DWM writes.
    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd as HWND,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw mut value).cast(),
            size_of::<i32>() as u32,
        )
    };
    if result < 0 { Err(io::Error::from_raw_os_error(result)) } else { Ok(value != 0) }
}

#[cfg(test)]
mod tests {
    use super::has_dark_title_bar;
    use crate::test_window::Hidden;

    #[test]
    fn a_new_window_has_windows_light_title_bar_until_told_otherwise() {
        assert!(!has_dark_title_bar(Hidden::new().0).unwrap());
    }

    #[test]
    fn a_window_that_is_gone_is_an_error() {
        let gone = Hidden::new().0;
        assert!(has_dark_title_bar(gone).is_err());
    }
}
