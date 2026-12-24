/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:49.010956
+ Revised: 	2026/12/24 23:33:50.698508
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the app
//! closes, then run without a window; it waits for this copy to end, installs, and reopens the app
//! as a window (Deizar has no tray, so there is no other way to come back).
//! A note left beside it says a setup was started: the setup deletes it when it finishes, so a
//! note still there at the next start means the setup stopped part-way.

use std::path::{Path, PathBuf};

use semver::Version;

use crate::registration::InstalledFor;

/// Every setup run with no window and no question: an error ends it instead of asking.
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// How long the setup waits for the closing copy to end, in seconds. It ends in a second or two;
/// past this the setup stops, changing nothing, and reopens the app.
const QUIT_WAIT_SECONDS: u32 = 60;

/// What the setup does about the copy that is running in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunningCopy {
    /// It is closing to update: wait for it to end by itself.
    WaitForItToQuit,
    /// It stays open: close it the way any reinstall does.
    CloseIt,
}

/// One silent run of the setup.
#[derive(Debug, Clone, Copy)]
pub struct SetupRun<'a> {
    /// The folder the installed copy is in: the setup installs there, whatever it remembers.
    pub folder: &'a Path,
    /// Setup's own log, kept for a failure.
    pub log: &'a Path,
    /// The file the setup deletes when it finishes: the app's note, or an administrator's [`ADMIN_PID`].
    pub note: &'a Path,
    pub running: RunningCopy,
    /// Said to the setup, which would otherwise look for itself, and with both an all-users record and this
    /// user's it would take its default (all users) for either copy.
    pub installed_for: InstalledFor,
}

impl SetupRun<'_> {
    /// The setup's command line. `/WAITQUIT` makes it wait for the running copy to end before it
    /// replaces anything. The setup reopens the app as a window when it ends, finished or not, unless it runs as
    /// another account than the one signed in, which would open it as theirs.
    pub fn arguments(&self) -> Vec<String> {
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push(mode_switch(self.installed_for).to_owned());
        arguments.push(format!("/DIR={}", self.folder.display()));
        arguments.push(format!("/LOG={}", self.log.display()));
        arguments.push(format!("/PENDING={}", self.note.display()));
        if self.running == RunningCopy::WaitForItToQuit {
            arguments.push(format!("/WAITQUIT={QUIT_WAIT_SECONDS}"));
        }
        arguments
    }
}

/// Setup's own switch for the mode a copy was installed in.
fn mode_switch(installed_for: InstalledFor) -> &'static str {
    match installed_for {
        InstalledFor::OneUser => "/CURRENTUSER",
        InstalledFor::AllUsers => "/ALLUSERS",
    }
}

/// The log of an administrator's setup, in the program's own folder. Nothing of an administrator's goes to the
/// user's download folder: any program of theirs could make a link of it and lead the file elsewhere.
pub const ADMIN_LOG: &str = "deizar-update-setup.log";
/// The process id of an administrator's setup, beside its log. The setup deletes it as it ends.
pub const ADMIN_PID: &str = "deizar-setup.pid";
/// The temporary folder of an administrator's setup, in the same place.
pub const ADMIN_TEMP: &str = "deizar-update-temp";

/// The note's name in the download folder. Not a download's name, so the age-based clean-up
/// leaves it: it is read and deleted at the next start.
pub const PENDING_NOTE: &str = "deizar-setup-pending.txt";

/// What the note says: which version the setup was installing, its release page, its log, and the
/// setup's process id once it has started (a fourth line, written after the start).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSetup {
    pub version: Version,
    pub page: String,
    pub log: PathBuf,
    pub pid: Option<u32>,
}

impl PendingSetup {
    /// One line each: version, page, log, and the process id when there is one.
    pub fn to_text(&self) -> String {
        let mut text = format!("{}\n{}\n{}\n", self.version, self.page, self.log.display());
        if let Some(pid) = self.pid {
            text.push_str(&format!("{pid}\n"));
        }
        text
    }

