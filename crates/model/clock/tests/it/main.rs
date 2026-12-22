/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:02:55.263875
+ Revised: 	2026/12/22 18:02:55.263875
*/

//! The sun's height against known sunrises, polar night and midnight sun; readings across odd offsets
//! and the date line; the converter in the spring gap and the autumn fold; the minute timer.

use jiff::Timestamp;
use jiff::civil::date;
use jiff::tz::TimeZone;

use deizar_clock::{
    Clock, Conversion, DayShift, Daylight, FixedClock, convert, daylight, parse_time, read, solar_elevation,
    until_next_minute,
};

const MADRID: (f64, f64) = (40.42, -3.70);
const TROMSO: (f64, f64) = (69.65, 18.96);

fn utc(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap()
}

#[test]
fn the_sun_is_high_at_noon_in_june_and_down_at_midnight_in_december() {
    let elevation = solar_elevation(utc("2026-06-21T12:15:00Z"), MADRID.0, MADRID.1);
    assert!((elevation - 73.0).abs() < 1.0, "{elevation}");
    assert_eq!(daylight(utc("2026-12-22T00:00:00Z"), MADRID.0, MADRID.1), Daylight::Night);
}

/// Madrid's sunrise on 2026-12-22 is at about 08:37 CET (07:37 UTC).
#[test]
fn around_sunrise_the_sky_goes_from_night_to_twilight_to_day() {
    assert_eq!(daylight(utc("2026-12-22T06:40:00Z"), MADRID.0, MADRID.1), Daylight::Night);
    assert_eq!(daylight(utc("2026-12-22T07:20:00Z"), MADRID.0, MADRID.1), Daylight::Twilight);
    assert_eq!(daylight(utc("2026-12-22T08:00:00Z"), MADRID.0, MADRID.1), Daylight::Day);
    let at_sunrise = solar_elevation(utc("2026-12-22T07:37:00Z"), MADRID.0, MADRID.1);
    assert!((at_sunrise + 0.833).abs() < 0.5, "{at_sunrise}");
}

#[test]
fn polar_night_noon_is_twilight_and_midnight_sun_is_day() {
    assert_eq!(daylight(utc("2026-12-22T11:00:00Z"), TROMSO.0, TROMSO.1), Daylight::Twilight);
    assert_eq!(daylight(utc("2026-06-21T23:00:00Z"), TROMSO.0, TROMSO.1), Daylight::Day);
}

#[test]
fn a_reading_gives_the_local_time_and_how_far_ahead_it_is() {
    let at = utc("2026-12-22T09:00:00Z");
    let kathmandu = read(&zone("Asia/Kathmandu"), (27.7, 85.32), at, &zone("Europe/Madrid"));
    assert_eq!((kathmandu.time.hour(), kathmandu.time.minute()), (14, 45));
    assert_eq!(kathmandu.ahead_seconds, 4 * 3600 + 45 * 60, "+5:45 against +1:00");
    assert_eq!(kathmandu.day, DayShift::Today);
    let st_johns = read(&zone("America/St_Johns"), (47.56, -52.71), at, &zone("Europe/Madrid"));
    assert_eq!(st_johns.ahead_seconds, -(4 * 3600 + 30 * 60), "-3:30 against +1:00");
}

#[test]
fn across_the_date_line_the_day_is_tomorrow_or_yesterday() {
    let at = utc("2026-12-22T20:00:00Z");
    let (kiritimati, honolulu) = (zone("Pacific/Kiritimati"), zone("Pacific/Honolulu"));
    assert_eq!(read(&kiritimati, (1.87, -157.4), at, &honolulu).day, DayShift::Tomorrow);
    assert_eq!(read(&honolulu, (21.3, -157.86), at, &kiritimati).day, DayShift::Yesterday);
    assert_eq!(read(&kiritimati, (1.87, -157.4), at, &honolulu).ahead_seconds, 24 * 3600);
}

#[test]
fn a_plain_time_converts_to_its_instant() {
    let picked = date(2026, 12, 22).at(9, 30, 0, 0);
    assert_eq!(convert(&zone("Europe/Madrid"), picked).unwrap(), Conversion::Exact(utc("2026-12-22T08:30:00Z")));
}

