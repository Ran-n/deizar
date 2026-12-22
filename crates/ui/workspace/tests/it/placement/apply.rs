/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:20.057280
+ Revised: 	2026/12/22 19:44:17.130513
*/

//! `apply_with` on a headless window: a screen that can't be read keeps the defaults, and a screen too
//! small for the minimum lowers the window's minimum to what the screen holds.

use deizar_ui_shared::ui::AppWindow;
use deizar_ui_workspace::placement::{Frame, WorkArea, apply_with};
use slint::ComponentHandle;

#[test]
fn an_unreadable_screen_keeps_the_default_minimum() {
    i_slint_backend_testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    apply_with(&window, Err("no screen".to_owned()));
    assert_eq!((window.get_fit_min_width(), window.get_fit_min_height()), (420.0, 320.0));
    assert!(!window.window().is_maximized());
}

#[test]
fn a_screen_below_the_minimum_lowers_the_minimum_to_fit_it() {
    i_slint_backend_testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    let area = WorkArea { left: 0, top: 0, width: 400, height: 300, scale: 1.0 };
    apply_with(&window, Ok((area, Frame::default())));
    assert_eq!((window.get_fit_min_width(), window.get_fit_min_height()), (400.0, 300.0));
}
