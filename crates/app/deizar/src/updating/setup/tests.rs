/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:02.391718
+ Revised: 	2026/12/24 23:33:49.855428
*/

use deizar_update::signature::hashes::digest;

use super::*;

/// A copy whose folder this user can write, and whose administrator must not be asked.
fn own_copy(updates: &Path) -> RunSetup {
    let ports = Ports { elevate: |_, _| panic!("no administrator for one's own copy"), probe: |_| Ok(()) };
    copy_of(InstalledFor::OneUser, updates, ports)
}

fn copy_of(installed_for: InstalledFor, updates: &Path, ports: Ports) -> RunSetup {
    RunSetup { ports, ..RunSetup::new(PathBuf::from(r"C:\app\deizar.exe"), installed_for, updates.to_owned()) }
}

struct Downloaded {
    path: PathBuf,
    blake3: String,
    version: Version,
}

impl Staged for Downloaded {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn signature(&self) -> &str {
        ""
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, "https://example.invalid/v1.2.0"))
    }
}

fn downloaded(folder: &Path, bytes: &[u8]) -> Downloaded {
    let path = folder.join("deizar-update-download");
    std::fs::write(&path, bytes).expect("the download");
    Downloaded { path, blake3: digest(bytes).blake3_hex(), version: Version::new(1, 2, 0) }
}

#[test]
fn the_verified_setup_is_kept_under_its_download_name() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    let kept = updates.path().join("deizar-update-setup-1.2.0.exe");
    assert_eq!(std::fs::read(kept).expect("the kept setup"), b"setup");
}

#[test]
fn a_kept_setup_changed_since_is_never_started() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    std::fs::write(updates.path().join("deizar-update-setup-1.2.0.exe"), b"changed").expect("tampered");
    let error = setup.start_kept().expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(!updates.path().join(PENDING_NOTE).exists(), "no note for a setup that never ran");
}

#[test]
fn a_file_with_no_release_is_refused_and_nothing_is_kept() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = own_copy(updates.path());
    let bare = Downloaded { path: updates.path().join("x"), blake3: String::new(), version: Version::new(0, 0, 0) };
    struct Bare<'a>(&'a Downloaded);
    impl Staged for Bare<'_> {
        fn path(&self) -> &Path {
            self.0.path()
        }
        fn blake3(&self) -> &str {
            ""
        }
        fn signature(&self) -> &str {
            ""
        }
    }
    assert!(matches!(setup.replace(&Bare(&bare)), Err(InstallError::Replace(_))));
    assert!(setup.start_kept().is_err(), "nothing kept");
}

#[test]
fn an_own_copy_in_a_folder_the_user_cannot_write_fails_before_the_app_closes() {
    let updates = tempfile::tempdir().expect("a folder");
    let ports = Ports {
        elevate: |_, _| panic!("no administrator for one's own copy"),
        probe: |_| Err(io::Error::from(io::ErrorKind::PermissionDenied)),
    };
    let setup = copy_of(InstalledFor::OneUser, updates.path(), ports);
    assert!(matches!(setup.replace(&downloaded(updates.path(), b"setup")), Err(InstallError::Replace(_))));
}

/// The folder isn't asked: the record is enough to know that the copy is everybody's.
#[test]
fn an_all_users_setup_is_started_by_the_administrator_before_the_app_closes() {
    let updates = tempfile::tempdir().expect("a folder");
    let ports = Ports { elevate: |_, _| Ok(0), probe: |_| panic!("the record decides") };
    let setup = copy_of(InstalledFor::AllUsers, updates.path(), ports);
    setup.replace(&downloaded(updates.path(), b"setup")).expect("started");
    let note = std::fs::read_to_string(updates.path().join(PENDING_NOTE)).expect("the app's own note");
    let pending = PendingSetup::parse(&note).expect("a note");
    assert_eq!(pending.version, Version::new(1, 2, 0));
    assert_eq!(pending.log, Path::new(r"C:\app").join(ADMIN_LOG));
    setup.restart(Path::new("unused"), &[]).expect("it is already waiting for this copy to end");
}

#[test]
fn a_no_to_the_administrator_prompt_is_an_error_and_leaves_no_note() {
    let updates = tempfile::tempdir().expect("a folder");
    let ports =
        Ports { elevate: |_, _| Err(io::Error::from_raw_os_error(deizar_desktop::ERROR_CANCELLED)), probe: |_| Ok(()) };
    let setup = copy_of(InstalledFor::AllUsers, updates.path(), ports);
    let refused = setup.replace(&downloaded(updates.path(), b"setup"));
    assert_eq!(refused, Err(InstallError::NoPermission));
    assert!(!updates.path().join(PENDING_NOTE).exists());
}
