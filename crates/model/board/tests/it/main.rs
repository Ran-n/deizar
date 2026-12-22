/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.242932
+ Revised: 	2026/12/22 20:33:43.242932
*/

//! The board: adding (never twice), removing and moving clocks, saving and reading it back, the first
//! start's set, and the converter following its clock.

use deizar_board::{Added, Board, Computer, Converter, STARTING_COUNTRIES, starting};
use deizar_config::{SavedConverter, SavedPlace};
use deizar_places::{Place, catalogue};
use jiff::civil::date;

fn country(code: &str) -> Place {
    Place::Country(catalogue().country_index(code).unwrap())
}

fn city(name: &str, code: &str) -> Place {
    Place::City(catalogue().cities.iter().position(|city| city.name == name && city.country == code).unwrap())
}

fn board(codes: &[&str]) -> Board {
    Board::new(codes.iter().map(|code| country(code)).collect())
}

fn converter(reference: usize) -> Converter {
    Converter::new(reference, date(2026, 12, 22).at(9, 30, 45, 0))
}

#[test]
fn a_place_is_added_once() {
    let mut board = board(&["ES"]);
    assert_eq!(board.add(country("JP")), Added::At(1));
    assert_eq!(board.add(country("ES")), Added::AlreadyThere(0));
    assert_eq!(board.places().len(), 2);
    assert_eq!(Board::new(vec![country("FR"), country("FR")]).places().len(), 1);
}

#[test]
fn a_city_and_its_country_are_different_clocks() {
    let mut board = board(&["US"]);
    assert_eq!(board.add(city("Los Angeles", "US")), Added::At(1));
}

#[test]
fn removing_and_moving_change_the_order() {
    let mut board = board(&["ES", "JP", "BR", "IN"]);
    assert!(board.move_place(0, 2));
    assert_eq!(board.places(), [country("JP"), country("BR"), country("ES"), country("IN")]);
    assert_eq!(board.remove(1), Some(country("BR")));
    assert_eq!(board.places(), [country("JP"), country("ES"), country("IN")]);
    assert!(!board.move_place(0, 3), "off the board");
    assert_eq!(board.remove(3), None);
}

#[test]
fn the_board_is_saved_and_read_back() {
    let board = Board::new(vec![country("ES"), city("Los Angeles", "US")]);
    let saved = board.to_saved(catalogue());
    let (read, dropped) = Board::from_saved(&saved, None, catalogue());
    assert_eq!(read, board);
    assert!(dropped.is_empty());
}

#[test]
fn saved_places_the_catalogue_has_not_are_dropped_and_listed() {
    let gone = SavedPlace { country: "ZZ".to_owned(), city: None, zone: None };
    let saved = vec![SavedPlace { country: "ES".to_owned(), city: None, zone: None }, gone.clone()];
    let (board, dropped) = Board::from_saved(&saved, None, catalogue());
    assert_eq!(board.places(), [country("ES")]);
    assert_eq!(dropped, [gone]);
}

fn first_start(zone: &str, region: Option<&str>) -> Board {
    let zone = jiff::tz::TimeZone::get(zone).unwrap();
    starting(catalogue(), Computer { zone: &zone, region, now: "2026-12-22T09:00:00Z".parse().unwrap() })
}

#[test]
fn the_first_start_puts_the_computers_own_place_first() {
    let board = first_start("Europe/Madrid", None);
    assert_eq!(board.places()[0], country("ES"));
    assert_eq!(board.places().len(), 1 + STARTING_COUNTRIES.len());
    let board = first_start("America/Los_Angeles", None);
    assert_eq!(board.places()[0], city("Los Angeles", "US"), "no capital keeps that zone: its biggest city");
    let board = first_start("Asia/Tokyo", None);
    assert_eq!(board.places().len(), STARTING_COUNTRIES.len(), "Japan is already among the others");
}

