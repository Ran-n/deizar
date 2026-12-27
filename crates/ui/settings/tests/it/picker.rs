/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 13:52:04.619539
+ Revised: 	2026/12/27 13:56:54.253354
*/

//! The language picker on the real page: the button says the language in use and opens the list, and the
//! keyboard and the pointer pick from it or leave it.

use deizar_config::{Language, Settings};
use deizar_ui_shared::ui::{Page, Preferences};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, SharedString};

use super::{Scene, on_disk, scene_with};

/// The Settings page with its language list open. The button is found by its spoken name.
fn opened(saved: Settings, spoken: &str) -> Scene {
    let scene = scene_with(saved);
    let current = scene.settings.language();
    deizar_ui_workspace::language::apply(&scene.window, current);
    scene.window.set_page(Page::Settings);
    scene.window.show().unwrap();
    button(&scene, spoken).invoke_accessible_default_action();
    scene
}

fn button(scene: &Scene, spoken: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&scene.window, spoken)
        .next()
        .unwrap_or_else(|| panic!("no control says {spoken:?}"))
}

fn press(scene: &Scene, key: impl Into<SharedString>) {
    let text = key.into();
    scene.window.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    scene.window.window().dispatch_event(WindowEvent::KeyReleased { text });
}

fn click(scene: &Scene, position: LogicalPosition) {
    let button = PointerEventButton::Left;
    scene.window.window().dispatch_event(WindowEvent::PointerMoved { position });
    scene.window.window().dispatch_event(WindowEvent::PointerPressed { position, button });
    scene.window.window().dispatch_event(WindowEvent::PointerReleased { position, button });
}

fn is_open(scene: &Scene, spoken: &str) -> bool {
    button(scene, spoken).accessible_expanded().expect("the button says whether its list is open")
}

fn chosen(scene: &Scene) -> Option<Language> {
    scene.settings.read(|settings| settings.language)
}

#[test]
fn the_arrows_start_on_the_language_in_use_and_enter_picks() {
    let scene = opened(Settings { language: Some(Language::Spanish), ..Settings::default() }, "Idioma: Español");
    press(&scene, Key::DownArrow);
    press(&scene, Key::Return);
    assert_eq!(on_disk(&scene.path).language, Some(Language::Galician));
    assert_eq!(scene.window.global::<Preferences>().get_language(), 2);
    assert_eq!(scene.rewords.get(), 1);
    assert!(!is_open(&scene, "Idioma: Galego"), "a pick closes the list");
}

#[test]
fn the_ends_of_the_list_meet_and_home_and_end_reach_them() {
    let scene = opened(Settings::default(), "Language: English");
    press(&scene, Key::UpArrow);
    press(&scene, Key::Home);
    press(&scene, Key::End);
    press(&scene, Key::DownArrow);
    press(&scene, Key::UpArrow);
    press(&scene, Key::Space);
    assert_eq!(chosen(&scene), Some(Language::Galician));
}

#[test]
fn escape_leaves_the_language_as_it_was() {
    let scene = opened(Settings::default(), "Language: English");
    assert!(is_open(&scene, "Language: English"));
    press(&scene, Key::DownArrow);
    press(&scene, Key::Escape);
    assert!(!is_open(&scene, "Language: English"), "Escape closes the list");
    assert_eq!(chosen(&scene), None);
    assert_eq!(scene.rewords.get(), 0);
}

#[test]
fn a_click_picks_and_a_click_outside_only_closes() {
    let scene = opened(Settings::default(), "Language: English");
    let button = button(&scene, "Language: English");
    let (at, size) = (button.absolute_position(), button.size());
    click(&scene, LogicalPosition::new(at.x + 400.0, at.y - 40.0));
    assert_eq!(chosen(&scene), None);
    assert!(!is_open(&scene, "Language: English"), "a click outside closes the list");
    click(&scene, LogicalPosition::new(at.x + 20.0, at.y + size.height + 4.0 + 6.0 + 60.0));
    assert_eq!(chosen(&scene), None, "the list is closed, so its second row isn't there");

    button.invoke_accessible_default_action();
    click(&scene, LogicalPosition::new(at.x + 20.0, at.y + size.height + 4.0 + 6.0 + 60.0));
    assert_eq!(chosen(&scene), Some(Language::Spanish));
}
