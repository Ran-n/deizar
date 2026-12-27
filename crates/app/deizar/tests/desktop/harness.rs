/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:24.455305
+ Revised: 	2026/12/27 13:52:05.821716
*/

//! The real `deizar.exe`, started on a scratch settings folder with the test spec, its window found and
//! captured with `PrintWindow` through the platform's test helpers. The window is cloaked by the app
//! itself (`test_world`), so a run never shows on the user's screen unless `DEIZAR_SHOW_TEST_WINDOW=1`.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use deizar_config::CONFIG_DIR_ENV;
use deizar_desktop::test_window::{self, Capture};
use deizar_storage::test_support::scratch_dir;
use tempfile::TempDir;

use crate::setup::Setup;

/// The fixed world every run starts in: a computer on New York time in the US, at 15:00 UTC on a July day.
/// Not the developer's own zone or region, so a broken switch shows up in the baselines.
pub const SPEC: &str = "now=2026-07-14T15:00:00Z;zone=America/New_York;region=US";
/// How long the app may take to show its window, or a page to change. Deizar's own start takes about a
/// second; on a PC with every core busy, opening the window with the graphics driver was seen to take 17 s
/// for six at once, so the limit is far above it. It costs nothing when all is well.
const STARTUP: Duration = Duration::from_secs(120);
/// The share of the window a new page changes at least, and one wheel turn: both far above a hover's highlight.
const NEW_PAGE_SHARE: f64 = 0.1;
const SCROLLED_SHARE: f64 = 0.03;
/// The share a list opening over a page changes: its options and its edge, far above the button's highlight.
const OPENED_LIST_SHARE: f64 = 0.01;
/// Wheel turns between two looks at whether the page has reached its end.
const TURNS_TOWARDS_END: i32 = 10;
/// How many captures in a row, 250 ms apart, must agree before the window counts as settled.
const SETTLED_CAPTURES: u32 = 3;
/// How long the app may take to exit after its window is closed.
const SHUTDOWN: Duration = Duration::from_secs(10);

/// One window on the screen at a time: the runs take turns, so a slow machine never starves a window's
/// first paint and every capture sees the window it was started for.
fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// One running `deizar.exe` and its window; killed on drop if it is still running.
pub struct Run {
    _turn: MutexGuard<'static, ()>,
    child: Child,
    /// the app's process, and its main window
    pub pid: u32,
    pub hwnd: isize,
    /// the scratch folder (outside the user's profile); the settings and the log are in its `config`
    scratch: TempDir,
}

impl Run {
    /// Starts the app on `setup`, and waits until its window is shown and painted.
    pub fn start(setup: Setup) -> Self {
        let turn = turn();
        let scratch = scratch_dir();
        let config = scratch.path().join("config");
        fs::create_dir_all(&config).unwrap();
        fs::write(config.join("settings.toml"), setup.settings_text()).unwrap();
        let mut child = spawn(&config, scratch.path(), setup);
        let pid = child.id();
        let hwnd = match wait_for_window(&mut child) {
            Ok(hwnd) => hwnd,
            Err(problem) => {
                // a run that never shows its window must not leave the app running behind the failure
                let _ = child.kill();
                let _ = child.wait();
                panic!("{problem}; the run's log: {}", config.join("logs").join("deizar.log").display());
            }
        };
        let mut run = Self { _turn: turn, child, pid, hwnd, scratch };
        run.settle();
        run
    }

    /// The window's client area, once `SETTLED_CAPTURES` captures in a row agree and show something: a
    /// window still unpainted is one colour, and such captures agree too. Two in a row weren't enough on a
    /// busy machine: the app can pause longer than one interval between the wheel turns it handles.
    pub fn settled_capture(&self) -> Capture {
        let deadline = Instant::now() + STARTUP;
        let mut previous = test_window::capture(self.hwnd).expect("the window can be captured");
        let mut agreeing = 1;
        loop {
            thread::sleep(Duration::from_millis(250));
            let next = test_window::capture(self.hwnd).expect("the window can be captured");
            let same = next.rgba == previous.rgba && next.width == previous.width && !is_blank(&next);
            agreeing = if same { agreeing + 1 } else { 1 };
            if agreeing == SETTLED_CAPTURES {
                return next;
            }
            assert!(Instant::now() < deadline, "the window never settled");
            previous = next;
        }
    }

    /// The window once a page has replaced what `before` shows, then settled. Waits for that change rather
    /// than a fixed time, since a page can take a while to draw. A hover's highlight is far below the change
    /// of a page: at least a tenth of the window must differ, or the wait goes on.
    pub fn settled_after(&self, before: &Capture) -> Capture {
        self.settled_once_changed(before, NEW_PAGE_SHARE)
    }

    /// The window once a list has opened over the page in `before`, then settled.
    pub fn opened_over(&self, before: &Capture) -> Capture {
        self.settled_once_changed(before, OPENED_LIST_SHARE)
    }

    /// The settled window, once at least `share` of it differs from `before`.
    fn settled_once_changed(&self, before: &Capture, share: f64) -> Capture {
        let deadline = Instant::now() + STARTUP;
        while Instant::now() < deadline {
            thread::sleep(Duration::from_millis(150));
            let now = test_window::capture(self.hwnd).expect("the window can be captured");
            if differing_share(&now, before) >= share {
                return self.settled_capture();
            }
        }
        panic!("the window didn't change within {STARTUP:?}");
    }

