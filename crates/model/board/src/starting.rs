/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.192053
+ Revised: 	2026/12/22 20:33:43.192053
*/

//! The clocks a first start shows: the computer's own place first, then a spread of countries around
//! the world. The own place is the country of Windows' region (`ES` from `gl-ES`) when its clocks agree
//! with the computer's right now: Windows names a zone by its offset, so a computer in Madrid reports
//! Europe/Paris, and the region tells Spain from France. Otherwise it is the country whose capital
//! keeps the computer's zone, else the biggest city in that zone.

use deizar_places::{Catalogue, Place};
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::Board;

/// The countries after the computer's own, west to east.
pub const STARTING_COUNTRIES: [&str; 7] = ["US", "BR", "GB", "IN", "CN", "JP", "AU"];

/// What a first start knows about the computer.
#[derive(Debug, Clone, Copy)]
pub struct Computer<'a> {
    /// its time zone; `iana_name` is `None` for a zone Windows has no IANA name for
    pub zone: &'a TimeZone,
    /// Windows' region, the part after the language in its locale (`ES` in `gl-ES`)
    pub region: Option<&'a str>,
    pub now: Timestamp,
}

/// The first start's board for `computer`.
pub fn starting(catalogue: &Catalogue, computer: Computer) -> Board {
    let own = region_country(catalogue, computer)
        .or_else(|| computer.zone.iana_name().and_then(|zone| own_place(catalogue, zone)));
    let others = STARTING_COUNTRIES.iter().filter_map(|code| catalogue.country_index(code).map(Place::Country));
    Board::new(own.into_iter().chain(others).collect())
}

/// The region's country, when its capital's clocks show what the computer's do at `now`.
fn region_country(catalogue: &Catalogue, computer: Computer) -> Option<Place> {
    let index = catalogue.country_index(computer.region?)?;
    let capital = TimeZone::get(&catalogue.countries[index].zone).ok()?;
    (capital.to_offset(computer.now) == computer.zone.to_offset(computer.now)).then_some(Place::Country(index))
}

fn own_place(catalogue: &Catalogue, zone: &str) -> Option<Place> {
    if let Some(index) = catalogue.countries.iter().position(|country| country.zone == zone) {
        return Some(Place::Country(index));
    }
    // the catalogue lists the biggest city first
    catalogue.cities.iter().position(|city| city.zone == zone).map(Place::City)
}
