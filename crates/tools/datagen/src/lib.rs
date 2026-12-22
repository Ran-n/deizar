/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.342360
+ Revised: 	2026/12/22 20:33:44.342360
*/

//! Builds the place catalogue Deizar ships from four downloaded sources:
//!
//! - GeoNames `cities15000.txt` and `countryInfo.txt` (CC BY 4.0): the cities, their time zones,
//!   coordinates and populations, and each country's capital;
//! - the IANA time zone table `zone.tab` (public domain): a zone and coordinates for a country
//!   without a capital among the cities;
//! - CLDR `territories.json` and `timeZoneNames.json` per language (Unicode licence v3): the country
//!   names and the localised city names in English, Spanish and Galician;
//! - flag-icons' `flags/4x3/*.svg` (MIT): one flag per country.
//!
//! `build` reads them all and `write` puts the result in the repository: `countries.tsv` and
//! `cities.tsv` in the places crate, the flags of the countries kept in the shared UI crate.

pub mod catalogue;
pub mod cldr;
pub mod geonames;
pub mod write;
pub mod zones;

use std::path::{Path, PathBuf};

pub use catalogue::{Catalogue, CityRow, CountryRow};

/// The languages the catalogue carries names in, in the order of the columns.
pub const LANGUAGES: [&str; 3] = ["en", "es", "gl"];

/// Where the downloaded sources are.
#[derive(Debug, Clone)]
pub struct Sources {
    /// holds `cities15000.txt` and `countryInfo.txt`
    pub geonames: PathBuf,
    /// holds `terr-<lang>.json` and `tz-<lang>.json` for each of `LANGUAGES`
    pub cldr: PathBuf,
    /// holds `zone.tab`
    pub tz: PathBuf,
    /// holds `<code>.svg` for each flag
    pub flags: PathBuf,
}

/// Reads every source and builds the catalogue.
pub fn build(sources: &Sources) -> Result<Catalogue, String> {
    let cities = geonames::read_cities(&sources.geonames.join("cities15000.txt"))?;
    let countries = geonames::read_countries(&sources.geonames.join("countryInfo.txt"))?;
    let zones = zones::read_zone_tab(&sources.tz.join("zone.tab"))?;
    let names = cldr::read_names(&sources.cldr)?;
    catalogue::assemble(&catalogue::Inputs { cities, countries, zones, names, flags: &sources.flags })
}

/// Reads a whole text file, naming it in the error.
pub(crate) fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("could not read {}: {error}", path.display()))
}
