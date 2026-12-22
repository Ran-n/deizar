/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:30.062570
+ Revised: 	2026/12/22 18:54:44.187707
*/

//! `settings.toml`: everything Deizar remembers between runs. `settings` holds the fields and the
//! rules that read them, `language` the interface languages they name, `store` reads and writes the
//! file, `place` finds the folder it lives in.

mod language;
mod place;
mod settings;
mod store;

pub use language::{LANGUAGES, Language, region_from_locale, system_region};
pub use place::{local_dir, local_dir_in, log_dir, log_dir_in};
pub use settings::{
    ClockFormat, FORMAT, SavedConverter, SavedPlace, Settings, TEXT_LIMIT, ThemeChoice, VERSION_LIMIT, WindowPlace,
    checked_version,
};
pub use store::ConfigStore;

pub const APP_DIR_NAME: &str = "deizar";
/// The publisher, whose folder holds the app's own: `%APPDATA%\Breren\deizar`.
pub const VENDOR_DIR_NAME: &str = "Breren";
pub const CONFIG_FILE_NAME: &str = "settings.toml";
/// Moves the settings folder elsewhere, e.g. to run the app against a scratch copy.
pub const CONFIG_DIR_ENV: &str = "DEIZAR_CONFIG_DIR";
