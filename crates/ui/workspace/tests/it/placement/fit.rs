/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:14.475945
+ Revised: 	2026/12/22 19:44:16.910369
*/

//! The fitting maths on synthetic work areas: where a first start puts the window, and where a saved
//! place lands when the screen moved, shrank or is too small.

use deizar_config::WindowPlace;
use deizar_ui_workspace::placement::{Frame, Placement, WorkArea, place, restore};

fn screen(width: u32, height: u32) -> WorkArea {
    WorkArea { left: 0, top: 0, width, height, scale: 1.0 }
}

fn saved(x: i32, y: i32, width: u32, height: u32) -> WindowPlace {
    WindowPlace { x, y, width, height, maximized: false }
}

fn window(x: i32, y: i32, width: f32, height: f32) -> Placement {
    Placement::Window { x, y, width, height, maximized: false }
}

#[test]
fn a_first_start_centres_the_preferred_size_on_a_large_screen() {
    assert_eq!(place(&screen(1920, 1080), Frame::default()), window(480, 240, 960.0, 600.0));
}

#[test]
fn the_title_bar_and_borders_count_in_the_centring() {
    let frame = Frame { left: 8, top: 31, right: 8, bottom: 8 };
    assert_eq!(place(&screen(1920, 1080), frame), window(472, 220, 960.0, 600.0));
}

#[test]
fn a_small_screen_shrinks_the_window_to_leave_the_margin() {
    assert_eq!(place(&screen(1000, 700), Frame::default()), window(24, 50, 952.0, 600.0));
}

#[test]
fn a_screen_below_the_minimum_maximises_with_a_lower_minimum() {
    let placement = place(&screen(400, 300), Frame::default());
    assert_eq!(placement, Placement::Maximized { min_width: 400.0, min_height: 300.0 });
}

#[test]
fn the_minimum_of_a_maximised_window_leaves_room_for_its_frame() {
    let frame = Frame { left: 8, top: 31, right: 8, bottom: 8 };
    let placement = place(&screen(400, 300), frame);
    assert_eq!(placement, Placement::Maximized { min_width: 384.0, min_height: 261.0 });
}

#[test]
fn a_high_scale_screen_is_fitted_in_its_logical_size() {
    let area = WorkArea { left: 0, top: 0, width: 3840, height: 2160, scale: 2.0 };
    assert_eq!(place(&area, Frame::default()), window(960, 480, 960.0, 600.0));
}

#[test]
fn a_saved_place_on_its_screen_is_kept() {
    let kept = restore(&saved(100, 100, 800, 500), &screen(1920, 1080), Frame::default());
    assert_eq!(kept, Some(window(100, 100, 800.0, 500.0)));
}

#[test]
fn an_off_screen_window_is_moved_wholly_onto_the_screen() {
    let kept = restore(&saved(5000, -300, 800, 500), &screen(1920, 1080), Frame::default());
    assert_eq!(kept, Some(window(1120, 0, 800.0, 500.0)));
}

#[test]
fn a_window_on_a_screen_that_shrank_is_fitted_to_it() {
    let kept = restore(&saved(1500, 100, 800, 500), &screen(1000, 700), Frame::default());
    assert_eq!(kept, Some(window(200, 100, 800.0, 500.0)));
}

#[test]
fn a_saved_size_is_lifted_to_the_minimum() {
    let kept = restore(&saved(0, 0, 100, 50), &screen(1920, 1080), Frame::default());
    assert_eq!(kept, Some(window(0, 0, 420.0, 320.0)));
}

#[test]
fn a_saved_size_larger_than_the_screen_is_held_to_it() {
    let kept = restore(&saved(0, 0, 3000, 500), &screen(1920, 1080), Frame::default());
    assert_eq!(kept, Some(window(0, 0, 1920.0, 500.0)));
}

#[test]
fn a_maximised_place_comes_back_maximised() {
    let maximised = WindowPlace { maximized: true, ..saved(10, 10, 900, 550) };
    let kept = restore(&maximised, &screen(1920, 1080), Frame::default());
    assert_eq!(kept, Some(Placement::Window { x: 10, y: 10, width: 900.0, height: 550.0, maximized: true }));
}

#[test]
fn a_screen_below_the_minimum_gives_up_on_the_saved_place() {
    assert_eq!(restore(&saved(0, 0, 800, 500), &screen(400, 300), Frame::default()), None);
}
