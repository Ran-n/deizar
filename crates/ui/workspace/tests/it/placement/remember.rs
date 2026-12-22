/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:16.116881
+ Revised: 	2026/12/22 19:44:16.973602
*/

//! What the window keeps for the next start: a normal window as it is, a maximised one at the place it
//! returns to, a minimised one not at all. Also the headless window read and kept.

use deizar_config::{ConfigStore, Language, Settings, WindowPlace};
use deizar_ui_shared::ui::AppWindow;
use deizar_ui_workspace::SharedSettings;
use deizar_ui_workspace::placement::{Shown, remember, remembered, shown};
use slint::ComponentHandle;

fn kept_before() -> WindowPlace {
    WindowPlace { x: 10, y: 20, width: 800, height: 500, maximized: false }
}

#[test]
fn a_normal_window_is_kept_with_its_size_rounded() {
    let normal = Shown::Normal { x: 10, y: 20, width: 799.6, height: 500.4 };
    assert_eq!(remembered(normal, None), Some(kept_before()));
}

#[test]
fn a_normal_window_replaces_a_kept_maximised_place() {
    let before = WindowPlace { maximized: true, ..kept_before() };
    let normal = Shown::Normal { x: 10, y: 20, width: 800.0, height: 500.0 };
    assert_eq!(remembered(normal, Some(before)), Some(kept_before()));
}

#[test]
fn a_maximised_window_without_a_kept_place_gets_the_preferred_size_on_its_screen() {
    let maximised = Shown::Maximized { x: -8, y: -8 };
    let kept = WindowPlace { x: -8, y: -8, width: 960, height: 600, maximized: true };
    assert_eq!(remembered(maximised, None), Some(kept));
}

#[test]
fn a_maximised_window_keeps_the_place_it_returns_to() {
    let maximised = Shown::Maximized { x: 0, y: 0 };
    let kept = WindowPlace { maximized: true, ..kept_before() };
    assert_eq!(remembered(maximised, Some(kept_before())), Some(kept));
}

#[test]
fn a_minimised_window_keeps_the_last_place() {
    assert_eq!(remembered(Shown::Minimized, Some(kept_before())), None);
}

#[test]
fn closing_saves_the_size_the_headless_window_has() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let settings = SharedSettings::new(ConfigStore::in_dir(dir.path()), Settings::default(), Language::English);
    let window = AppWindow::new().unwrap();
    window.window().set_size(slint::LogicalSize::new(900.0, 500.0));
    remember(&window, &settings);
    let kept = settings.read(|settings| settings.window).expect("the place is kept");
    assert_eq!((kept.width, kept.height, kept.maximized), (900, 500, false));
    assert!(matches!(shown(&window), Shown::Normal { .. }));
}
