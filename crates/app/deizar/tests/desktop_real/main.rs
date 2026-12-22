/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:14:45.343034
+ Revised: 	2026/12/22 20:14:45.454202
*/

//! The opt-in real-input group: what posted messages can't prove. Each test takes over the real mouse
//! (`SendInput`, `SetCursorPos`) for its duration, so step away while it runs; the pointer is put back
//! afterwards. Run it with `cargo test --test desktop_real -- --ignored --test-threads=1`.

#[path = "../desktop/harness.rs"]
#[expect(dead_code, reason = "this group uses the harness's start, capture and quit, not its posted clicks")]
mod harness;
#[path = "../desktop/setup.rs"]
mod setup;

use std::thread;
use std::time::Duration;

use deizar_desktop::real_input::{pointer, screen};
use harness::Run;
use setup::Setup;

/// The gear button at the top right of the home page, in client pixels of a window 960 wide.
const GEAR: (i32, i32) = (929, 29);
/// How far the title bar test drags the window, in screen pixels.
const DRAG: (i32, i32) = (120, 60);

#[test]
#[ignore = "takes over the real mouse; run with --ignored --test-threads=1"]
fn a_real_click_on_the_gear_opens_settings() {
    let run = Run::start(Setup::new("light", "en").sized(960, 600).shown());
    let before = run.settled_capture();
    let _pointer = pointer::Cursor::keep().unwrap();
    let (x, y) = screen::client_to_screen(run.hwnd, GEAR).unwrap();
    pointer::click(x, y, &pointer::of_process(run.pid)).unwrap();
    // settled_after fails the test when the click changed nothing
    run.settled_after(&before);
    run.quit();
}

#[test]
#[ignore = "takes over the real mouse; run with --ignored --test-threads=1"]
fn dragging_the_title_bar_moves_the_window() {
    let run = Run::start(Setup::new("light", "en").sized(960, 600).shown());
    let _pointer = pointer::Cursor::keep().unwrap();
    let target = pointer::of_process(run.pid);
    let start = screen::window_area(run.hwnd).unwrap();
    // the title bar is above the client area; 12 px down is well inside it
    let grab = (start.left + 300, start.top + 12);
    let to = (grab.0 + DRAG.0, grab.1 + DRAG.1);
    let dragged = pointer::drag(grab, to, &target);
    thread::sleep(Duration::from_millis(500));
    let moved = screen::window_area(run.hwnd).unwrap();
    // put the window back as it was, whatever the check below says
    let back = pointer::drag(to, grab, &target);
    thread::sleep(Duration::from_millis(500));
    dragged.unwrap();
    back.unwrap();
    assert_eq!((moved.left - start.left, moved.top - start.top), DRAG, "the title bar drag didn't move the window");
    run.quit();
}
