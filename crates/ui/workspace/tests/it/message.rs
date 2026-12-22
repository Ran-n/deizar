/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:10.169815
+ Revised: 	2026/12/22 19:44:16.804152
*/

//! The message line: an error and a status set the text and its kind, and clearing empties it.

use deizar_ui_shared::ui::AppWindow;
use deizar_ui_workspace::message::{clear, show_error, show_status};

#[test]
fn an_error_and_a_status_set_the_text_and_its_kind() {
    i_slint_backend_testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    show_error(&window, "Could not save");
    assert_eq!(window.get_message().as_str(), "Could not save");
    assert!(window.get_message_is_error());
    show_status(&window, "Updated");
    assert_eq!(window.get_message().as_str(), "Updated");
    assert!(!window.get_message_is_error(), "a status is not an error");
}

#[test]
fn clearing_empties_the_line() {
    i_slint_backend_testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    show_error(&window, "Could not save");
    clear(&window);
    assert_eq!(window.get_message().as_str(), "");
}
