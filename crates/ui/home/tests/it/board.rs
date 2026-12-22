/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:50:01.770413
+ Revised: 	2026/12/22 17:50:01.770413
*/

//! The board: the first start and its saved places, the tiles' words and sky, the minute redraw, remove and
//! move, an emptied board, and a save that fails.

use std::sync::Arc;

use deizar_clock::FixedClock;
use deizar_config::{ConfigStore, Language, Settings};
use deizar_ui_home::{Surroundings, wire};
use deizar_ui_shared::ui::{AppWindow, Board, Sky};
use deizar_ui_workspace::SharedSettings;
use slint::ComponentHandle;

use super::{NOW, labels, open, saved, scene, scene_with, tiles};

#[test]
fn the_first_start_shows_spain_first_and_saves_the_board() {
    let scene = scene();
    assert_eq!(
        labels(&scene.window),
        ["Spain", "United States", "Brazil", "United Kingdom", "India", "China", "Japan", "Australia"]
    );
    let first = &tiles(&scene.window)[0];
    assert_eq!((first.time.as_str(), first.suffix.as_str(), first.detail.as_str()), ("10:00", "", "same time"));
    assert!(scene.settings.read(|settings| settings.board_set_up));
    assert_eq!(scene.settings.read(|settings| settings.places.len()), 8);
    assert_eq!(scene.home.saved_places()[0].country, "ES");
}

#[test]
fn a_tile_shows_its_offset_its_day_and_its_sky() {
    let scene =
        scene_with(saved(&[("JP", None), ("US", Some(("Los Angeles", "America/Los_Angeles")))]), Language::English);
    let [japan, los_angeles] = tiles(&scene.window).try_into().unwrap();
    assert_eq!((japan.time.as_str(), japan.detail.as_str()), ("18:00", "+8"));
    assert_eq!(japan.sky, Sky::Night, "18:00 in Tokyo in December is after sunset");
    assert_eq!((los_angeles.time.as_str(), los_angeles.detail.as_str()), ("01:00", "\u{2212}9"));
    assert_eq!(los_angeles.label.as_str(), "Los Angeles");
    assert!(!japan.sky_text.is_empty());
}

#[test]
fn the_clock_format_and_the_language_change_the_words() {
    let scene =
        scene_with(Settings { clock: deizar_config::ClockFormat::H12, ..saved(&[("JP", None)]) }, Language::Galician);
    let japan = &tiles(&scene.window)[0];
    assert_eq!((japan.time.as_str(), japan.suffix.as_str()), ("6:00", "p. m."));
    assert_eq!(japan.label.as_str(), "Xapón");
}

#[test]
fn the_minute_redraw_follows_the_clock() {
    let scene = scene_with(saved(&[("ES", None)]), Language::English);
    scene.clock.set("2026-12-22T09:01:00Z".parse().unwrap());
    scene.home.refresh();
    assert_eq!(tiles(&scene.window)[0].time.as_str(), "10:01");
}

#[test]
fn removing_and_moving_tiles_are_saved() {
    let scene = scene_with(saved(&[("ES", None), ("JP", None), ("BR", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.invoke_move(0, 2);
    assert_eq!(labels(&scene.window), ["Japan", "Brazil", "Spain"]);
    board.invoke_remove(1);
    assert_eq!(labels(&scene.window), ["Japan", "Spain"]);
    let saved: Vec<String> =
        scene.settings.read(|settings| settings.places.iter().map(|place| place.country.clone()).collect());
    assert_eq!(saved, ["JP", "ES"]);
    board.invoke_remove(7);
    board.invoke_move(0, 9);
    assert_eq!(labels(&scene.window), ["Japan", "Spain"], "out of range changes nothing");
}

#[test]
fn an_emptied_board_stays_empty_at_the_next_start() {
    let scene = scene_with(saved(&[("ES", None)]), Language::English);
    scene.window.global::<Board>().invoke_remove(0);
    let reopened = SharedSettings::new(ConfigStore::in_dir(scene._dir.path()), scene.settings.get(), Language::English);
    let (again, _home) = open(&reopened, &scene.clock);
    assert!(labels(&again).is_empty());
}

#[test]
fn a_saved_place_this_catalogue_hasnt_is_left_out() {
    let scene = scene_with(saved(&[("ZZ", None), ("ES", None)]), Language::English);
    assert_eq!(labels(&scene.window), ["Spain"]);
}

#[test]
fn a_save_that_fails_is_shown_on_the_message_line() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("settings");
    std::fs::write(&blocked, b"a file where the folder should be").unwrap();
    let settings = SharedSettings::new(ConfigStore::in_dir(&blocked), saved(&[("ES", None)]), Language::English);
    let window = AppWindow::new().unwrap();
    let surroundings = Surroundings {
        clock: Arc::new(FixedClock::new(NOW.parse().unwrap())),
        local: jiff::tz::TimeZone::get("Europe/Madrid").unwrap(),
        region: None,
    };
    let _home = wire(&window, &settings, surroundings);
    window.global::<Board>().invoke_remove(0);
    assert!(window.get_message_is_error());
    assert!(window.get_message().contains("Couldn't use"), "{}", window.get_message());
}
