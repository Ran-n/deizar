/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.679644
+ Revised: 	2026/12/23 00:56:58.546444
*/

//! The generator on small hand-made sources: each reader, the join (capital, fallback zone, names,
//! aliases, what is left out) and the written tables.

use std::collections::BTreeMap;

use deizar_datagen::catalogue::{Inputs, assemble};
use deizar_datagen::cldr::{Names, exemplar_cities, territory_names};
use deizar_datagen::geonames::{City, Country, parse_city, parse_country};
use deizar_datagen::write::{cities_tsv, countries_tsv, write_all};
use deizar_datagen::zones::{ZoneRow, parse_coordinates, parse_line};

/// A city in `(country, zone)`.
fn city(name: &str, (country, zone): (&str, &str), population: u64, code: &str) -> City {
    City {
        name: name.to_owned(),
        ascii_name: name.to_owned(),
        alternate_names: Vec::new(),
        latitude: 40.0,
        longitude: -3.0,
        feature_code: code.to_owned(),
        country: country.to_owned(),
        population,
        zone: zone.to_owned(),
    }
}

fn country(code: &str, name: &str, capital: &str) -> Country {
    Country { code: code.to_owned(), name: name.to_owned(), capital: capital.to_owned() }
}

fn names() -> Names {
    let map = |pairs: &[(&str, &str)]| {
        pairs.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect::<BTreeMap<_, _>>()
    };
    Names {
        countries: vec![
            map(&[("ES", "Spain"), ("US", "United States")]),
            map(&[("ES", "España")]),
            map(&[("ES", "España")]),
        ],
        cities: vec![map(&[]), map(&[("America/New_York", "Nueva York")]), map(&[("America/New_York", "Nova York")])],
    }
}

/// A flags folder with the given codes' files.
fn flags(codes: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for code in codes {
        std::fs::write(dir.path().join(format!("{code}.svg")), "<svg/>").unwrap();
    }
    dir
}

#[test]
fn coordinates_in_both_iso_6709_forms_are_read() {
    let (latitude, longitude) = parse_coordinates("+4024-00341").unwrap();
    assert!((latitude - 40.4).abs() < 1e-9 && (longitude + (3.0 + 41.0 / 60.0)).abs() < 1e-9);
    let (latitude, longitude) = parse_coordinates("-690022+0393524").unwrap();
    assert!((latitude + (69.0 + 22.0 / 3600.0)).abs() < 1e-9);
    assert!((longitude - (39.0 + 35.0 / 60.0 + 24.0 / 3600.0)).abs() < 1e-9);
    assert!(parse_coordinates("4024-00341").is_err(), "no sign");
    assert!(parse_coordinates("+40-003").is_err(), "too short");
}

#[test]
fn a_zone_tab_line_is_read() {
    let row = parse_line("ES\t+4024-00341\tEurope/Madrid\tSpain (mainland)").unwrap();
    assert_eq!((row.country.as_str(), row.zone.as_str()), ("ES", "Europe/Madrid"));
    assert!(parse_line("ES\t+4024-00341").is_err());
}

#[test]
fn a_geonames_city_line_is_read() {
    let line = "3117735\tMadrid\tMadrid\tMadri,Madrit\t40.4165\t-3.70256\tP\tPPLC\tES\t\t29\tM\t\t\t3255944\t\t667\tEurope/Madrid\t2024-01-01";
    let city = parse_city(line).unwrap();
    assert_eq!(city.alternate_names, ["Madri", "Madrit"]);
    assert_eq!((city.population, city.zone.as_str(), city.feature_code.as_str()), (3_255_944, "Europe/Madrid", "PPLC"));
    assert!(parse_city("1\tshort").is_err());
    assert!(parse_city(&line.replace("3255944", "many")).is_err(), "a population that isn't a number");
}

#[test]
fn a_geonames_country_line_is_read() {
    let line = "ES\tESP\t724\tSP\tSpain\tMadrid\t504782\t47000000\tEU";
    assert_eq!(parse_country(line).unwrap(), country("ES", "Spain", "Madrid"));
    assert!(parse_country("ES\tESP").is_err());
}

#[test]
fn cldr_territories_keep_only_the_country_codes() {
    let json = serde_json::json!({"main": {"es": {"localeDisplayNames": {"territories": {
        "ES": "España", "001": "Mundo", "GB-alt-short": "RU", "GB": "Reino Unido"}}}}});
    let names = territory_names(&json, "es").unwrap();
    assert_eq!(names.keys().collect::<Vec<_>>(), ["ES", "GB"]);
    assert!(territory_names(&json, "gl").is_err(), "a language that isn't in the file");
}

#[test]
fn cldr_exemplar_cities_are_found_at_any_depth() {
    let json = serde_json::json!({"main": {"es": {"dates": {"timeZoneNames": {"zone": {
        "America": {"New_York": {"exemplarCity": "Nueva York"}, "Argentina": {"Buenos_Aires": {"exemplarCity": "Buenos Aires"}}},
        "Europe": {"Madrid": {"long": {"daylight": "x"}}}}}}}}});
    let cities = exemplar_cities(&json, "es").unwrap();
    assert_eq!(cities.get("America/New_York").map(String::as_str), Some("Nueva York"));
    assert_eq!(cities.get("America/Argentina/Buenos_Aires").map(String::as_str), Some("Buenos Aires"));
    assert!(!cities.contains_key("Europe/Madrid"));
}

