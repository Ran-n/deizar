/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.146590
+ Revised: 	2026/12/22 20:33:45.146590
*/

//! The converter's notes: when the picked time doesn't exist on the reference clock (the spring gap)
//! or happens twice there (the autumn fold), and the answer to a time that doesn't read.

use deizar_config::Language;

/// `picked` (as typed, `02:30`) never happens at `place` that day; the clocks show `shown` instead.
pub fn skipped(language: Language, picked: &str, shown: &str, place: &str) -> String {
    match language {
        Language::English => {
            format!("{picked} doesn't happen in {place} that day: the clocks jump forward, so it's {shown} there.")
        }
        Language::Spanish => format!(
            "Las {picked} no existen en {place} ese día: los relojes se adelantan, así que allí son las {shown}."
        ),
        Language::Galician => {
            format!("As {picked} non existen en {place} ese día: os reloxos adiántanse, así que alí son as {shown}.")
        }
    }
}

/// `picked` happens twice at `place` that day; the first one is shown.
pub fn repeated(language: Language, picked: &str, place: &str) -> String {
    match language {
        Language::English => {
            format!("{picked} happens twice in {place} that day, as the clocks go back; the clocks show the first.")
        }
        Language::Spanish => format!(
            "Las {picked} pasan dos veces en {place} ese día, porque los relojes se atrasan; se muestra la primera."
        ),
        Language::Galician => format!(
            "As {picked} pasan dúas veces en {place} ese día, porque os reloxos se atrasan; móstrase a primeira."
        ),
    }
}

/// A typed time that isn't one.
pub fn unreadable_time(language: Language) -> &'static str {
    match language {
        Language::English => "Type a time like 9:30, 21:30 or 9:30 pm.",
        Language::Spanish => "Escribe una hora como 9:30, 21:30 o 9:30 p. m.",
        Language::Galician => "Escribe unha hora como 9:30, 21:30 ou 9:30 p. m.",
    }
}

/// A date beyond the calendar the zone database covers.
pub fn out_of_range(language: Language) -> &'static str {
    match language {
        Language::English => "That date is too far away to convert.",
        Language::Spanish => "Esa fecha está demasiado lejos para convertirla.",
        Language::Galician => "Esa data está demasiado lonxe para convertela.",
    }
}
