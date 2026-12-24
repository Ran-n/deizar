/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:03.850821
+ Revised: 	2026/12/24 23:33:49.797576
*/

use std::fs::{File, FileTimes};
use std::time::Duration;

use deizar_update::setup_log_name;

use super::*;

/// The answer without the wait for a setup in its last moments, for a program folder that holds `home`'s files.
fn read_at(updates: &Path, home: &Path, running: &Version) -> Option<PendingSetup> {
    failed_setup_within(updates, home, running, Duration::ZERO)
}

fn failed_setup(updates: &Path, running: &Version) -> Option<PendingSetup> {
    read_at(updates, Path::new("no/such/folder"), running)
}

/// A pending note for 1.2.0 with no process id yet, its log beside the folder's files.
fn pending_for(folder: &Path) -> PendingSetup {
    PendingSetup {
        version: Version::new(1, 2, 0),
        page: "https://example.invalid/v1.2.0".to_owned(),
        log: folder.join(setup_log_name(&Version::new(1, 2, 0))),
        pid: None,
    }
}

#[test]
fn a_note_left_behind_is_read_once_with_its_log_kept() {
    let updates = tempfile::tempdir().expect("a folder");
    let running = Version::new(1, 1, 0);
    let pending = pending_for(updates.path());
    std::fs::write(&pending.log, "the log").expect("the log");
    std::fs::write(updates.path().join(PENDING_NOTE), pending.to_text()).expect("the note");
    let kept_log = updates.path().join(FAILED_LOG);
    assert_eq!(failed_setup(updates.path(), &running), Some(PendingSetup { log: kept_log.clone(), ..pending }));
    assert_eq!(std::fs::read_to_string(&kept_log).expect("the kept log"), "the log");
    assert_eq!(failed_setup(updates.path(), &running), None, "deleted once read");
}

#[test]
fn a_damaged_note_is_removed_and_gives_nothing() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), "garbage").expect("the note");
    assert_eq!(failed_setup(updates.path(), &Version::new(1, 0, 0)), None);
    assert!(!updates.path().join(PENDING_NOTE).exists());
}

#[test]
fn a_note_for_the_version_running_now_is_from_a_setup_that_finished() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), pending_for(updates.path()).to_text()).expect("the note");
    assert_eq!(failed_setup(updates.path(), &Version::new(1, 2, 0)), None);
    assert!(!updates.path().join(PENDING_NOTE).exists());
}

#[test]
fn a_note_without_a_process_id_counts_as_a_stopped_setup() {
    let updates = tempfile::tempdir().expect("a folder");
    std::fs::write(updates.path().join(PENDING_NOTE), pending_for(updates.path()).to_text()).expect("the note");
    assert!(failed_setup(updates.path(), &Version::new(1, 1, 0)).is_some());
}

#[test]
#[cfg(windows)]
fn a_note_whose_setup_is_still_running_is_left_in_place() {
    let updates = tempfile::tempdir().expect("a folder");
    let pending = PendingSetup { pid: Some(std::process::id()), ..pending_for(updates.path()) };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    assert_eq!(failed_setup(updates.path(), &Version::new(1, 1, 0)), None);
    assert!(note.exists(), "a setup still running keeps its note");
}

#[test]
#[cfg(windows)]
fn a_note_whose_setup_has_ended_is_read_as_stopped() {
    let updates = tempfile::tempdir().expect("a folder");
    let mut child = std::process::Command::new("cmd").args(["/C", "exit 0"]).spawn().expect("a child");
    let pid = child.id();
    child.wait().expect("the child ends");
    let pending = PendingSetup { pid: Some(pid), ..pending_for(updates.path()) };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    assert_eq!(failed_setup(updates.path(), &Version::new(1, 1, 0)).map(|read| read.pid), Some(Some(pid)));
    assert!(!note.exists());
}

