/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 11:49:16.079217
+ Revised: 	2026/12/22 18:54:43.777568
*/

//! Where the settings are (`%APPDATA%\Breren\deizar`) and the log (`%LOCALAPPDATA%\Breren\deizar\logs`),
//! or both inside the `CONFIG_DIR_ENV` folder.

use std::path::PathBuf;

use super::store::ConfigStore;
use super::{APP_DIR_NAME, CONFIG_DIR_ENV, VENDOR_DIR_NAME};
use deizar_error::{AppError, Result};

impl ConfigStore {
    pub fn default_location() -> Result<Self> {
        Self::location(config_dir_override(), dirs::config_dir())
    }

    /// `override_dir` when given; otherwise `<config_dir>\Breren\deizar`, the publisher's folder.
    pub fn location(override_dir: Option<PathBuf>, config_dir: Option<PathBuf>) -> Result<Self> {
        if let Some(dir) = override_dir {
            return Ok(Self::in_dir(&dir));
        }
        let base = config_dir.ok_or(AppError::NoConfigDir)?;
        Ok(Self::in_dir(&base.join(VENDOR_DIR_NAME).join(APP_DIR_NAME)))
    }
}

/// The `CONFIG_DIR_ENV` folder, when set to something non-empty.
fn config_dir_override() -> Option<PathBuf> {
    std::env::var_os(CONFIG_DIR_ENV).filter(|dir| !dir.is_empty()).map(PathBuf::from)
}

/// The log's folder: `logs` inside [`local_dir`].
pub fn log_dir() -> Option<PathBuf> {
    log_dir_in(config_dir_override(), dirs::data_local_dir())
}

/// [`log_dir`] with its two inputs given, for the tests.
pub fn log_dir_in(override_dir: Option<PathBuf>, local_dir: Option<PathBuf>) -> Option<PathBuf> {
    local_dir_in(override_dir, local_dir).map(|dir| dir.join("logs"))
}

/// This computer's own data, kept out of the roaming profile (the log, update downloads):
/// `<local data>\Breren\deizar`, or the `CONFIG_DIR_ENV` folder itself when it is set.
pub fn local_dir() -> Option<PathBuf> {
    local_dir_in(config_dir_override(), dirs::data_local_dir())
}

/// [`local_dir`] with its two inputs given, for the tests.
pub fn local_dir_in(override_dir: Option<PathBuf>, local_dir: Option<PathBuf>) -> Option<PathBuf> {
    match override_dir {
        Some(dir) => Some(dir),
        None => local_dir.map(|base| base.join(VENDOR_DIR_NAME).join(APP_DIR_NAME)),
    }
}
