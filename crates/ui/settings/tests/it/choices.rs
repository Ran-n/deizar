/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:31.420303
+ Revised: 	2026/12/27 13:52:05.984609
*/

//! Each choice on the page changes the window and the settings, saves them, and reworded or not.

use deizar_config::{ClockFormat, Language, Settings, ThemeChoice};
use deizar_ui_shared::ui::{Preferences, Theme};
use slint::ComponentHandle;

use super::{on_disk, scene_with};

#[test]
fn the_look_switches_at_once_and_is_saved_without_a_reword() {
    let scene = scene_with(Settings::default());
    let preferences = scene.window.global::<Preferences>();
    preferences.invoke_choose_theme(true);
    assert!(scene.window.global::<Theme>().get_dark());
    assert_eq!(on_disk(&scene.path).theme, Some(ThemeChoice::Dark));
    preferences.invoke_choose_theme(false);
    assert!(!scene.window.global::<Theme>().get_dark());
    assert_eq!(on_disk(&scene.path).theme, Some(ThemeChoice::Light));
    assert_eq!(scene.rewords.get(), 0, "no text or time depends on the look");
}

#[test]
fn the_clock_format_is_saved_and_redraws_the_words() {
    let scene = scene_with(Settings::default());
    let preferences = scene.window.global::<Preferences>();
    preferences.invoke_choose_twelve_hour(true);
    assert_eq!(scene.settings.read(|settings| settings.clock), ClockFormat::H12);
    assert_eq!(on_disk(&scene.path).clock, ClockFormat::H12);
    assert!(preferences.get_twelve_hour(), "the page shows the choice");
    assert_eq!(scene.rewords.get(), 1);
    preferences.invoke_choose_twelve_hour(false);
    assert_eq!(on_disk(&scene.path).clock, ClockFormat::H24);
    assert!(!preferences.get_twelve_hour());
    assert_eq!(scene.rewords.get(), 2);
}

#[test]
fn the_language_switches_the_window_is_saved_and_redraws_the_words() {
    let scene = scene_with(Settings::default());
    scene.window.global::<Preferences>().invoke_choose_language("gl".into());
    assert_eq!(scene.window.global::<Preferences>().get_language(), 2, "the picker shows Galego");
    assert_eq!(scene.settings.read(|settings| settings.language), Some(Language::Galician));
    assert_eq!(on_disk(&scene.path).language, Some(Language::Galician));
    assert_eq!(scene.rewords.get(), 1);
}

#[test]
fn a_language_code_that_is_not_one_of_ours_changes_nothing() {
    let scene = scene_with(Settings::default());
    scene.window.global::<Preferences>().invoke_choose_language("xx".into());
    assert_eq!(scene.settings.read(|settings| settings.language), None);
    assert_eq!(scene.window.global::<Preferences>().get_language(), 0);
    assert_eq!(scene.rewords.get(), 0);
}