    /// The note read back; `None` for anything else, which the caller logs and deletes.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let version = Version::parse(lines.next()?).ok()?;
        let page = lines.next().filter(|page| page.starts_with("https://"))?.to_owned();
        let log = PathBuf::from(lines.next().filter(|log| !log.is_empty())?);
        // A process id that doesn't read as a number is no id at all; the rest of the note still counts.
        let pid = lines.next().and_then(|line| line.parse().ok());
        Some(Self { version, page, log, pid })
    }
}

/// The setup's download name in the download folder; downloads' age-based clean-up removes it later.
pub fn staged_setup_name(version: &Version) -> String {
    format!("{}setup-{version}.exe", super::DOWNLOAD_PREFIX)
}

/// Its log's name, beside it.
pub fn setup_log_name(version: &Version) -> String {
    format!("{}setup-{version}.log", super::DOWNLOAD_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The uninstaller removes what an administrator's update leaves beside the program.
    #[test]
    fn the_uninstaller_knows_every_file_of_an_administrators_update() {
        let script = include_str!(concat!(env!("DEIZAR_REPO"), "/packaging/windows/deizar.iss"));
        for name in [ADMIN_PID, ADMIN_TEMP, super::super::reason::REASON_NOTE, "deizar-update-setup*"] {
            assert!(script.contains(&format!("Name: \"{{app}}\\{name}\"")), "{name}");
        }
        assert!(ADMIN_LOG.starts_with("deizar-update-setup"));
    }

    #[test]
    fn the_setup_runs_silent_into_the_running_folder_and_waits_for_the_copy() {
        let run = SetupRun {
            folder: Path::new(r"C:\Users\x\AppData\Local\Programs\deizar"),
            log: Path::new(r"C:\cache\updates\setup.log"),
            note: Path::new(r"C:\cache\updates\deizar-setup-pending.txt"),
            running: RunningCopy::WaitForItToQuit,
            installed_for: InstalledFor::OneUser,
        };
        assert_eq!(
            run.arguments(),
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/CURRENTUSER",
                r"/DIR=C:\Users\x\AppData\Local\Programs\deizar",
                r"/LOG=C:\cache\updates\setup.log",
                r"/PENDING=C:\cache\updates\deizar-setup-pending.txt",
                "/WAITQUIT=60",
            ]
        );
        let other =
            SetupRun { running: RunningCopy::CloseIt, installed_for: InstalledFor::AllUsers, ..run }.arguments();
        assert_eq!(other[3], "/ALLUSERS");
        assert!(!other.iter().any(|argument| argument.starts_with("/WAITQUIT")), "{other:?}");
    }

    #[test]
    fn the_note_reads_back_what_was_written() {
        let note = PendingSetup {
            version: Version::parse("1.2.0").unwrap(),
            page: "https://github.com/Ran-n/deizar/releases/tag/v1.2.0".to_owned(),
            log: PathBuf::from(r"C:\cache\updates\deizar-update-setup-1.2.0.log"),
            pid: None,
        };
        assert_eq!(PendingSetup::parse(&note.to_text()), Some(note.clone()));
        assert_eq!(PendingSetup::parse(&note.to_text().replace('\n', "\r\n")), Some(note.clone()));
        let started = PendingSetup { pid: Some(4242), ..note };
        assert_eq!(PendingSetup::parse(&started.to_text()), Some(started));
    }

    #[test]
    fn a_damaged_note_is_not_read() {
        for text in ["", "1.2.0", "not a version\nhttps://x\nlog", "1.2.0\nhttp://plain\nlog", "1.2.0\nhttps://x\n"] {
            assert_eq!(PendingSetup::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_setup_and_its_log_are_cleaned_like_downloads() {
        let version = Version::parse("1.2.0").unwrap();
        assert_eq!(staged_setup_name(&version), "deizar-update-setup-1.2.0.exe");
        assert_eq!(setup_log_name(&version), "deizar-update-setup-1.2.0.log");
        assert!(!PENDING_NOTE.starts_with(super::super::DOWNLOAD_PREFIX));
    }
}
