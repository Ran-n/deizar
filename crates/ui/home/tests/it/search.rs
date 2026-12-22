/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:50:02.054577
+ Revised: 	2026/12/22 17:50:02.054577
*/

//! Search and add: the results, the mark on a place already on the board, and an index the list hasn't.

use deizar_config::Language;
use deizar_ui_shared::ui::Board;
use slint::{ComponentHandle, Model};

use super::{labels, saved, scene_with};

#[test]
fn searching_lists_places_and_adding_one_saves_it_and_clears_the_search() {
    let scene = scene_with(saved(&[("ES", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.set_query("tokyo".into());
    board.invoke_search("tokyo".into());
    let results: Vec<_> = board.get_results().iter().collect();
    assert_eq!(results[0].title.as_str(), "Tokyo");
    assert_eq!(results[0].detail.as_str(), "Japan");
    assert!(!results[0].added);
    board.invoke_add(0);
    assert_eq!(labels(&scene.window), ["Spain", "Tokyo"]);
    assert_eq!(board.get_query().as_str(), "");
    assert_eq!(board.get_results().row_count(), 0);
    assert_eq!(scene.settings.read(|settings| settings.places.len()), 2);
}

#[test]
fn a_place_already_on_the_board_is_marked_and_not_added_twice() {
    let scene = scene_with(saved(&[("ES", None)]), Language::English);
    let board = scene.window.global::<Board>();
    board.invoke_search("spain".into());
    let first = board.get_results().row_data(0).unwrap();
    assert_eq!(first.title.as_str(), "Spain");
    assert!(first.added);
    assert!(first.detail.contains("Madrid"));
    board.invoke_add(0);
    assert_eq!(labels(&scene.window), ["Spain"]);
    board.invoke_add(99);
    assert_eq!(labels(&scene.window), ["Spain"], "an index the list hasn't");
}
