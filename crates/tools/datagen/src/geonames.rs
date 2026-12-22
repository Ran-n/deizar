/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.297358
+ Revised: 	2026/12/22 20:33:44.297358
*/

//! Reads GeoNames' tab-separated dumps: `cities15000.txt` (every place of 15 000 people or more) and
//! `countryInfo.txt` (one line per country, `#` lines are comments). Column numbers are from
//! <https://download.geonames.org/export/dump/readme.txt>.

use std::path::Path;

use crate::read_text;

/// One line of `cities15000.txt`, the columns the catalogue uses.
#[derive(Debug, Clone, PartialEq)]
pub struct City {
    pub name: String,
    pub ascii_name: String,
    pub alternate_names: Vec<String>,
    pub latitude: f64,
    pub longitude: f64,
    /// `PPLC` for a capital
    pub feature_code: String,
    pub country: String,
    pub population: u64,
    pub zone: String,
}

/// One line of `countryInfo.txt`, the columns the catalogue uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country {
    pub code: String,
    pub name: String,
    /// empty for a country without one (Antarctica, uninhabited islands)
    pub capital: String,
}

pub fn read_cities(path: &Path) -> Result<Vec<City>, String> {
    let text = read_text(path)?;
    text.lines().enumerate().map(|(index, line)| parse_city(line).map_err(|error| at(path, index, &error))).collect()
}

pub fn read_countries(path: &Path) -> Result<Vec<Country>, String> {
    let text = read_text(path)?;
    let lines = text.lines().enumerate().filter(|(_, line)| !line.starts_with('#') && !line.trim().is_empty());
    lines.map(|(index, line)| parse_country(line).map_err(|error| at(path, index, &error))).collect()
}

/// A city line: 19 tab-separated columns.
pub fn parse_city(line: &str) -> Result<City, String> {
    let columns: Vec<&str> = line.split('\t').collect();
    if columns.len() < 19 {
        return Err(format!("{} columns, 19 expected", columns.len()));
    }
    Ok(City {
        name: columns[1].trim().to_owned(),
        ascii_name: columns[2].trim().to_owned(),
        alternate_names: columns[3]
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
        latitude: number(columns[4], "latitude")?,
        longitude: number(columns[5], "longitude")?,
        feature_code: columns[7].to_owned(),
        country: columns[8].to_owned(),
        population: columns[14].parse().map_err(|_| format!("population {:?} isn't a number", columns[14]))?,
        zone: columns[17].to_owned(),
    })
}

/// A country line: at least the six first columns (code, ISO3, numeric, FIPS, name, capital).
pub fn parse_country(line: &str) -> Result<Country, String> {
    let columns: Vec<&str> = line.split('\t').collect();
    if columns.len() < 6 {
        return Err(format!("{} columns, at least 6 expected", columns.len()));
    }
    Ok(Country {
        code: columns[0].to_owned(),
        name: columns[4].trim().to_owned(),
        capital: columns[5].trim().to_owned(),
    })
}

fn number(text: &str, what: &str) -> Result<f64, String> {
    text.parse().map_err(|_| format!("{what} {text:?} isn't a number"))
}

fn at(path: &Path, index: usize, error: &str) -> String {
    format!("{} line {}: {error}", path.display(), index + 1)
}
