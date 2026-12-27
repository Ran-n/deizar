/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:30.254520
+ Revised: 	2026/12/27 13:52:06.016166
*/

//! The Settings page wired to a headless window and a scratch settings folder: the look, the clock format
//! and the language are applied, saved at once, and `reword` fires where words or times change. The page
//! shows the saved values, and a save that fails is shown on the message line.

mod choices;
mod page;
mod picker;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use deizar_config::{ConfigStore, Language, Settings};
use deizar_ui_settings::wire;
use deizar_ui_shared::ui::AppWindow;
use deizar_ui_workspace::SharedSettings;

struct Scene {
    _dir: tempfile::TempDir,
    path: PathBuf,
    window: AppWindow,
    settings: SharedSettings,
    /// How many times `reword` has fired.
    rewords: Rc<Cell<u32>>,
}

fn scene_with(saved: Settings) -> Scene {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let settings = SharedSettings::new(ConfigStore::in_dir(&path), saved, Language::English);
    open(dir, path, settings)
}

/// A scene whose settings folder can't be written: a file stands where the folder should be.
fn scene_blocked() -> Scene {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("blocked");
    std::fs::write(&path, "not a folder").unwrap();
    let settings = SharedSettings::new(ConfigStore::in_dir(&path), Settings::default(), Language::English);
    open(dir, path, settings)
}

fn open(dir: tempfile::TempDir, path: PathBuf, settings: SharedSettings) -> Scene {
    let window = AppWindow::new().unwrap();
    let rewords = Rc::new(Cell::new(0));
    let counter = rewords.clone();
    wire(&window, &settings, Rc::new(move || counter.set(counter.get() + 1)));
    Scene { _dir: dir, path, window, settings, rewords }
}

/// The settings as the file holds them now.
fn on_disk(folder: &Path) -> Settings {
    ConfigStore::in_dir(folder).load().unwrap().expect("a settings file is saved")
}
