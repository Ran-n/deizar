/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.558778
+ Revised: 	2026/12/22 20:33:43.558778
*/

//! The two tables in `data/`, compiled into the program and read once, on first use (the app warms
//! it at start, off the UI thread). Both are tab-separated with a header line; `cities.tsv` lists the
//! most populous city first and separates a city's other names with `|`.

use std::sync::OnceLock;

use deizar_config::{LANGUAGES, Language};

use crate::fold;

const COUNTRIES: &str = include_str!("../data/countries.tsv");
const CITIES: &str = include_str!("../data/cities.tsv");

#[derive(Debug, Clone, PartialEq)]
pub struct Country {
    /// ISO 3166-1 alpha-2, upper case
    pub code: String,
    /// the capital's time zone
    pub zone: String,
    pub latitude: f64,
    pub longitude: f64,
    /// in the order of `LANGUAGES`
    pub names: Vec<String>,
    /// `names` folded, for the search
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct City {
    pub name: String,
    pub country: String,
    pub zone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub population: u64,
    /// the city's other names (Londres, Nueva York)
    pub aliases: Vec<String>,
    /// the name and the aliases folded, for the search
    pub keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Catalogue {
    pub countries: Vec<Country>,
    /// the most populous first
    pub cities: Vec<City>,
}

impl Country {
    pub fn name(&self, language: Language) -> &str {
        self.names.get(language.index()).or(self.names.first()).map_or(self.code.as_str(), String::as_str)
    }
}

/// The catalogue the program carries; read the first time it is asked for.
pub fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let started = std::time::Instant::now();
        // the tables are part of the program and a test reads them whole, so they always parse
        let catalogue =
            Catalogue::parse(COUNTRIES, CITIES).expect("the place tables built into the program are readable");
        log::info!("place catalogue read in {} ms", started.elapsed().as_millis());
        catalogue
    })
}

impl Catalogue {
    pub fn parse(countries: &str, cities: &str) -> Result<Self, String> {
        Ok(Self { countries: rows(countries, parse_country)?, cities: rows(cities, parse_city)? })
    }

    pub fn country(&self, code: &str) -> Option<&Country> {
        self.countries.iter().find(|country| country.code.eq_ignore_ascii_case(code))
    }

    pub fn country_index(&self, code: &str) -> Option<usize> {
        self.countries.iter().position(|country| country.code.eq_ignore_ascii_case(code))
    }

    /// The city of that country with that name and zone (two cities of one country can share a name).
    pub fn city_index(&self, country: &str, name: &str, zone: Option<&str>) -> Option<usize> {
        let same_zone = |city: &City| zone.is_none_or(|zone| city.zone == zone);
        self.cities
            .iter()
            .position(|city| city.country.eq_ignore_ascii_case(country) && city.name == name && same_zone(city))
    }
}

/// Every line after the header, parsed, an error naming the line that failed.
fn rows<T>(text: &str, parse: fn(&[&str]) -> Result<T, String>) -> Result<Vec<T>, String> {
    let lines = text.lines().enumerate().skip(1).filter(|(_, line)| !line.is_empty());
    lines
        .map(|(index, line)| {
            parse(&line.split('\t').collect::<Vec<_>>()).map_err(|error| format!("line {}: {error}", index + 1))
        })
        .collect()
}

fn parse_country(columns: &[&str]) -> Result<Country, String> {
    let [code, zone, latitude, longitude, names @ ..] = columns else { return Err("too few columns".to_owned()) };
    if names.len() != LANGUAGES.len() {
        return Err(format!("{} names, {} expected", names.len(), LANGUAGES.len()));
    }
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    Ok(Country {
        code: (*code).to_owned(),
        zone: (*zone).to_owned(),
        latitude: number(latitude)?,
        longitude: number(longitude)?,
        keys: names.iter().map(|name| fold(name)).collect(),
        names,
    })
}

fn parse_city(columns: &[&str]) -> Result<City, String> {
    let [name, country, zone, latitude, longitude, population, aliases] = columns else {
        return Err(format!("{} columns, 7 expected", columns.len()));
    };
    let aliases: Vec<String> = aliases.split('|').filter(|alias| !alias.is_empty()).map(str::to_owned).collect();
    Ok(City {
        keys: std::iter::once(*name).chain(aliases.iter().map(String::as_str)).map(fold).collect(),
        name: (*name).to_owned(),
        country: (*country).to_owned(),
        zone: (*zone).to_owned(),
        latitude: number(latitude)?,
        longitude: number(longitude)?,
        population: population.parse().map_err(|_| format!("population {population:?} isn't a number"))?,
        aliases,
    })
}

fn number(text: &str) -> Result<f64, String> {
    text.parse().map_err(|_| format!("{text:?} isn't a number"))
}
