/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.294242
+ Revised: 	2026/12/22 20:33:45.294242
*/

//! The Rust-side texts: time formats, offsets, day shifts, dates, notes and errors, in every language.

use deizar_clock::{DayShift, Daylight};
use deizar_config::{ClockFormat, LANGUAGES, Language};
use deizar_error::AppError;
use deizar_ui_texts::{about, app, calendar, clock, converter, errors, native_name, places};
use jiff::civil::date;

#[test]
fn a_24_hour_clock_pads_and_a_12_hour_clock_says_am_or_pm() {
    let en = Language::English;
    assert_eq!(clock::wall_time(en, 9, 5, ClockFormat::H24), ("09:05".to_owned(), String::new()));
    assert_eq!(clock::wall_time(en, 0, 30, ClockFormat::H12), ("12:30".to_owned(), "AM".to_owned()));
    assert_eq!(clock::wall_time(en, 12, 0, ClockFormat::H12), ("12:00".to_owned(), "PM".to_owned()));
    assert_eq!(clock::wall_time(en, 23, 59, ClockFormat::H12), ("11:59".to_owned(), "PM".to_owned()));
    assert_eq!(clock::wall_line(Language::Galician, 14, 5, ClockFormat::H12), "2:05 p. m.");
    assert_eq!(clock::wall_line(Language::Spanish, 14, 5, ClockFormat::H24), "14:05");
}

#[test]
fn offsets_show_hours_and_minutes_with_a_real_minus() {
    let en = Language::English;
    assert_eq!(clock::offset(en, 3600), "+1");
    assert_eq!(clock::offset(en, 5 * 3600 + 45 * 60), "+5:45");
    assert_eq!(clock::offset(en, -(3 * 3600 + 30 * 60)), "\u{2212}3:30");
    assert_eq!(clock::offset(en, 0), "same time");
    assert_eq!(clock::offset(Language::Galician, 0), "mesma hora");
}

#[test]
fn the_detail_adds_the_day_when_it_differs() {
    assert_eq!(clock::detail(Language::English, 8 * 3600, DayShift::Tomorrow), "+8 · tomorrow");
    assert_eq!(clock::detail(Language::Spanish, -6 * 3600, DayShift::Yesterday), "\u{2212}6 · ayer");
    assert_eq!(clock::detail(Language::Galician, 3600, DayShift::Today), "+1");
}

#[test]
fn every_language_names_every_sky_and_itself() {
    for language in LANGUAGES {
        for sky in [Daylight::Day, Daylight::Twilight, Daylight::Night] {
            assert!(!clock::sky(language, sky).is_empty());
        }
        assert!(!native_name(language).is_empty());
    }
    assert_eq!(native_name(Language::Galician), "Galego");
}

#[test]
fn dates_name_the_weekday_and_month_in_the_language() {
    let day = date(2026, 12, 22);
    assert_eq!(calendar::date_line(Language::English, day), "Tue 22 Dec 2026");
    assert_eq!(calendar::date_line(Language::Spanish, day), "mar. 22 dic. 2026");
    assert_eq!(calendar::date_line(Language::Galician, date(2026, 5, 4)), "luns 4 maio 2026");
}

#[test]
fn the_converter_notes_name_the_times_and_the_place() {
    for language in LANGUAGES {
        let skipped = converter::skipped(language, "02:30", "03:30", "Spain");
        assert!(skipped.contains("02:30") && skipped.contains("03:30") && skipped.contains("Spain"), "{skipped}");
        let repeated = converter::repeated(language, "02:30", "Spain");
        assert!(repeated.contains("02:30") && repeated.contains("Spain"), "{repeated}");
        assert!(converter::unreadable_time(language).contains("9:30"));
        assert!(!converter::out_of_range(language).is_empty());
    }
}

#[test]
fn errors_are_sentences_that_name_the_file() {
    let path = std::path::PathBuf::from(r"C:\x\settings.toml");
    let cases = [
        AppError::Io { path: path.clone(), source: std::io::Error::other("denied") },
        AppError::NotFound(path.clone()),
        AppError::AlreadyExists(path.clone()),
        AppError::NewerSettings { path: path.clone(), found: 2 },
    ];
    for language in LANGUAGES {
        for error in &cases {
            assert!(errors::error_message(language, error).contains("settings.toml"), "{language:?} {error:?}");
        }
        assert!(!errors::error_message(language, &AppError::NoConfigDir).is_empty());
        assert!(about::not_opened(language, "https://x.y", "denied").contains("https://x.y"));
        assert!(app::window_failed(language, "no GPU").contains("no GPU"));
    }
}

#[test]
fn search_details_say_what_a_result_is() {
    assert_eq!(places::country_detail(Language::English, "New York"), "Country · New York time");
    assert_eq!(places::country_detail(Language::Galician, "Madrid"), "País · hora de Madrid");
    assert_eq!(places::city_detail("Spain"), "Spain");
}