/// Windows reports a computer in Madrid as Europe/Paris ("Romance Standard Time"); its region says Spain.
#[test]
fn the_windows_region_picks_the_country_when_its_clocks_agree() {
    assert_eq!(first_start("Europe/Paris", Some("ES")).places()[0], country("ES"));
    assert_eq!(first_start("Europe/Paris", Some("es")).places()[0], country("ES"), "either case");
    assert_eq!(
        first_start("America/New_York", Some("ES")).places()[0],
        country("US"),
        "a Spaniard in New York: the zone wins"
    );
    assert_eq!(first_start("Europe/Paris", Some("ZZ")).places()[0], country("FR"), "an unknown region");
}

#[test]
fn a_zone_without_a_place_starts_with_the_others_only() {
    let unnamed = jiff::tz::TimeZone::fixed(jiff::tz::offset(3));
    let board =
        starting(catalogue(), Computer { zone: &unnamed, region: None, now: "2026-12-22T09:00:00Z".parse().unwrap() });
    assert_eq!(board.places().len(), STARTING_COUNTRIES.len());
}

#[test]
fn the_converter_drops_the_seconds_and_is_saved_to_the_minute() {
    let converter = converter(1);
    assert_eq!(converter.picked, date(2026, 12, 22).at(9, 30, 0, 0));
    let saved = converter.to_saved();
    assert_eq!(saved, SavedConverter { reference: 1, time: "2026-12-22T09:30".to_owned() });
    assert_eq!(Converter::from_saved(&saved, 2), Some(converter));
}

#[test]
fn a_saved_converter_without_its_clock_or_a_readable_time_stays_closed() {
    assert_eq!(Converter::from_saved(&SavedConverter { reference: 2, time: "2026-12-22T09:30".to_owned() }, 2), None);
    assert_eq!(Converter::from_saved(&SavedConverter { reference: 0, time: "tomorrow".to_owned() }, 2), None);
    let saved = board(&["ES"]).to_saved(catalogue());
    let (board, _) = Board::from_saved(
        &saved,
        Some(&SavedConverter { reference: 5, time: "2026-12-22T09:30".to_owned() }),
        catalogue(),
    );
    assert_eq!(board.converter(), None);
}

#[test]
fn the_converter_can_be_moved_by_minutes_and_days() {
    let later = converter(0).shifted(24 * 60 + 15);
    assert_eq!(later.picked, date(2026, 12, 23).at(9, 45, 0, 0));
    assert_eq!(converter(0).shifted(-10 * 60).picked, date(2026, 12, 21).at(23, 30, 0, 0));
}

#[test]
fn the_converter_follows_its_clock() {
    let mut board = board(&["ES", "JP", "BR", "IN"]);
    assert!(board.open_converter(converter(1)));
    board.move_place(1, 3);
    assert_eq!(board.converter().unwrap().reference, 3, "its own clock moved");
    board.move_place(0, 2);
    assert_eq!(board.converter().unwrap().reference, 3, "a move that doesn't cross it");
    board.move_place(3, 0);
    assert_eq!(board.converter().unwrap().reference, 0);
    board.move_place(2, 0);
    assert_eq!(board.converter().unwrap().reference, 1, "a clock moved in front of it");
    board.remove(0);
    assert_eq!(board.converter().unwrap().reference, 0, "a clock in front of it removed");
    board.remove(0);
    assert_eq!(board.converter(), None, "its own clock removed");
    assert!(!board.open_converter(converter(9)), "no such clock");
}

proptest::proptest! {
    /// Whatever moves and removals happen, the converter still points at the same place, or is closed
    /// because that place went.
    #[test]
    fn the_converter_always_reads_the_same_place(steps in proptest::collection::vec((0usize..6, 0usize..6, proptest::bool::ANY), 0..20)) {
        let mut board = board(&["ES", "JP", "BR", "IN", "US", "AU"]);
        board.open_converter(converter(2));
        let watched = board.places()[2];
        for (from, to, remove) in steps {
            if remove { board.remove(from); } else { board.move_place(from, to); }
            match board.converter() {
                Some(converter) => proptest::prop_assert_eq!(board.places()[converter.reference], watched),
                None => proptest::prop_assert!(!board.places().contains(&watched)),
            }
        }
    }
}
