/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:54:43.294346
+ Revised: 	2026/12/22 23:36:50.234134
*/

//! The process around the window: logging and panics, `--version`, reading the settings, the start
//! to the event loop and the clean shutdown after it.

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use deizar_about::DISPLAY_NAME;
use deizar_config::{ConfigStore, Language, Settings, system_region};
use deizar_error::AppError;
use deizar_logging::{self as logging, FileLogger};
use deizar_ui_home::Surroundings;
use deizar_ui_texts::errors::error_message;
use deizar_ui_update::NewerData;
use deizar_ui_workspace::{SharedSettings, message, theme};

use crate::compose::{Ports, Session, open};
use crate::test_world;
use crate::updating::{self, AutomaticChecks};

/// Set (to anything) by the UI test driver that starts the real app: nothing then reaches out on its
/// own, so the updater never checks by itself.
pub const TEST_DRIVER_VAR: &str = "DEIZAR_TEST_DRIVER";

/// `--version`: prints `Deizar X.Y.Z`. A release build is a windowed program with no console of its
/// own, so it writes to the terminal it was started from.
pub fn print_version() -> ExitCode {
    deizar_desktop::attach_parent_console();
    use std::io::Write;
    let mut out = std::io::stdout();
    match writeln!(out, "{DISPLAY_NAME} {}", env!("CARGO_PKG_VERSION")).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// The whole app: logging, the window, the event loop, then a clean shutdown.
pub fn run() -> ExitCode {
    let logger = logging::install();
    log_panics();
    log::info!("starting {DISPLAY_NAME} {}", env!("CARGO_PKG_VERSION"));
    open_log(logger);
    match launch(logger) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            log::error!("{DISPLAY_NAME} could not start: {reason}");
            let text = deizar_ui_texts::app::window_failed(Language::from_system(), &reason);
            deizar_desktop::show_error_box(DISPLAY_NAME, &text);
            ExitCode::FAILURE
        }
    }
}

/// Points the log at its file; until then (and if that fails) it goes to stderr.
fn open_log(logger: &FileLogger) {
    match deizar_config::log_dir() {
        Some(dir) => {
            if let Err(error) = logger.open(&dir) {
                log::error!("the log can't be written to {}: {error}", dir.display());
            }
        }
        None => log::warn!("no folder for the log; it goes to the terminal only"),
    }
}

/// Puts every panic in the log, with where it happened: a release build has no console.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
        let payload = info.payload();
        let text = payload
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".to_owned());
        log::error!("panicked at {location}: {text}");
        log::logger().flush();
        default(info);
    }));
}

/// The saved settings; a file that can't be used is logged and the app starts with the defaults,
/// telling the user once the window is up (`problem`).
fn read_settings(store: &ConfigStore) -> (Settings, Option<AppError>) {
    match store.load() {
        Ok(settings) => (settings.unwrap_or_default(), None),
        Err(error) => {
            log::error!("the settings can't be used, starting with the defaults: {error}");
            (Settings::default(), Some(error))
        }
    }
}

/// Opens the window, runs the event loop, then shuts down in order.
fn launch(logger: &'static FileLogger) -> Result<(), String> {
    let system_language = Language::from_system();
    // for the installer: Setup and Uninstall see this copy is running; held until the process ends
    let _running = hold_running_mark();
    let store = ConfigStore::default_location().map_err(|error| error_message(system_language, &error))?;
    let (saved, problem) = read_settings(&store);
    // raised where settings from a newer Deizar are met: the updater then checks at once
    let newer: NewerData = Arc::new(AtomicBool::new(matches!(problem, Some(AppError::NewerSettings { .. }))));
    let settings = SharedSettings::new(store, saved, system_language);
    select_window_backend()?;
    // the catalogue is read off the UI thread while the window is built
    let warm = std::thread::Builder::new().name("deizar-places".to_owned()).spawn(|| {
        deizar_places::catalogue();
    });
    if let Err(error) = &warm {
        log::warn!("couldn't read the place catalogue ahead: {error}");
    }
    let session = open(&settings, real_ports(newer)?)?;
    if let Some(problem) = &problem {
        message::show_error(&session.window, &error_message(settings.language(), problem));
    }
    session.updater.start();
    hide_until_painted();
    let result = slint::ComponentHandle::run(&session.window);
    shut_down(&session, logger);
    result.map_err(|error| error.to_string())
}

fn real_ports(newer: NewerData) -> Result<Ports, String> {
    let local = deizar_config::local_dir().ok_or("Windows names no folder for this computer's app data")?;
    let driven = test_world::driven();
    let checks = if driven { AutomaticChecks::Never } else { AutomaticChecks::Allowed };
    let update = updating::services(&local, checks, newer);
    // the chores touch the installed-app record and the program's folder: never in a test run
    if !driven {
        updating::start_up_chores(&update);
    }
    Ok(Ports {
        surroundings: test_world::surroundings(Surroundings {
            clock: Arc::new(deizar_clock::SystemClock),
            local: jiff::tz::TimeZone::system(),
            region: system_region(),
        })?,
        windows_look: theme::windows_look(),
        opener: deizar_ui_about::default_opener(),
        update,
    })
}

/// Slint's winit backend, told the app's look for each native window it creates: Windows would
/// otherwise draw the title bar from its own light or dark setting.
fn select_window_backend() -> Result<(), String> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|attributes| attributes.with_theme(theme::window_theme()))
        .select()
        .map_err(|error| format!("the window system can't start: {error}"))
}

fn hold_running_mark() -> Option<deizar_desktop::RunningMark> {
    deizar_desktop::RunningMark::hold()
        .inspect_err(|error| log::warn!("the installer won't see this copy is running: {error}"))
        .ok()
}

/// Every quit path ends here, after the event loop: the timers stop, a download is cancelled (or a
/// finished update started), and the log closes last.
fn shut_down(session: &Session, logger: &FileLogger) {
    session.home.stop();
    let restart = session.updater.quit().finish();
    log::info!("shut down ({restart:?})");
    logger.close();
}

/// The longest the window stays hidden waiting for its first frame.
const FIRST_FRAME_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// Keeps the window hidden until its first frame is on it (Windows shows a window unpainted for a
/// moment: a white flash before a dark look), at most `FIRST_FRAME_WAIT`.
#[cfg(windows)]
fn hide_until_painted() {
    use deizar_windows::first_paint;
    if test_world::cloaks_window() {
        // a UI test run: cloaked as created, for the whole run (see `test_world`)
        if let Err(error) = deizar_windows::cloak::hide_windows_of_this_thread() {
            log::error!("the test window can't be kept off the screen, so it shows: {error}");
        }
        return;
    }
    if let Err(error) = first_paint::hide_until_painted() {
        log::warn!("the window shows before its first frame: {error}");
        return;
    }
    slint::Timer::single_shot(FIRST_FRAME_WAIT, || match first_paint::show_now() {
        Ok(true) => log::warn!("the window's first frame took over {FIRST_FRAME_WAIT:?}; it shows anyway"),
        Ok(false) => {}
        Err(error) => log::warn!("couldn't keep the window hidden until its first frame: {error}"),
    });
}

#[cfg(not(windows))]
fn hide_until_painted() {}
