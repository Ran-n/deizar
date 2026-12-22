/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:50:02.406950
+ Revised: 	2026/12/22 17:50:02.406950
*/

//! The converter: opening at now, steps, typed times, the spring gap, and moving it to another clock.

use deizar_config::{Language, SavedConverter, Settings};
use deizar_ui_shared::ui::Board;
use slint::ComponentHandle;

use super::{saved, scene_with, tiles};

#[test]
fn the_converter_opens_at_now_and_moves_every_clock() {
    let scene = scene_with(saved(&[("ES", None), ("JP", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.invoke_convert_from(0);
    assert!(board.get_converting());
    assert_eq!(board.get_converter_time().as_str(), "10:00");
    assert_eq!(board.get_converter_date().as_str(), "Tue 22 Dec 2026");
    assert!(tiles(&scene.window)[0].reference);
    board.invoke_shift(60);
    assert_eq!(tiles(&scene.window)[1].time.as_str(), "19:00");
    board.invoke_set_time("21:30".into());
    assert_eq!(tiles(&scene.window)[1].time.as_str(), "05:30");
    assert_eq!(tiles(&scene.window)[1].detail.as_str(), "+8 · tomorrow");
    let converter = scene.settings.read(|settings| settings.converter.clone());
    assert_eq!(converter, Some(SavedConverter { reference: 0, time: "2026-12-22T21:30".to_owned() }));
    board.invoke_close_converter();
    assert!(!board.get_converting());
    assert_eq!(tiles(&scene.window)[1].time.as_str(), "18:00", "back to now");
    assert_eq!(scene.settings.read(|settings| settings.converter.clone()), None);
}

#[test]
fn a_typed_time_that_isnt_one_is_answered_and_changes_nothing() {
    let scene = scene_with(saved(&[("ES", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.invoke_convert_from(0);
    board.invoke_set_time("noon".into());
    assert!(board.get_converter_error().contains("9:30"));
    assert_eq!(board.get_converter_time().as_str(), "10:00");
    board.invoke_shift(15);
    assert_eq!(board.get_converter_error().as_str(), "", "the next change clears it");
}

#[test]
fn a_time_in_the_spring_gap_is_noted() {
    let converter = SavedConverter { reference: 0, time: "2026-03-29T02:30".to_owned() };
    let scene = scene_with(Settings { converter: Some(converter), ..saved(&[("ES", None)]) }, Language::English);
    let board = scene.window.global::<Board>();
    assert!(board.get_converting(), "the saved converter opens again");
    assert!(board.get_converter_note().contains("03:30"), "{}", board.get_converter_note());
    assert_eq!(tiles(&scene.window)[0].time.as_str(), "03:30");
}

#[test]
fn moving_the_converter_to_another_clock_keeps_the_instant() {
    let scene = scene_with(saved(&[("ES", None), ("JP", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.invoke_convert_from(0);
    board.invoke_set_time("12:00".into());
    board.invoke_convert_from(1);
    assert_eq!(board.get_converter_time().as_str(), "20:00");
    assert_eq!(tiles(&scene.window)[0].time.as_str(), "12:00");
    assert!(tiles(&scene.window)[1].reference);
}
