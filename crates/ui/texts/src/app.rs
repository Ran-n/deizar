/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.109964
+ Revised: 	2026/12/22 20:33:45.109964
*/

//! The app's own words around the window.

use deizar_config::Language;

/// The window couldn't be opened; shown in a message box, as there is no window to show it in.
pub fn window_failed(language: Language, reason: &str) -> String {
    match language {
        Language::English => format!("Deizar couldn't open its window: {reason}"),
        Language::Spanish => format!("Deizar no pudo abrir su ventana: {reason}"),
        Language::Galician => format!("Deizar non puido abrir a súa xanela: {reason}"),
    }
}
