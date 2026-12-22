/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:38:17.097092
+ Revised: 	2026/12/22 23:38:17.097092
*/

//! The title bar follows the app's look, not Windows' own light or dark setting: at the start, and
//! after a switch in Settings (`ui/workspace/src/theme.rs`).

use deizar_windows::frame::has_dark_title_bar;

use crate::harness::Run;
use crate::setup::Setup;

/// The look buttons in Settings › Appearance, their centres in client pixels at 960 px wide.
const LIGHT_BUTTON: (i32, i32) = (88, 143);
const DARK_BUTTON: (i32, i32) = (183, 143);
/// The gear button at the top right of the home page at 960 px wide.
const GEAR: (i32, i32) = (929, 29);

fn dark_title_bar(run: &Run) -> bool {
    has_dark_title_bar(run.hwnd).expect("the window's title bar can be read")
}

#[test]
fn the_title_bar_follows_the_look_at_the_start_and_after_a_switch() {
    let run = Run::start(Setup::new("light", "en").sized(960, 600));
    let home = run.settled_capture();
    assert!(!dark_title_bar(&run), "the light look starts with a dark title bar");

    run.click(GEAR.0, GEAR.1);
    let settings = run.settled_after(&home);
    run.click(DARK_BUTTON.0, DARK_BUTTON.1);
    let dark = run.settled_after(&settings);
    assert!(dark_title_bar(&run), "switching to the dark look leaves a light title bar");

    run.click(LIGHT_BUTTON.0, LIGHT_BUTTON.1);
    run.settled_after(&dark);
    assert!(!dark_title_bar(&run), "switching back to the light look leaves a dark title bar");
    run.quit();
}

#[test]
fn the_dark_look_starts_with_a_dark_title_bar() {
    let run = Run::start(Setup::new("dark", "en").sized(960, 600));
    let dark = dark_title_bar(&run);
    run.quit();
    assert!(dark, "the dark look starts with a light title bar");
}