#[test]
#[cfg(windows)]
fn a_process_id_reused_after_the_note_was_written_is_not_the_setup() {
    let updates = tempfile::tempdir().expect("a folder");
    let pending = PendingSetup { pid: Some(std::process::id()), ..pending_for(updates.path()) };
    let note = updates.path().join(PENDING_NOTE);
    std::fs::write(&note, pending.to_text()).expect("the note");
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    File::options()
        .write(true)
        .open(&note)
        .expect("the note")
        .set_times(FileTimes::new().set_modified(hour_ago))
        .expect("the note's time");
    assert!(failed_setup(updates.path(), &Version::new(1, 1, 0)).is_some(), "the id is someone else's now");
}

/// The note of an administrator's setup, as the app leaves it: its log and process id are in `home`.
fn admin_note(updates: &Path, home: &Path) -> PathBuf {
    let pending = PendingSetup { log: home.join("deizar-update-setup.log"), ..pending_for(updates) };
    std::fs::write(&pending.log, "the log").expect("the log");
    let note = updates.join(PENDING_NOTE);
    write_note(&note, &pending).expect("the note");
    note
}

#[test]
fn an_administrators_setup_that_stopped_is_told_with_its_log_where_it_is() {
    let (updates, home) = (tempfile::tempdir().expect("a folder"), tempfile::tempdir().expect("a folder"));
    let note = admin_note(updates.path(), home.path());
    let told = read_at(updates.path(), home.path(), &Version::new(1, 1, 0)).expect("it stopped");
    assert_eq!(told.log, home.path().join("deizar-update-setup.log"));
    assert!(told.log.exists(), "the log isn't the app's to move");
    assert!(!note.exists());
}

/// The setup leaves this note to the app: in the user's folder it would be an administrator's delete.
#[test]
fn an_administrators_setup_that_finished_is_never_told_as_stopped() {
    let (updates, home) = (tempfile::tempdir().expect("a folder"), tempfile::tempdir().expect("a folder"));
    let note = admin_note(updates.path(), home.path());
    assert_eq!(read_at(updates.path(), home.path(), &Version::new(1, 2, 0)), None);
    assert!(!note.exists());
}

#[test]
#[cfg(windows)]
fn an_administrators_setup_still_running_keeps_its_note() {
    let (updates, home) = (tempfile::tempdir().expect("a folder"), tempfile::tempdir().expect("a folder"));
    let note = admin_note(updates.path(), home.path());
    std::fs::write(home.path().join(ADMIN_PID), std::process::id().to_string()).expect("the id");
    assert_eq!(read_at(updates.path(), home.path(), &Version::new(1, 1, 0)), None);
    assert!(note.exists());
}

#[test]
fn a_process_id_file_that_holds_anything_else_is_no_running_setup() {
    let home = tempfile::tempdir().expect("a folder");
    let file = home.path().join(ADMIN_PID);
    for text in ["", "a word", "-1", "99999999999999999999"] {
        std::fs::write(&file, text).expect("the file");
        assert!(!admin_setup_running(&file), "{text:?}");
    }
    std::fs::write(&file, "7".repeat(100_000)).expect("the file");
    assert!(!admin_setup_running(&file), "a long one is cut, not read whole");
}

#[test]
fn a_setup_in_its_last_moments_is_waited_for() {
    let looks = std::cell::Cell::new(0);
    let ends_at_the_third_look = || {
        looks.set(looks.get() + 1);
        looks.get() < 3
    };
    assert!(!still_running_after(Duration::from_secs(30), &ends_at_the_third_look));
    assert!(still_running_after(Duration::ZERO, &|| true));
}

/// A portable copy shares the download folder with the all-users one.
#[test]
fn a_note_about_another_copy_is_left_for_that_copy() {
    let (updates, home) = (tempfile::tempdir().expect("a folder"), tempfile::tempdir().expect("a folder"));
    let note = admin_note(updates.path(), home.path());
    let portable = tempfile::tempdir().expect("a folder");
    for running in [Version::new(1, 1, 0), Version::new(1, 2, 0)] {
        assert_eq!(read_at(updates.path(), portable.path(), &running), None);
        assert!(note.exists());
    }
}
