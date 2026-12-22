/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.140883
+ Revised: 	2026/12/22 20:35:06.349369
*/

//! Joins the sources into the two tables the app reads: one row per country (its capital's zone and
//! place, its name in each language) and one row per city (zone, place, population and the other
//! names a search should find it by). Every country kept has a flag and a zone; what was left out,
//! and why, is in `Catalogue::notes`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::cldr::Names;
use crate::geonames::{City, Country};
use crate::zones::ZoneRow;

#[derive(Debug, Clone, PartialEq)]
pub struct CountryRow {
    /// ISO 3166-1 alpha-2, upper case
    pub code: String,
    pub zone: String,
    pub latitude: f64,
    pub longitude: f64,
    /// in the order of `LANGUAGES`
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CityRow {
    pub name: String,
    pub country: String,
    pub zone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub population: u64,
    /// other spellings a search finds it by (Londres, Nueva York), without the name itself
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Catalogue {
    pub countries: Vec<CountryRow>,
    /// the most populous first
    pub cities: Vec<CityRow>,
    /// what was left out or filled in, for the person running the tool
    pub notes: Vec<String>,
}

pub struct Inputs<'a> {
    pub cities: Vec<City>,
    pub countries: Vec<Country>,
    pub zones: Vec<ZoneRow>,
    pub names: Names,
    pub flags: &'a Path,
}

pub fn assemble(inputs: &Inputs) -> Result<Catalogue, String> {
    let mut catalogue = Catalogue::default();
    for country in &inputs.countries {
        match country_row(country, inputs) {
            Ok(row) => catalogue.countries.push(row),
            Err(reason) => catalogue.notes.push(format!("{} {} left out: {reason}", country.code, country.name)),
        }
    }
    let kept: BTreeSet<&str> = catalogue.countries.iter().map(|row| row.code.as_str()).collect();
    let cities: Vec<&City> = inputs.cities.iter().filter(|city| kept.contains(city.country.as_str())).collect();
    let zone_cities = zone_cities(&cities, &inputs.names);
    let mut rows: Vec<CityRow> = cities
        .iter()
        .enumerate()
        .map(|(index, city)| {
            let role = if zone_cities.contains(&index) { CityRole::NamesItsZone } else { CityRole::Other };
            city_row(city, role, &inputs.names)
        })
        .collect();
    rows.sort_by(|a, b| b.population.cmp(&a.population).then_with(|| a.name.cmp(&b.name)));
    catalogue.cities = rows;
    check_text(&catalogue)?;
    Ok(catalogue)
}

fn country_row(country: &Country, inputs: &Inputs) -> Result<CountryRow, String> {
    if !inputs.flags.join(format!("{}.svg", country.code.to_lowercase())).is_file() {
        return Err("no flag".to_owned());
    }
    let (zone, latitude, longitude) = capital_place(country, inputs).ok_or("no time zone")?;
    let names = inputs.names.countries.iter().map(|names| names.get(&country.code).cloned()).collect::<Vec<_>>();
    let english = names.first().cloned().flatten().unwrap_or_else(|| country.name.clone());
    let names = names.into_iter().map(|name| name.unwrap_or_else(|| english.clone())).collect();
    Ok(CountryRow { code: country.code.clone(), zone, latitude, longitude, names })
}

/// The capital's zone and place: GeoNames' capital (`PPLC`), else the city named as the capital,
/// else the country's first line in `zone.tab`.
fn capital_place(country: &Country, inputs: &Inputs) -> Option<(String, f64, f64)> {
    let in_country = || inputs.cities.iter().filter(|city| city.country == country.code);
    let capital = in_country().find(|city| city.feature_code == "PPLC").or_else(|| {
        in_country()
            .filter(|city| !country.capital.is_empty() && city.name == country.capital)
            .max_by_key(|city| city.population)
    });
    if let Some(city) = capital {
        return Some((city.zone.clone(), city.latitude, city.longitude));
    }
    let row = inputs.zones.iter().find(|row| row.country == country.code)?;
    Some((row.zone.clone(), row.latitude, row.longitude))
}

/// Whether a city is the one its time zone is named after (Europe/Madrid → Madrid), whose names in
/// every language are then searchable too.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CityRole {
    NamesItsZone,
    Other,
}

fn city_row(city: &City, role: CityRole, names: &Names) -> CityRow {
    let mut aliases = BTreeMap::new();
    let mut add = |alias: &str| {
        let key = fold(alias);
        if key != fold(&city.name) && key != fold(&city.ascii_name) && !alias.contains(['\t', '|']) {
            aliases.entry(key).or_insert_with(|| alias.to_owned());
        }
    };
    if role == CityRole::NamesItsZone {
        names.cities.iter().filter_map(|cities| cities.get(&city.zone)).for_each(|name| add(name));
    }
    add(&city.ascii_name);
    let room = alias_room(city.population);
    city.alternate_names.iter().filter(|name| is_latin(name)).take(room).for_each(|name| add(name));
    CityRow {
        name: city.name.clone(),
        country: city.country.clone(),
        zone: city.zone.clone(),
        latitude: city.latitude,
        longitude: city.longitude,
        population: city.population,
        aliases: aliases.into_values().collect(),
    }
}

/// For each zone, the city it is named after (Madrid for Europe/Madrid, New York City for
/// America/New_York): the most populous one whose name starts with the zone's English city name. CLDR's
/// translations of the zone's city are that city's names.
fn zone_cities(cities: &[&City], names: &Names) -> BTreeSet<usize> {
    let mut best: BTreeMap<&str, (u64, usize)> = BTreeMap::new();
    for (index, city) in cities.iter().enumerate() {
        let from_id = city.zone.rsplit('/').next().unwrap_or_default().replace('_', " ");
        let english = fold(names.cities.first().and_then(|cities| cities.get(&city.zone)).unwrap_or(&from_id));
        let named = fold(&city.name).starts_with(&english) || fold(&city.ascii_name).starts_with(&english);
        let entry = best.entry(city.zone.as_str()).or_insert((0, usize::MAX));
        if named && city.population >= entry.0 {
            *entry = (city.population, index);
        }
    }
    best.into_values().map(|(_, index)| index).filter(|index| *index != usize::MAX).collect()
}

/// How many of GeoNames' alternate names a city keeps (they come without a language, so most are
/// noise): only the big cities, which people search for in many spellings.
fn alias_room(population: u64) -> usize {
    if population >= 1_000_000 { 40 } else { 0 }
}

/// Latin letters (with accents), spaces and the punctuation of place names; no other script.
fn is_latin(name: &str) -> bool {
    name.chars().all(|c| {
        c.is_ascii() && (c.is_ascii_alphanumeric() || " -'.".contains(c)) || ('\u{c0}'..='\u{24f}').contains(&c)
    })
}

fn fold(text: &str) -> String {
    text.to_lowercase()
}

fn check_text(catalogue: &Catalogue) -> Result<(), String> {
    let texts = catalogue.countries.iter().flat_map(|row| row.names.iter().chain([&row.zone]));
    let cities = catalogue.cities.iter().flat_map(|row| [&row.name, &row.zone].into_iter().chain(&row.aliases));
    match texts.chain(cities).find(|text| text.is_empty() || text.contains(['\t', '\n', '|'])) {
        Some(text) => Err(format!("{text:?} is empty or holds a tab, line break or |")),
        None => Ok(()),
    }
}
