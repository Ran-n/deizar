/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.192672
+ Revised: 	2026/12/22 20:33:44.192672
*/

//! Reads CLDR's JSON (the `cldr-json` repository): country names from
//! `cldr-localenames-full/main/<lang>/territories.json` and localised city names from the exemplar
//! cities in `cldr-dates-full/main/<lang>/dates/timeZoneNames.json`. The downloads are saved as
//! `terr-<lang>.json` and `tz-<lang>.json`.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::{LANGUAGES, read_text};

/// Names per language, in the order of `LANGUAGES`.
#[derive(Debug, Clone, Default)]
pub struct Names {
    /// country code (`ES`) → name, one map per language
    pub countries: Vec<BTreeMap<String, String>>,
    /// zone (`America/New_York`) → its city's name, one map per language; a zone whose city CLDR
    /// writes like its identifier is missing from the map
    pub cities: Vec<BTreeMap<String, String>>,
}

pub fn read_names(folder: &Path) -> Result<Names, String> {
    let mut names = Names::default();
    for language in LANGUAGES {
        let territories = read_json(&folder.join(format!("terr-{language}.json")))?;
        names.countries.push(territory_names(&territories, language)?);
        let zones = read_json(&folder.join(format!("tz-{language}.json")))?;
        names.cities.push(exemplar_cities(&zones, language)?);
    }
    Ok(names)
}

/// `main.<lang>.localeDisplayNames.territories`, without the `-alt-` variants and the numeric
/// regions (`001`, `419`).
pub fn territory_names(json: &Value, language: &str) -> Result<BTreeMap<String, String>, String> {
    let territories = json
        .pointer(&format!("/main/{language}/localeDisplayNames/territories"))
        .and_then(Value::as_object)
        .ok_or_else(|| format!("no territories for {language}"))?;
    let codes =
        territories.iter().filter(|(code, _)| code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_uppercase()));
    Ok(codes.filter_map(|(code, name)| Some((code.clone(), name.as_str()?.to_owned()))).collect())
}

/// `main.<lang>.dates.timeZoneNames.zone`, walked down to every `exemplarCity`.
pub fn exemplar_cities(json: &Value, language: &str) -> Result<BTreeMap<String, String>, String> {
    let zones = json
        .pointer(&format!("/main/{language}/dates/timeZoneNames/zone"))
        .ok_or_else(|| format!("no zones for {language}"))?;
    let mut cities = BTreeMap::new();
    collect_cities(zones, "", &mut cities);
    Ok(cities)
}

fn collect_cities(node: &Value, path: &str, cities: &mut BTreeMap<String, String>) {
    let Some(object) = node.as_object() else { return };
    if let Some(city) = object.get("exemplarCity").and_then(Value::as_str) {
        cities.insert(path.to_owned(), city.to_owned());
    }
    for (key, child) in object.iter().filter(|(_, child)| child.is_object()) {
        let child_path = if path.is_empty() { key.clone() } else { format!("{path}/{key}") };
        collect_cities(child, &child_path, cities);
    }
}

fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read_text(path)?).map_err(|error| format!("{} isn't JSON: {error}", path.display()))
}
