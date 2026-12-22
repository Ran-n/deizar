/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:32.315698
+ Revised: 	2026/12/22 19:44:17.729595
*/

//! The page shows the saved choices and the languages it offers, and a save that fails says so.

use deizar_config::{ClockFormat, Language, Settings};
use deizar_ui_shared::ui::Preferences;
use slint::{ComponentHandle, Model};

use super::{scene_blocked, scene_with};

#[test]
fn the_page_shows_the_saved_clock_format() {
    let scene = scene_with(Settings { clock: ClockFormat::H12, ..Settings::default() });
    assert!(scene.window.global::<Preferences>().get_twelve_hour());
}

#[test]
fn the_page_offers_each_language_by_its_own_name_and_flag() {
    let scene = scene_with(Settings::default());
    let languages = scene.window.global::<Preferences>().get_languages();
    let shown: Vec<(String, String)> =
        languages.iter().map(|option| (option.code.to_string(), option.name.to_string())).collect();
    let expected = [("en", "English"), ("es", "Español"), ("gl", "Galego")];
    assert_eq!(shown, expected.map(|(code, name)| (code.to_owned(), name.to_owned())));
    assert!(languages.iter().all(|option| option.flag.size().width > 0), "each language has its flag");
    assert_eq!(Language::from_code("gl"), Some(Language::Galician));
}

#[test]
fn a_save_that_fails_is_shown_and_the_choice_still_applies() {
    let scene = scene_blocked();
    scene.window.global::<Preferences>().invoke_choose_twelve_hour(true);
    assert!(scene.window.get_message_is_error(), "the failed save is on the message line");
    assert!(!scene.window.get_message().is_empty());
    assert!(scene.window.global::<Preferences>().get_twelve_hour(), "the page keeps the choice");
}
