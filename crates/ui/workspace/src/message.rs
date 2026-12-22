/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.444386
+ Revised: 	2026/12/22 20:33:45.444386
*/

//! The message line over the page: what went wrong (or what was done) the last time something was
//! asked. It stays until it is closed or the page changes.

use deizar_ui_shared::ui::AppWindow;

pub fn show_error(window: &AppWindow, text: &str) {
    window.set_message(text.into());
    window.set_message_is_error(true);
}

pub fn show_status(window: &AppWindow, text: &str) {
    window.set_message(text.into());
    window.set_message_is_error(false);
}

pub fn clear(window: &AppWindow) {
    window.set_message("".into());
}