    /// The window after the wheel turned down `notches` times over client point (x, y). Each turn is waited
    /// for: turns that reach a busy app faster than it draws don't all move the page.
    pub fn scrolled_down(&self, (x, y): (i32, i32), notches: u32) -> Capture {
        let mut page = self.settled_capture();
        for _ in 0..notches {
            self.turn_wheel((x, y), 1);
            page = self.settled_once_changed(&page, SCROLLED_SHARE);
        }
        page
    }

    /// The window scrolled down to its end: the wheel turns until the page no longer moves.
    pub fn scrolled_to_end(&self, at: (i32, i32)) -> Capture {
        let deadline = Instant::now() + STARTUP;
        let mut previous = self.settled_capture();
        while Instant::now() < deadline {
            self.turn_wheel(at, TURNS_TOWARDS_END);
            let now = self.settled_capture();
            if now.rgba == previous.rgba {
                return now;
            }
            previous = now;
        }
        panic!("the page still scrolls after {STARTUP:?}");
    }

    fn turn_wheel(&self, (x, y): (i32, i32), notches: i32) {
        for _ in 0..notches {
            test_window::scroll(self.hwnd, x, y, 1).expect("the wheel turn is posted");
            thread::sleep(Duration::from_millis(40));
        }
        thread::sleep(Duration::from_millis(300));
    }

    /// A left click at client coordinates (physical pixels), as posted window messages.
    /// The pointer moves onto the control first, as it does for a person: a button presses only once it
    /// has the pointer.
    pub fn click(&self, x: i32, y: i32) {
        test_window::hover(self.hwnd, x, y).expect("the move is posted");
        thread::sleep(Duration::from_millis(100));
        test_window::click(self.hwnd, x, y).expect("the click is posted");
        thread::sleep(Duration::from_millis(300));
    }

    /// Closes the window the way its close button does and waits for the app to exit cleanly; the log
    /// must then say it shut down.
    pub fn quit(mut self) -> String {
        test_window::close(self.hwnd).expect("the close is posted");
        let deadline = Instant::now() + SHUTDOWN;
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "deizar.exe didn't exit within {SHUTDOWN:?} of its close");
            thread::sleep(Duration::from_millis(50));
        };
        assert!(status.success(), "deizar.exe exited with {status}");
        let log = fs::read_to_string(self.log_path()).unwrap_or_default();
        assert!(log.contains("shut down"), "the log doesn't show a clean shut down:\n{log}");
        log
    }

    /// The run's stderr and log file, for a failing test to show.
    pub fn log_path(&self) -> PathBuf {
        self.scratch.path().join("config").join("logs").join("deizar.log")
    }

    /// Lets the first frames paint before the test reads the window.
    fn settle(&mut self) {
        thread::sleep(Duration::from_millis(500));
        self.settled_capture();
    }
}

/// Whether every pixel of the capture is the same colour (a window not painted yet).
fn is_blank(capture: &Capture) -> bool {
    capture.rgba.as_chunks::<4>().0.windows(2).all(|pair| pair[0] == pair[1])
}

/// The share of pixels (0 to 1) that differ between two captures of the same size.
fn differing_share(now: &Capture, before: &Capture) -> f64 {
    let total = (now.width * now.height).max(1) as f64;
    let changed =
        now.rgba.as_chunks::<4>().0.iter().zip(before.rgba.as_chunks::<4>().0).filter(|(a, b)| a != b).count();
    changed as f64 / total
}

impl Drop for Run {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// Starts `deizar.exe` on `config`, with the test spec set; its window is cloaked unless the run shows it.
fn spawn(config: &Path, cwd: &Path, setup: Setup) -> Child {
    let stderr = File::create(cwd.join("deizar.stderr")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_deizar"));
    command
        .env(CONFIG_DIR_ENV, config)
        .env(deizar::lifecycle::TEST_DRIVER_VAR, SPEC)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr));
    // a person watching a run sets the variable in their shell; the run then shows its window as well
    let watched = std::env::var(deizar::test_world::SHOW_WINDOW_VAR).as_deref() == Ok("1");
    if setup.shown || watched {
        command.env(deizar::test_world::SHOW_WINDOW_VAR, "1");
    } else {
        command.env_remove(deizar::test_world::SHOW_WINDOW_VAR);
    }
    command.spawn().expect("deizar.exe starts")
}

/// Waits until the app's window is shown (cloaked counts as shown); a child that exits first is an error.
fn wait_for_window(child: &mut Child) -> Result<isize, String> {
    let deadline = Instant::now() + STARTUP;
    loop {
        if let Some(hwnd) = test_window::find_window(child.id()) {
            return Ok(hwnd);
        }
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Err(format!("deizar.exe exited before its window showed: {status}"));
        }
        if Instant::now() >= deadline {
            return Err(format!("deizar.exe showed no window within {STARTUP:?}"));
        }
        thread::sleep(Duration::from_millis(100));
    }
}
