/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.097384
+ Revised: 	2026/12/22 20:33:44.097384
*/

//! The catalogue the program carries (every row readable, every country with a flag, a name in each
//! language and a zone the zone database knows), saving and finding places again, folding and search.

use std::collections::BTreeSet;
use std::path::Path;

use deizar_config::{LANGUAGES, Language, SavedPlace};
use deizar_places::{Catalogue, Place, catalogue, fold, search};

fn flags_folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/shared/flags")
}

fn find_city(name: &str, country: &str) -> Place {
    let index = catalogue().cities.iter().position(|city| city.name == name && city.country == country).unwrap();
    Place::City(index)
}

#[test]
fn the_built_in_tables_are_read_whole() {
    let catalogue = catalogue();
    assert!(catalogue.countries.len() >= 240, "{}", catalogue.countries.len());
    assert!(catalogue.cities.len() >= 30_000, "{}", catalogue.cities.len());
}

/// The three-way join: every country has a flag file, a name in every language and a zone jiff's
/// bundled database knows; every city's zone is known too.
#[test]
fn every_country_has_a_flag_names_and_a_known_zone() {
    let catalogue = catalogue();
    for country in &catalogue.countries {
        assert!(
            flags_folder().join(format!("{}.svg", country.code.to_lowercase())).is_file(),
            "no flag for {}",
            country.code
        );
        assert_eq!(country.names.len(), LANGUAGES.len(), "{}", country.code);
        assert!(country.names.iter().all(|name| !name.is_empty()), "{}", country.code);
        assert!(
            jiff::tz::TimeZone::get(&country.zone).is_ok(),
            "{} has an unknown zone {}",
            country.code,
            country.zone
        );
    }
    let zones: BTreeSet<&str> = catalogue.cities.iter().map(|city| city.zone.as_str()).collect();
    for zone in zones {
        assert!(jiff::tz::TimeZone::get(zone).is_ok(), "unknown zone {zone}");
    }
}

#[test]
fn no_flag_is_left_without_its_country() {
    let codes: BTreeSet<String> =
        catalogue().countries.iter().map(|country| format!("{}.svg", country.code.to_lowercase())).collect();
    for entry in std::fs::read_dir(flags_folder()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(codes.contains(&name), "{name} has no country");
    }
}

#[test]
fn every_city_belongs_to_a_known_country_and_sits_on_the_globe() {
    let catalogue = catalogue();
    for city in &catalogue.cities {
        assert!(catalogue.country(&city.country).is_some(), "{} in {}", city.name, city.country);
        assert!((-90.0..=90.0).contains(&city.latitude) && (-180.0..=180.0).contains(&city.longitude), "{}", city.name);
    }
    assert!(
        catalogue.cities.windows(2).all(|pair| pair[0].population >= pair[1].population),
        "the most populous first"
    );
}

#[test]
fn a_country_takes_its_capitals_zone_and_a_name_per_language() {
    let spain = catalogue().country("es").unwrap();
    assert_eq!(spain.zone, "Europe/Madrid");
    assert_eq!(spain.name(Language::English), "Spain");
    assert_eq!(spain.name(Language::Spanish), "España");
    assert_eq!(catalogue().country("US").unwrap().zone, "America/New_York", "Washington's zone");
}

#[test]
fn places_are_saved_by_name_and_found_again() {
    let catalogue = catalogue();
    for place in [Place::Country(catalogue.country_index("JP").unwrap()), find_city("Los Angeles", "US")] {
        let saved = place.to_saved(catalogue).unwrap();
        assert_eq!(Place::from_saved(&saved, catalogue), Some(place), "{saved:?}");
    }
    let saved = find_city("Los Angeles", "US").to_saved(catalogue).unwrap();
    assert_eq!(
        saved,
        SavedPlace {
            country: "US".to_owned(),
            city: Some("Los Angeles".to_owned()),
            zone: Some("America/Los_Angeles".to_owned())
        }
    );
}

