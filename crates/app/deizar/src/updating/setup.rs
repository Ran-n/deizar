/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:20.153709
+ Revised: 	2026/12/24 23:33:49.669694
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The setup runs without a window: it waits for this copy to
//! end, installs, and reopens the app as a window (Deizar has no tray).
//!
//! One user's own copy keeps the verified setup until the app closes, then runs it. A copy for all users needs an
//! administrator: its setup is started while the app is still open, by the administrator's run (`super::helper`),
//! so a user who says no to Windows' question has lost nothing.
//!
//! A note in the download folder says a setup started. One's own setup deletes it when it finishes; an
//! administrator's never touches that folder, since the version then running tells. A note still there at the next
//! start of the old version means the setup stopped part-way, unless its process is still running.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use deizar_desktop::{copy_fresh, launch_detached_pid, probe_beside, run_elevated};
use deizar_update::{
    ADMIN_LOG, InstallError, InstalledFor, PENDING_NOTE, PendingSetup, Replacer, Route, RunningCopy, SetupRun, Staged,
    copy_has_hash, run_elevated_replace, setup_log_name, setup_route, staged_setup_name,
};
use semver::Version;

pub use note::failed_setup;
use note::{discard_note, note_pid, write_note};

mod note;

const LOG: &str = "deizar::update";

/// A setup kept for the restart.
#[derive(Debug, Clone)]
struct Kept {
    path: PathBuf,
    blake3: String,
    version: Version,
    page: String,
}

/// What the replacement asks of Windows. Ports, so no test prompts or writes beside a program.
#[derive(Clone, Copy)]
struct Ports {
    /// Runs a program as an administrator and gives its exit code.
    elevate: fn(&Path, &[String]) -> io::Result<u32>,
    /// Whether this user can write beside a program.
    probe: fn(&Path) -> io::Result<()>,
}

/// The installed copy's way to update.
pub struct RunSetup {
    /// The installed program.
    program: PathBuf,
    installed_for: InstalledFor,
    /// The download folder, where the note is kept, and one's own setup and its log.
    updates: PathBuf,
    kept: Mutex<Option<Kept>>,
    ports: Ports,
}

impl RunSetup {
    pub fn new(program: PathBuf, installed_for: InstalledFor, updates: PathBuf) -> Self {
        let ports = Ports { elevate: run_elevated, probe: probe_beside };
        Self { program, installed_for, updates, kept: Mutex::new(None), ports }
    }

    /// The folder the installed program is in.
    fn folder(&self) -> &Path {
        self.program.parent().unwrap_or_else(|| Path::new(""))
    }

    fn kept(&self) -> Option<Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Keeps a copy of one's own verified setup under its download name, checked against the signed hash.
    fn keep(&self, file: &dyn Staged, version: &Version, page: &str) -> io::Result<()> {
        let path = self.updates.join(staged_setup_name(version));
        copy_fresh(file.path(), &path)?;
        copy_has_hash(&path, file.blake3())?;
        let kept = Kept { path, blake3: file.blake3().to_owned(), version: version.clone(), page: page.to_owned() };
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept);
        log::info!(target: LOG, "installer kept for the restart: {version}");
        Ok(())
    }

    /// Has the administrator's run start the setup, which then waits for this copy to end. The note is written
    /// only once it has started: an app closed while Windows is still asking must not leave one behind. Without
    /// it only the report of a setup that stops is lost, so a failure to write it is logged.
    fn start_as_administrator(&self, file: &dyn Staged, version: &Version, page: &str) -> Result<(), InstallError> {
        log::info!(target: LOG, "asking for administrator rights to install {version}");
        run_elevated_replace(&self.program, file, &self.ports.elevate)?;
        let log = self.folder().join(ADMIN_LOG);
        let pending = PendingSetup { version: version.clone(), page: page.to_owned(), log, pid: None };
        if let Err(error) = write_note(&self.updates.join(PENDING_NOTE), &pending) {
            log::warn!(target: LOG, "the installer's start couldn't be noted: {error}");
        }
        Ok(())
    }

    /// Starts the kept setup: checked again first (the folder is the user's), its note written before it runs, and
    /// the note removed again if it never starts.
    fn start_kept(&self) -> io::Result<()> {
        let kept = self.kept().ok_or_else(|| io::Error::other("no setup is kept"))?;
        copy_has_hash(&kept.path, &kept.blake3)?;
        let log = self.updates.join(setup_log_name(&kept.version));
        let note = self.updates.join(PENDING_NOTE);
        let pending =
            PendingSetup { version: kept.version.clone(), page: kept.page.clone(), log: log.clone(), pid: None };
        let run = SetupRun {
            folder: self.folder(),
            log: &log,
            note: &note,
            running: RunningCopy::WaitForItToQuit,
            installed_for: self.installed_for,
        };
        log::info!(target: LOG, "starting the installer for {}", kept.version);
        write_note(&note, &pending)
            .and_then(|()| launch_direct(&kept.path, &run.arguments(), &note, &pending))
            .inspect_err(|_| discard_note(&note))
    }
}

impl Replacer for RunSetup {
    /// Keeps one's own setup for the restart; an all-users copy's is started now, as an administrator.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let failed = |error: io::Error| InstallError::Replace(error.to_string());
        let (version, page) =
            file.release().ok_or_else(|| InstallError::Replace("not a release's setup".to_owned()))?;
        match setup_route(self.installed_for, || (self.ports.probe)(&self.program)).map_err(failed)? {
            Route::Direct => self.keep(file, version, page).map_err(failed),
            Route::Elevated => self.start_as_administrator(file, version, page),
        }
    }

    /// One's own setup starts now; an administrator's is already waiting for this copy to end.
    fn restart(&self, _program: &Path, _arguments: &[String]) -> io::Result<()> {
        match self.installed_for {
            InstalledFor::OneUser => self.start_kept(),
            InstalledFor::AllUsers => Ok(()),
        }
    }

    fn installs_on_restart(&self) -> bool {
        true
    }
}

/// Starts the setup as this user, then writes its process id into the note.
fn launch_direct(path: &Path, arguments: &[String], note: &Path, pending: &PendingSetup) -> io::Result<()> {
    let pid = launch_detached_pid(path, arguments)?;
    note_pid(note, pending, pid);
    Ok(())
}

#[cfg(test)]
mod tests;
