/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:21.867045
+ Revised: 	2026/12/22 19:44:17.197651
*/

//! Settings › About wired to a headless window: each link opens its address through the opener, a link
//! that doesn't open says so on the message line, and the version line, licence and third-party texts
//! are shown.

mod links;
mod page;

use std::cell::RefCell;
use std::rc::Rc;

use deizar_config::{ConfigStore, Language, Settings};
use deizar_ui_about::{Opener, wire};
use deizar_ui_shared::ui::AppWindow;
use deizar_ui_workspace::SharedSettings;

/// Every address the opener was asked to open, in order.
type Opened = Rc<RefCell<Vec<String>>>;

struct Scene {
    _dir: tempfile::TempDir,
    window: AppWindow,
    opened: Opened,
}

/// A window whose opener records each address and answers `refusal` (when given) instead of opening it.
fn scene(refusal: Option<&'static str>) -> Scene {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let settings = SharedSettings::new(ConfigStore::in_dir(dir.path()), Settings::default(), Language::English);
    let window = AppWindow::new().unwrap();
    let opened: Opened = Rc::default();
    let record = opened.clone();
    let opener: Opener = Rc::new(move |address: &str| {
        record.borrow_mut().push(address.to_owned());
        refusal.map_or(Ok(()), |reason| Err(reason.to_owned()))
    });
    wire(&window, &settings, opener);
    Scene { _dir: dir, window, opened }
}