/// 2026-03-29: Madrid's clocks jump from 02:00 to 03:00, so 02:30 never happens.
#[test]
fn a_time_in_the_spring_gap_is_skipped_to_where_the_clocks_are() {
    let picked = date(2026, 3, 29).at(2, 30, 0, 0);
    let conversion = convert(&zone("Europe/Madrid"), picked).unwrap();
    assert_eq!(conversion, Conversion::Skipped(utc("2026-03-29T01:30:00Z")));
    let shown = conversion.instant().to_zoned_datetime(zone("Europe/Madrid"));
    assert_eq!((shown.hour(), shown.minute()), (3, 30));
}

/// 2026-10-25: Madrid's clocks go back from 03:00 to 02:00, so 02:30 happens twice.
#[test]
fn a_time_in_the_autumn_fold_is_the_first_of_the_two() {
    let picked = date(2026, 10, 25).at(2, 30, 0, 0);
    assert_eq!(convert(&zone("Europe/Madrid"), picked).unwrap(), Conversion::Repeated(utc("2026-10-25T00:30:00Z")));
}

#[test]
fn a_fixed_clock_moves_only_when_told() {
    let clock = FixedClock::new(utc("2026-12-22T09:00:00Z"));
    assert_eq!(clock.now(), utc("2026-12-22T09:00:00Z"));
    clock.set(utc("2026-12-22T09:01:00Z"));
    assert_eq!(clock.now(), utc("2026-12-22T09:01:00Z"));
}

#[test]
fn the_timer_waits_for_the_next_whole_minute() {
    assert_eq!(until_next_minute(utc("2026-12-22T09:00:59.250Z")).as_millis(), 750);
    assert_eq!(until_next_minute(utc("2026-12-22T09:00:00Z")).as_millis(), 60_000);
    assert_eq!(until_next_minute(utc("1969-12-31T23:59:30Z")).as_millis(), 30_000, "before 1970 too");
}

#[test]
fn typed_times_are_read_in_every_usual_shape() {
    for (typed, expected) in [
        ("9:30", (9, 30)),
        ("09.30", (9, 30)),
        ("21:05", (21, 5)),
        ("930", (9, 30)),
        ("2130", (21, 30)),
        ("9", (9, 0)),
        ("9h30", (9, 30)),
        ("9:", (9, 0)),
        ("9:30 pm", (21, 30)),
        ("9:30PM", (21, 30)),
        ("9:30 p. m.", (21, 30)),
        ("12 am", (0, 0)),
        ("12 pm", (12, 0)),
        (" 7:05 a.m. ", (7, 5)),
        ("0:00", (0, 0)),
    ] {
        assert_eq!(parse_time(typed), Some(expected), "{typed:?}");
    }
}

#[test]
fn what_isnt_a_time_is_refused() {
    for typed in ["", "noon", "24:00", "9:60", "13 pm", "0 am", "9:3", "12345", "9:30:15", "-1", "9::30"] {
        assert_eq!(parse_time(typed), None, "{typed:?}");
    }
}

proptest::proptest! {
    /// Every time written as HH:MM reads back as itself.
    #[test]
    fn any_written_time_reads_back(hour in 0i8..24, minute in 0i8..60) {
        proptest::prop_assert_eq!(parse_time(&format!("{hour:02}:{minute:02}")), Some((hour, minute)));
    }
}

proptest::proptest! {
    /// The sun's height is always a height, and a time picked anywhere comes back when shown on the
    /// same clock, unless it fell in a gap.
    #[test]
    fn elevation_is_bounded_and_conversions_round_trip(
        seconds in 0i64..4_000_000_000,
        latitude in -90.0f64..90.0,
        longitude in -180.0f64..180.0,
        zone_index in 0usize..4,
    ) {
        let at = Timestamp::from_second(seconds).unwrap();
        let elevation = solar_elevation(at, latitude, longitude);
        proptest::prop_assert!((-90.0..=90.0).contains(&elevation));
        let zone = zone(["Europe/Madrid", "America/New_York", "Asia/Kathmandu", "Australia/Lord_Howe"][zone_index]);
        let picked = at.to_zoned_datetime(zone.clone()).datetime();
        match convert(&zone, picked).unwrap() {
            Conversion::Exact(instant) | Conversion::Repeated(instant) => {
                proptest::prop_assert_eq!(instant.to_zoned_datetime(zone).datetime(), picked);
            }
            Conversion::Skipped(_) => proptest::prop_assert!(false, "a time read off a clock is never in a gap"),
        }
    }
}
