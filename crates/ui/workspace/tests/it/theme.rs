/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:08.021786
+ Revised: 	2026/12/22 23:36:49.870038
*/

//! The look: the saved choice or Windows' when there is none, the registry value read, and the window
//! switching to a look.

use std::io;

use deizar_config::ThemeChoice;
use deizar_ui_shared::ui::{AppWindow, Theme};
use deizar_ui_workspace::theme::{Look, apply, look_from, prefer, window_theme};
use slint::ComponentHandle;
use slint::winit_030::winit::window::Theme as WindowTheme;

#[test]
fn a_saved_choice_beats_windows() {
    assert_eq!(Look::from_choice(Some(ThemeChoice::Dark), Look::Light), Look::Dark);
    assert_eq!(Look::from_choice(Some(ThemeChoice::Light), Look::Dark), Look::Light);
    assert_eq!(Look::from_choice(None, Look::Dark), Look::Dark, "no choice: Windows' look");
    assert_eq!(Look::from_choice(None, Look::Light), Look::Light);
}

#[test]
fn a_look_is_saved_as_the_choice_it_is() {
    assert_eq!(Look::Dark.choice(), ThemeChoice::Dark);
    assert_eq!(Look::Light.choice(), ThemeChoice::Light);
}

#[test]
fn the_registry_value_gives_dark_only_for_zero() {
    assert_eq!(look_from(Ok(Some(0))), Look::Dark);
    assert_eq!(look_from(Ok(Some(1))), Look::Light);
    assert_eq!(look_from(Ok(None)), Look::Light, "Windows' own default is light");
}

#[test]
fn an_unreadable_registry_value_is_the_light_look() {
    assert_eq!(look_from(Err(io::Error::other("no key"))), Look::Light);
}

#[test]
fn applying_a_look_switches_the_window_theme() {
    i_slint_backend_testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    apply(&window, Look::Dark);
    assert!(window.global::<Theme>().get_dark());
    // the native window, created later, gets the look too: its title bar doesn't follow Windows'
    assert_eq!(window_theme(), Some(WindowTheme::Dark));
    apply(&window, Look::Light);
    assert!(!window.global::<Theme>().get_dark());
    assert_eq!(window_theme(), Some(WindowTheme::Light));
}

/// Slint reads a native window's attributes when the window object is built, so the look is set
/// before: the title bar never starts in Windows' own colours.
#[test]
fn a_preferred_look_is_the_one_new_windows_get() {
    prefer(Look::Dark);
    assert_eq!(window_theme(), Some(WindowTheme::Dark));
    prefer(Look::Light);
    assert_eq!(window_theme(), Some(WindowTheme::Light));
}
