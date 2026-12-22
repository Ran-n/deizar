/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.221517
+ Revised: 	2026/12/22 20:33:45.221517
*/

//! Every text the Rust side puts on screen, in each interface language. The Slint screens translate
//! their own words from `deizar-ui-shared`'s `.po` files; what Rust computes (times, offsets, dates,
//! notes, errors, the updater's lines) is worded here, one `match` arm per language, so a missing
//! translation is a compile error.

pub mod about;
pub mod app;
pub mod calendar;
pub mod clock;
pub mod converter;
pub mod errors;
pub mod places;
pub mod update;

pub use deizar_config::{LANGUAGES, Language};

/// A language's own name, as the language picker shows it (never translated).
pub fn native_name(language: Language) -> &'static str {
    match language {
        Language::English => "English",
        Language::Spanish => "Español",
        Language::Galician => "Galego",
    }
}
