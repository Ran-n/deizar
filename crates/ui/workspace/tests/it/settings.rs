/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:07.162078
+ Revised: 	2026/12/22 19:44:16.660518
*/

//! `SharedSettings`: a change saves only when it changed something, a failed save is returned (and shown
//! by the caller) while the change stays in memory, and the next change saves everything again.

use std::fs;
use std::path::Path;

use deizar_config::{CONFIG_FILE_NAME, ClockFormat, ConfigStore, Language, Settings, ThemeChoice};
use deizar_ui_workspace::SharedSettings;

fn shared(dir: &Path, saved: Settings) -> SharedSettings {
    SharedSettings::new(ConfigStore::in_dir(dir), saved, Language::Spanish)
}

fn on_disk(dir: &Path) -> Option<Settings> {
    ConfigStore::in_dir(dir).load().unwrap()
}

#[test]
fn a_change_is_saved_to_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let shared = shared(dir.path(), Settings::default());
    shared.change(|settings| settings.clock = ClockFormat::H12).unwrap();
    assert_eq!(shared.get().clock, ClockFormat::H12);
    assert_eq!(on_disk(dir.path()).unwrap().clock, ClockFormat::H12);
}

#[test]
fn a_change_that_changes_nothing_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(CONFIG_FILE_NAME);
    let shared = shared(dir.path(), Settings::default());
    shared.change(|settings| settings.clock = ClockFormat::H24).unwrap();
    assert!(!file.exists(), "the default is already set: nothing is saved");
    shared.change(|settings| settings.clock = ClockFormat::H12).unwrap();
    assert!(file.exists());
    fs::remove_file(&file).unwrap();
    shared.change(|settings| settings.clock = ClockFormat::H12).unwrap();
    assert!(!file.exists(), "the same value again is not saved again");
}

#[test]
fn a_save_that_fails_is_returned_and_kept_in_memory_until_the_next_save() {
    let dir = tempfile::tempdir().unwrap();
    // the settings folder is a file, so the settings can't be written into it
    let blocked = dir.path().join("blocked");
    fs::write(&blocked, "not a folder").unwrap();
    let shared = shared(&blocked, Settings::default());
    let failed = shared.change(|settings| settings.theme = Some(ThemeChoice::Dark));
    assert!(failed.is_err(), "the failed save is returned, so the caller can show it");
    assert_eq!(shared.read(|settings| settings.theme), Some(ThemeChoice::Dark), "the change stays");
    fs::remove_file(&blocked).unwrap();
    fs::create_dir(&blocked).unwrap();
    shared.change(|settings| settings.clock = ClockFormat::H12).unwrap();
    let saved = on_disk(&blocked).unwrap();
    assert_eq!(saved.theme, Some(ThemeChoice::Dark), "the next save writes the earlier change too");
    assert_eq!(saved.clock, ClockFormat::H12);
}

#[test]
fn the_interface_language_is_the_one_picked_else_the_system_one() {
    let dir = tempfile::tempdir().unwrap();
    let shared = shared(dir.path(), Settings::default());
    assert_eq!(shared.language(), Language::Spanish, "no pick: Windows' language");
    shared.change(|settings| settings.language = Some(Language::English)).unwrap();
    assert_eq!(shared.language(), Language::English, "the pick wins");
}
