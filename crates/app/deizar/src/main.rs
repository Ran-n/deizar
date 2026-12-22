/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:54:40.686577
+ Revised: 	2026/12/22 18:54:40.686577
*/

//! The exe's entry point: `--version`, the administrator's run of an update, or the app itself.

// Release builds are GUI-only; debug builds keep the console so stderr logging is visible.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        // `deizar --version` prints `Deizar X.Y.Z` and opens no window
        Some("--version") => deizar::print_version(),
        // the updater's elevated helper: before any window, log file or lock
        Some(flag) if flag == deizar_update::REPLACE_FLAG => {
            deizar::updating::replace_installed(arguments.get(1).map(std::path::PathBuf::from))
        }
        _ => deizar::run(),
    }
}
