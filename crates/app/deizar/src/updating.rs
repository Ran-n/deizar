/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.501439
+ Revised: 	2026/12/22 19:40:55.862713
*/

//! The updater's concrete pieces for Deizar: HTTPS, the program swap (`replacer`) or, for an
//! installed copy, its installer (`setup`), the administrator's run (`helper`), the Windows
//! installed-app record (`record`), and the start-up chores. `main` calls [`replace_installed`] for
//! the administrator's run before any window, and [`start_up_chores`] once the window exists.

mod helper;
mod old_copy;
mod record;
mod replacer;
mod setup;

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use deizar_desktop::remove_leftovers;
use deizar_network::{HttpClient, HttpOptions, UreqHttp};
use deizar_ui_update::{HttpFactory, NewerData, Purpose, UpdateServices};
use deizar_update::signature::trusted_keys;
use deizar_update::{
    Form, Replacer, SourceUrls, build, clean_leftovers, current_version, download_folder, is_installed_copy,
    sync_registration,
};
use semver::Version;

use record::WindowsRecord;
use replacer::{MoveOnto, SelfReplace};
use setup::RunSetup;

pub use helper::replace_installed;

const LOG: &str = "deizar::update";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// A backstop only: the download enforces its own 30-minute and stall limits.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(31 * 60);

/// Whether the updater checks on its own; never under the UI test driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomaticChecks {
    Allowed,
    Never,
}

/// The updater's services for this run. `cache` holds the download folder; `newer_data` is the flag
/// the app raises where it meets a database from a newer version.
pub fn services(cache: &Path, checks: AutomaticChecks, newer_data: NewerData) -> UpdateServices {
    let scratch = deizar_update::overrides::value(deizar_update::overrides::REPLACE_VAR).map(PathBuf::from);
    let program = scratch.clone().unwrap_or_else(program_path);
    let downloads = download_folder(cache);
    let installed = scratch.is_none().then(|| installed_folder(&program)).flatten();
    let form = if installed.is_some() { Form::Setup } else { Form::Portable };
    let replacer = replacer(scratch, installed, &program, &downloads);
    let sources = SourceUrls::current();
    let current = current_version();
    let old_copy = old_copy::find(&program);
    UpdateServices {
        http_for: http_factory(if sources.overridden { Transport::PlainAllowed } else { Transport::Secure }),
        sources,
        keys: trusted_keys(),
        build: build(),
        form,
        failed_setup: setup::failed_setup(&downloads, &current),
        current,
        download_folder: downloads,
        replacer,
        program,
        automatic_checks: checks == AutomaticChecks::Allowed,
        newer_data,
        clock: Arc::new(deizar_clock::SystemClock),
        local: jiff::tz::TimeZone::system(),
        request_close: Rc::new(request_close),
        old_copy,
        run_elevated: Arc::new(deizar_desktop::run_elevated),
    }
}

/// Clears old downloads and what an earlier copy left beside the program, and brings the installed-app
/// record to this version when it is behind. On its own thread (`deizar-update-chores`).
pub fn start_up_chores(services: &UpdateServices) {
    let (downloads, program, version) =
        (services.download_folder.clone(), services.program.clone(), services.current.clone());
    let spawned = thread::Builder::new().name("deizar-update-chores".to_owned()).spawn(move || {
        let deleted = clean_leftovers(&downloads, SystemTime::now());
        if deleted > 0 {
            log::info!(target: LOG, "{deleted} old update downloads deleted");
        }
        remove_leftovers(&program);
        bring_record_up_to_date(&program, &version);
    });
    if let Err(error) = spawned {
        log::warn!(target: LOG, "the start-up update chores couldn't run: {error}");
    }
}

/// The installed-app record names this folder and an older version: write this one.
fn bring_record_up_to_date(program: &Path, version: &Version) {
    let Some(folder) = program.parent() else { return };
    match sync_registration(&WindowsRecord::per_user(), folder, &|| Ok(version.clone())) {
        Ok(outcome) => log::debug!(target: LOG, "installed-app record: {outcome:?}"),
        Err(error) => log::warn!(target: LOG, "installed-app record not updated: {error}"),
    }
}

fn program_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|error| {
        log::warn!(target: LOG, "the program's own path is unknown; updates are refused: {error}");
        PathBuf::new()
    })
}

/// The program's folder when it is the copy the installer put in place.
fn installed_folder(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    match is_installed_copy(&WindowsRecord::per_user(), folder) {
        Ok(true) => Some(folder.to_owned()),
        Ok(false) => None,
        Err(error) => {
            log::warn!(target: LOG, "the installed-app record couldn't be read; updating as a portable copy: {error}");
            None
        }
    }
}

/// What puts a verified download in place: the scratch file in tests, the installer for an
/// installed copy, else the program's own swap.
fn replacer(
    scratch: Option<PathBuf>,
    installed: Option<PathBuf>,
    program: &Path,
    downloads: &Path,
) -> Arc<dyn Replacer> {
    match (scratch, installed) {
        (Some(target), _) => Arc::new(MoveOnto { target }),
        (None, Some(folder)) => Arc::new(RunSetup::new(folder, downloads.to_owned())),
        (None, None) => Arc::new(SelfReplace { program: program.to_owned() }),
    }
}

/// Whether the release sources may be reached over plain HTTP: only a debug override's local server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Transport {
    Secure,
    PlainAllowed,
}

/// A client per purpose, each with its own time limit. Only a debug override's local server may be
/// reached over plain HTTP.
fn http_factory(transport: Transport) -> HttpFactory {
    Arc::new(move |purpose: Purpose| {
        let options = HttpOptions {
            user_agent: format!("Deizar/{}", current_version()),
            connect_timeout: CONNECT_TIMEOUT,
            total_timeout: Some(match purpose {
                Purpose::Check => CHECK_TIMEOUT,
                Purpose::Download => DOWNLOAD_TIMEOUT,
            }),
            https_only: transport == Transport::Secure,
        };
        let http: Arc<dyn HttpClient> = Arc::new(UreqHttp::new(&options));
        Ok(http)
    })
}

/// Closes the window the way its close button does; the app's quit path then runs.
fn request_close() {
    if let Err(error) = slint::quit_event_loop() {
        log::warn!(target: LOG, "the window couldn't be closed for the restart: {error}");
    }
}
