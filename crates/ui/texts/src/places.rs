/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.259686
+ Revised: 	2026/12/22 20:33:45.259686
*/

//! How a search result is described under its name.

use deizar_config::Language;

/// A country's line: it shows its capital's time.
pub fn country_detail(language: Language, capital_city: &str) -> String {
    match language {
        Language::English => format!("Country · {capital_city} time"),
        Language::Spanish => format!("País · hora de {capital_city}"),
        Language::Galician => format!("País · hora de {capital_city}"),
    }
}

/// A city's line: its country.
pub fn city_detail(country: &str) -> String {
    country.to_owned()
}
