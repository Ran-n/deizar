/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.372000
+ Revised: 	2026/12/27 13:52:06.206146
*/

//! Switches the whole window to a language: Slint's bundled translations (`deizar-ui-shared`'s
//! `lang/`) and the one the language picker shows. The Rust-side texts take the language as an
//! argument, so they follow at the next redraw.

use deizar_config::Language;
use deizar_ui_shared::ui::{AppWindow, Preferences};
use slint::ComponentHandle;

/// Must run after the window exists, because Slint loads its translations with the first component.
pub fn apply(window: &AppWindow, language: Language) {
    if let Err(error) = slint::select_bundled_translation(language.code()) {
        log::error!("could not switch the interface to \"{}\": {error:?}", language.code());
    }
    window.global::<Preferences>().set_language(i32::try_from(language.index()).unwrap_or_default());
    log::info!("interface language: {}", language.code());
}
