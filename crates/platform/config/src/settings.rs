/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 11:49:15.933016
+ Revised: 	2026/12/27 13:52:05.952700
*/

//! The fields of `settings.toml`: the clocks on the board, the time converter, the look, the window's
//! place and what the updater remembers. Every field has a default, so a file missing some (or
//! written by an older version) still loads; `format` says which layout wrote it, and a file from a
//! newer layout is refused by the store, so nothing it holds is lost by being written back.

use serde::{Deserialize, Serialize};

use crate::Language;

/// The layout this version writes. Raise it when a field changes meaning, never for a new field.
pub const FORMAT: u32 = 1;

/// The longest text kept from the file for a place's fields; longer ones are dropped as damaged.
pub const TEXT_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "format")]
    pub format: u32,
    /// The interface language the user picked; `None` follows the Windows language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<Language>,
    /// Light or dark; `None` follows the Windows setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeChoice>,
    /// 24-hour or 12-hour clocks.
    #[serde(default)]
    pub clock: ClockFormat,
    /// Whether the app looks for new versions by itself (Settings › Updates).
    #[serde(default = "yes")]
    pub check_automatically: bool,
    /// When the last successful check ended, in seconds since 1970. Only a record: every start checks,
    /// however recent this is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<i64>,
    /// The version the user skipped; it and older ones aren't offered. Only a version is kept (at
    /// most `VERSION_LIMIT` characters); anything else reads as none.
    #[serde(default, deserialize_with = "valid_version", skip_serializing_if = "Option::is_none")]
    pub skipped_version: Option<String>,
    /// The version that ran last, so a new one can say "Updated to …" once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_run_version: Option<String>,
    /// Why an update couldn't be started as the app closed; shown, then cleared, at the next start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_failed: Option<String>,
    /// Whether the board has been filled once; until then the first start puts the starting clocks on
    /// it, and afterwards an empty board stays empty.
    #[serde(default)]
    pub board_set_up: bool,
    /// The time converter, when it was open as the app closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub converter: Option<SavedConverter>,
    /// Where the window was when the app last closed; it opens there again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowPlace>,
    /// The clocks on the board, in their order. Last, because TOML writes it as an array of tables.
    #[serde(default, rename = "place", skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<SavedPlace>,
}

/// One clock on the board as saved: a country (its capital's time) or a city of it. The model's
/// `board` turns it back into a place of the catalogue, and drops one the catalogue no longer has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedPlace {
    /// ISO 3166-1 alpha-2, upper case
    pub country: String,
    /// The city's name in the catalogue, for a city; none for the country itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The city's time zone, which tells two cities of the same name in one country apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

/// The time converter as it was: which clock the picked time is read on, and the picked time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedConverter {
    /// The clock's place in `places`.
    pub reference: usize,
    /// The date and time picked on that clock, `2026-12-22T09:30`, in its own zone.
    pub time: String,
}

/// The window's place and size as the app closed (`deizar-ui-workspace`'s placement).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowPlace {
    /// The outer top-left corner, in physical pixels on the whole desktop.
    pub x: i32,
    pub y: i32,
    /// The content size, in logical pixels: the window keeps its size on a screen of another scale.
    pub width: u32,
    pub height: u32,
    /// Maximised; the place and size are then the ones it returns to when restored.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockFormat {
    /// 14:05
    #[default]
    H24,
    /// 2:05 PM
    H12,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: FORMAT,
            language: None,
            theme: None,
            clock: ClockFormat::default(),
            check_automatically: true,
            last_check: None,
            skipped_version: None,
            last_run_version: None,
            update_failed: None,
            board_set_up: false,
            converter: None,
            window: None,
            places: Vec::new(),
        }
    }
}

fn format() -> u32 {
    FORMAT
}

fn yes() -> bool {
    true
}

/// The longest skipped version kept.
pub const VERSION_LIMIT: usize = 64;

/// `text` if it is a version of at most `VERSION_LIMIT` characters.
pub fn checked_version(text: &str) -> Option<String> {
    (text.len() <= VERSION_LIMIT && semver::Version::parse(text).is_ok()).then(|| text.to_owned())
}

fn valid_version<'de, D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Option<String>, D::Error> {
    let text = Option::<String>::deserialize(deserializer)?;
    Ok(text.and_then(|text| {
        let checked = checked_version(&text);
        if checked.is_none() {
            log::warn!("the skipped version {text:?} in the settings isn't a version; ignored");
        }
        checked
    }))
}