#[test]
fn a_country_takes_its_capitals_zone_and_its_names() {
    let cities = vec![
        city("Barcelona", ("ES", "Europe/Madrid"), 1_600_000, "PPLA"),
        city("Madrid", ("ES", "Europe/Madrid"), 3_200_000, "PPLC"),
    ];
    let flags = flags(&["es"]);
    let inputs = Inputs {
        cities,
        countries: vec![country("ES", "Spain", "Madrid")],
        zones: vec![],
        names: names(),
        flags: flags.path(),
    };
    let catalogue = assemble(&inputs).unwrap();
    assert_eq!(catalogue.countries.len(), 1);
    assert_eq!(catalogue.countries[0].zone, "Europe/Madrid");
    assert_eq!(catalogue.countries[0].names, ["Spain", "España", "España"]);
    assert_eq!(
        catalogue.cities.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(),
        ["Madrid", "Barcelona"],
        "the most populous first"
    );
}

#[test]
fn a_country_without_a_capital_city_takes_its_first_zone_and_missing_names_fall_back_to_english() {
    let zones = vec![ZoneRow {
        country: "US".to_owned(),
        latitude: 40.7,
        longitude: -74.0,
        zone: "America/New_York".to_owned(),
    }];
    let flags = flags(&["us"]);
    let inputs = Inputs {
        cities: vec![],
        countries: vec![country("US", "United States", "")],
        zones,
        names: names(),
        flags: flags.path(),
    };
    let catalogue = assemble(&inputs).unwrap();
    assert_eq!(catalogue.countries[0].zone, "America/New_York");
    assert_eq!(catalogue.countries[0].names, ["United States", "United States", "United States"]);
}

#[test]
fn countries_without_a_flag_or_a_zone_are_left_out_with_a_note() {
    let flags = flags(&["aq"]);
    let countries = vec![country("AQ", "Antarctica", ""), country("BV", "Bouvet Island", "")];
    let inputs = Inputs { cities: vec![], countries, zones: vec![], names: names(), flags: flags.path() };
    let catalogue = assemble(&inputs).unwrap();
    assert!(catalogue.countries.is_empty());
    assert_eq!(catalogue.notes, ["AQ Antarctica left out: no time zone", "BV Bouvet Island left out: no flag"]);
}

#[test]
fn a_zones_city_gets_cldrs_names_and_latin_alternate_names_as_aliases() {
    let mut new_york = city("New York City", ("US", "America/New_York"), 8_800_000, "PPL");
    new_york.ascii_name = "New York City".to_owned();
    new_york.alternate_names = ["New York", "Nueva York", "Нью-Йорк", "NYC"].map(str::to_owned).to_vec();
    let flags = flags(&["us"]);
    let zones = vec![ZoneRow {
        country: "US".to_owned(),
        latitude: 40.7,
        longitude: -74.0,
        zone: "America/New_York".to_owned(),
    }];
    let inputs = Inputs {
        cities: vec![new_york],
        countries: vec![country("US", "United States", "")],
        zones,
        names: names(),
        flags: flags.path(),
    };
    let catalogue = assemble(&inputs).unwrap();
    // sorted by their lower-case spelling; the Cyrillic name is not kept
    assert_eq!(catalogue.cities[0].aliases, ["New York", "Nova York", "Nueva York", "NYC"]);
}

#[test]
fn a_name_with_a_tab_or_a_bar_is_refused() {
    let flags = flags(&["es"]);
    let cities = vec![city("Ma|drid", ("ES", "Europe/Madrid"), 3_200_000, "PPLC")];
    let inputs = Inputs {
        cities,
        countries: vec![country("ES", "Spain", "Madrid")],
        zones: vec![],
        names: names(),
        flags: flags.path(),
    };
    assert!(assemble(&inputs).is_err());
}

#[test]
fn the_tables_are_written_with_a_header_and_two_decimals() {
    let flags_in = flags(&["es"]);
    let cities = vec![city("Madrid", ("ES", "Europe/Madrid"), 3_200_000, "PPLC")];
    let inputs = Inputs {
        cities,
        countries: vec![country("ES", "Spain", "Madrid")],
        zones: vec![],
        names: names(),
        flags: flags_in.path(),
    };
    let catalogue = assemble(&inputs).unwrap();
    assert_eq!(
        countries_tsv(&catalogue),
        "code\tzone\tlatitude\tlongitude\ten\tes\tgl\nES\tEurope/Madrid\t40.00\t-3.00\tSpain\tEspaña\tEspaña\n"
    );
    assert_eq!(cities_tsv(&catalogue).lines().nth(1), Some("Madrid\tES\tEurope/Madrid\t40.00\t-3.00\t3200000\t"));
    let out = tempfile::tempdir().unwrap();
    let (data, flags_out) = (out.path().join("data"), out.path().join("flags"));
    std::fs::create_dir_all(&flags_out).unwrap();
    std::fs::write(flags_out.join("old.svg"), "").unwrap();
    write_all(&catalogue, flags_in.path(), &data, &flags_out).unwrap();
    assert!(data.join("countries.tsv").is_file() && data.join("cities.tsv").is_file());
    let copied: Vec<_> = std::fs::read_dir(&flags_out).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(copied, ["es.svg"], "only the kept countries' flags, the old ones removed");
}
