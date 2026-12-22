/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:24.707687
+ Revised: 	2026/12/22 20:14:44.554710
*/

//! A run's own state: its window is cloaked unless it is asked to show, and a run never touches the
//! user's own settings file (its folder is the scratch one, `harness::Run`).

use std::fs;
use std::path::PathBuf;

use deizar_windows::cloak::is_cloaked;

use crate::harness::Run;
use crate::setup::Setup;

#[test]
fn the_window_is_cloaked_unless_it_is_asked_to_show() {
    let hidden = Run::start(Setup::new("light", "en").sized(960, 600));
    let cloaked = is_cloaked(hidden.hwnd).unwrap();
    let pid = hidden.pid;
    hidden.quit();
    assert!(cloaked, "deizar.exe (process {pid}) shows its window on the user's screen");

    let shown = Run::start(Setup::new("light", "en").sized(960, 600).shown());
    let cloaked = is_cloaked(shown.hwnd).unwrap();
    shown.quit();
    assert!(!cloaked, "a run asked to show its window still has it cloaked");
}

#[test]
fn a_run_never_touches_the_users_settings() {
    let path = users_settings();
    let before = fs::read(&path).ok();
    let run = Run::start(Setup::new("dark", "gl").sized(960, 600));
    // the app's log is in the run's own folder, which is where its writes must go
    let log = run.quit();
    assert_eq!(fs::read(&path).ok(), before, "{} changed during a run", path.display());
    assert!(log.contains("interface language"), "the run's log isn't in its own folder");
}

/// The user's own settings file, `%APPDATA%\Breren\deizar\settings.toml`.
fn users_settings() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").expect("APPDATA is set on Windows"))
        .join("Breren")
        .join("deizar")
        .join("settings.toml")
}
