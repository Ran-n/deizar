/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.071414
+ Revised: 	2026/12/22 20:33:45.071414
*/

//! The About section's words that Rust puts together.

use deizar_config::Language;

/// A link that didn't open, with the address so it can be copied by hand.
pub fn not_opened(language: Language, address: &str, reason: &str) -> String {
    match language {
        Language::English => format!("Couldn't open {address} ({reason}). Copy it into your browser instead."),
        Language::Spanish => format!("No se pudo abrir {address} ({reason}). Cópialo en el navegador."),
        Language::Galician => format!("Non se puido abrir {address} ({reason}). Cópiao no navegador."),
    }
}
