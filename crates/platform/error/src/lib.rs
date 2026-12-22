/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:30.190729
+ Revised: 	2026/12/21 00:42:30.357472
*/

//! The app's one error type, `AppError`: what failed, with the details a person needs. How an error reads
//! in each language is in `deizar-ui-texts`. A platform crate, so every crate can use it: it names no
//! model or UI type.

use std::io;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, AppError>;

/// Display text is English and meant for the log; the UI shows the translated text instead.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not access {path}: {source}")]
    Io { path: PathBuf, source: io::Error },

    #[error("could not read the settings file {path}: {source}")]
    ConfigParse { path: PathBuf, source: toml::de::Error },

    #[error("could not write the settings file: {0}")]
    ConfigSerialize(#[from] toml::ser::Error),

    #[error("could not find the user settings folder")]
    NoConfigDir,

    #[error("{0} does not exist")]
    NotFound(PathBuf),

    #[error("{0} already exists")]
    AlreadyExists(PathBuf),

    /// a settings file written by a newer Deizar, which this one can't be sure to read right
    #[error("the settings file {path} was written by a newer version of Deizar (format {found})")]
    NewerSettings { path: PathBuf, found: u32 },
}

/// Builds a `map_err` adapter that tags an I/O error with the path it happened on.
pub fn io_at(path: &Path) -> impl FnOnce(io::Error) -> AppError + '_ {
    move |source| AppError::Io { path: path.to_path_buf(), source }
}
