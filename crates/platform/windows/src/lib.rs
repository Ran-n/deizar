/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.459006
+ Revised: 	2026/12/22 23:38:01.896003
*/

//! Every Win32 call the app makes, each wrapped in a small function named after what it does: reading
//! and writing registry values (`registry`), starting a program with administrator rights
//! (`elevation`), keeping a window off the screen while it is drawn (`cloak`) until its first paint
//! (`first_paint`), opening a file or link with its default program and reaching the terminal
//! (`shell`), the screens' work areas (`screen`), and whether a title bar is dark (`frame`). When to call them is decided where they are
//! used. Off Windows the crate is empty.

#[cfg(windows)]
pub mod cloak;
#[cfg(windows)]
pub mod elevation;
#[cfg(windows)]
pub mod first_paint;
#[cfg(windows)]
pub mod frame;
#[cfg(windows)]
pub mod registry;
#[cfg(windows)]
pub mod screen;
#[cfg(windows)]
pub mod shell;
#[cfg(all(windows, test))]
mod test_window;

/// `text` as a NUL-terminated UTF-16 string, as the `W` functions take it.
#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