#[test]
fn a_saved_place_the_catalogue_has_not_is_none() {
    let catalogue = catalogue();
    let gone = SavedPlace { country: "ZZ".to_owned(), city: None, zone: None };
    assert_eq!(Place::from_saved(&gone, catalogue), None);
    let wrong_zone = SavedPlace {
        country: "US".to_owned(),
        city: Some("Los Angeles".to_owned()),
        zone: Some("Europe/Madrid".to_owned()),
    };
    assert_eq!(Place::from_saved(&wrong_zone, catalogue), None);
    assert_eq!(Place::City(usize::MAX).resolve(catalogue), None);
    assert_eq!(Place::Country(usize::MAX).label(catalogue, Language::English), "");
}

#[test]
fn a_label_is_the_countrys_name_in_the_language_or_the_citys_name() {
    let catalogue = catalogue();
    let germany = Place::Country(catalogue.country_index("DE").unwrap());
    assert_eq!(germany.label(catalogue, Language::Galician), "Alemaña");
    assert_eq!(find_city("Los Angeles", "US").label(catalogue, Language::Spanish), "Los Angeles");
}

#[test]
fn folding_takes_case_accents_and_punctuation_away() {
    assert_eq!(fold("São Paulo"), "sao paulo");
    assert_eq!(fold("  Saint-Étienne "), "saint etienne");
    assert_eq!(fold("Øslo, Łódź"), "oslo lodz");
    assert_eq!(fold("東京"), "東京", "other scripts are kept");
    assert_eq!(fold("--"), "");
}

#[test]
fn countries_come_first_then_cities_by_size() {
    let catalogue = catalogue();
    let hits = search(catalogue, "spa", 5);
    assert_eq!(hits[0].place, Place::Country(catalogue.country_index("ES").unwrap()));
    let hits = search(catalogue, "london", 3);
    assert_eq!(hits[0].place, find_city("London", "GB"), "the bigger London first");
    assert_eq!(hits[1].place, find_city("London", "CA"));
}

#[test]
fn a_place_is_found_by_its_names_in_other_languages() {
    let catalogue = catalogue();
    assert_eq!(search(catalogue, "Alemania", 1)[0].place, Place::Country(catalogue.country_index("DE").unwrap()));
    assert_eq!(search(catalogue, "nueva york", 1)[0].place, find_city("New York City", "US"));
    assert_eq!(search(catalogue, "Londres", 1)[0].place, find_city("London", "GB"));
    assert_eq!(search(catalogue, "sao paulo", 1)[0].place, find_city("São Paulo", "BR"));
}

#[test]
fn a_word_inside_a_name_matches_after_the_start() {
    let hits = search(catalogue(), "york", 10);
    assert!(hits.iter().any(|hit| hit.place == find_city("New York City", "US")));
    assert!(hits.windows(2).all(|pair| pair[0].rank <= pair[1].rank || matches!(pair[0].place, Place::Country(_))));
}

#[test]
fn nothing_typed_or_no_room_finds_nothing() {
    assert!(search(catalogue(), "  ", 10).is_empty());
    assert!(search(catalogue(), "madrid", 0).is_empty());
    assert!(search(catalogue(), "qqqqzzzz", 10).is_empty());
}

#[test]
fn a_damaged_table_is_reported_with_its_line() {
    let header = "code\tzone\tlatitude\tlongitude\ten\tes\tgl\n";
    let error = Catalogue::parse(&format!("{header}ES\tEurope/Madrid\tnorth\t-3.7\tSpain\tEspaña\tEspaña\n"), "h\n")
        .unwrap_err();
    assert!(error.contains("line 2") && error.contains("north"), "{error}");
    assert!(Catalogue::parse(&format!("{header}ES\tEurope/Madrid\t1\t2\tSpain\n"), "h\n").is_err(), "too few names");
    assert!(Catalogue::parse(header, "h\nMadrid\tES\n").is_err(), "too few city columns");
}

proptest::proptest! {
    /// Folding twice changes nothing, and what search finds always matches what was typed.
    #[test]
    fn folding_is_stable_and_every_hit_matches(typed in "[a-zA-Zàé ]{1,6}") {
        proptest::prop_assert_eq!(fold(&fold(&typed)), fold(&typed));
        let key = fold(&typed);
        let word = format!(" {key}");
        for hit in search(catalogue(), &typed, 20) {
            let keys = match hit.place {
                Place::Country(index) => &catalogue().countries[index].keys,
                Place::City(index) => &catalogue().cities[index].keys,
            };
            proptest::prop_assert!(keys.iter().any(|name| name.starts_with(&key) || name.contains(&word)));
        }
    }
}
