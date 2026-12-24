/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:11:57.804155
+ Revised: 	2026/12/24 23:33:50.201478
*/

//! The setup branch of the administrator's run. A setup's checked bytes are written into the program's
//! folder (an administrator's place) and started detached with the installer's own switches. The helper
//! doesn't wait for it: the setup waits for the closing copy to end, and that copy ends only after this helper
//! has. The setup's log and process id stay in the same folder, so the app can tell a setup still running from
//! one that stopped. So does its temporary folder: the setup unpacks its second stage there and starts it by
//! path, and in the user's own Temp any program of theirs could put another file in its place.

use std::io;
use std::path::{Path, PathBuf};

use deizar_desktop::{create_fresh, process_running_since, write_new};

use super::{HelperPorts, Refusal, Scene, home};
use crate::install::reason::HelperReason;
use crate::install::replacing::copy_has_hash;
use crate::install::{ADMIN_LOG, ADMIN_PID, ADMIN_TEMP, RunningCopy, SetupRun, staged_setup_name};
use crate::registration::InstalledFor;
use crate::signature::minisign::Statement;

/// Writes the checked setup into the program's folder and starts it for all users: only their copy comes here
/// ([`setup_route`](crate::setup_route)). One that doesn't start is removed, so nothing is left to run later.
pub fn start_setup(bytes: &[u8], scene: &Scene, ports: &HelperPorts, statement: &Statement) -> Result<(), Refusal> {
    let folder = home(scene);
    if setup_at_work(&folder.join(ADMIN_PID)) {
        return Err(Refusal::new(HelperReason::Setup, "another setup is already at work in this folder"));
    }
    let temp = fresh_temp(folder)
        .map_err(|error| Refusal::new(HelperReason::Setup, format!("no folder for the setup's files: {error}")))?;
    let copy = folder.join(staged_setup_name(&statement.version));
    let started = write_copy(&copy, bytes, &statement.blake3).and_then(|()| launch(folder, &copy, &temp, ports));
    let pid = started.map_err(|error| {
        discard(&copy);
        Refusal::new(HelperReason::Setup, format!("the setup couldn't be started: {error}"))
    })?;
    tracing::info!(target: "deizar::update", version = %statement.version, pid, "the setup was started");
    // The setup runs from this copy, so the copy goes at the restart, like the replaced program.
    if let Err(error) = ports.ops.delete_at_restart(&copy) {
        tracing::warn!(target: "deizar::update", %error, "the setup's copy couldn't be scheduled for removal");
    }
    // The setup runs either way; only the app's view of it depends on this.
    if let Err(error) = note_pid(&folder.join(ADMIN_PID), pid) {
        tracing::warn!(target: "deizar::update", %error, "the setup's process id couldn't be noted");
    }
    Ok(())
}

/// Whether the setup an earlier run started is still going, as when a second open copy updates too: its temporary
/// folder must not be cleared under it.
fn setup_at_work(noted: &Path) -> bool {
    let pid = std::fs::read_to_string(noted).ok().and_then(|text| text.trim().parse().ok());
    let written = std::fs::metadata(noted).and_then(|meta| meta.modified()).ok();
    pid.zip(written).is_some_and(|(pid, written)| process_running_since(pid, written))
}

/// An empty folder with the permissions of the program's; what an earlier setup left in it goes first.
fn fresh_temp(folder: &Path) -> io::Result<PathBuf> {
    let temp = folder.join(ADMIN_TEMP);
    match std::fs::remove_dir_all(&temp) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    std::fs::create_dir(&temp)?;
    Ok(temp)
}

fn write_copy(copy: &Path, bytes: &[u8], blake3: &str) -> io::Result<()> {
    match std::fs::remove_file(copy) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    write_new(copy, bytes)?;
    copy_has_hash(copy, blake3)
}

fn launch(folder: &Path, copy: &Path, temp: &Path, ports: &HelperPorts) -> io::Result<u32> {
    let run = SetupRun {
        folder,
        log: &folder.join(ADMIN_LOG),
        note: &folder.join(ADMIN_PID),
        running: RunningCopy::WaitForItToQuit,
        installed_for: InstalledFor::AllUsers,
    };
    ports.setup.launch(copy, &run.arguments(), temp)
}

fn note_pid(path: &Path, pid: u32) -> io::Result<()> {
    io::Write::write_all(&mut create_fresh(path)?, pid.to_string().as_bytes())
}

/// Removes a copy that won't be run. A failure is logged; the uninstaller takes what stays.
fn discard(copy: &Path) {
    match std::fs::remove_file(copy) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(target: "deizar::update", %error, "the setup's copy couldn't be removed"),
    }
}
