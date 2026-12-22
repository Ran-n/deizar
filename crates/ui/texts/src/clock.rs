/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:25:42.023351
+ Revised: 	2026/12/22 18:25:42.023351
*/

//! A clock's words: its time in the chosen format, how far it is from the computer's time, whether
//! its date is another day, and the sky over it.

use deizar_clock::{DayShift, Daylight};
use deizar_config::{ClockFormat, Language};
use jiff::ZonedDateTime;

/// The time as the tile shows it: `("14:05", "")`, or `("2:05", "PM")` on a 12-hour clock.
pub fn time(language: Language, at: &ZonedDateTime, format: ClockFormat) -> (String, String) {
    wall_time(language, at.hour(), at.minute(), format)
}

/// `hour` (0–23) and `minute` as a clock in `format` shows them.
pub fn wall_time(language: Language, hour: i8, minute: i8, format: ClockFormat) -> (String, String) {
    match format {
        ClockFormat::H24 => (format!("{hour:02}:{minute:02}"), String::new()),
        ClockFormat::H12 => {
            let twelve = if hour % 12 == 0 { 12 } else { hour % 12 };
            (format!("{twelve}:{minute:02}"), meridiem(language, hour).to_owned())
        }
    }
}

/// The time in one string: `14:05` or `2:05 PM`.
pub fn time_line(language: Language, at: &ZonedDateTime, format: ClockFormat) -> String {
    wall_line(language, at.hour(), at.minute(), format)
}

/// `hour` and `minute` in one string.
pub fn wall_line(language: Language, hour: i8, minute: i8, format: ClockFormat) -> String {
    let (time, suffix) = wall_time(language, hour, minute, format);
    if suffix.is_empty() { time } else { format!("{time} {suffix}") }
}

/// `AM` or `PM` (`a. m.` or `p. m.` in Spanish and Galician) for an `hour` of the day (0–23).
fn meridiem(language: Language, hour: i8) -> &'static str {
    match (language, hour >= 12) {
        (Language::English, false) => "AM",
        (Language::English, true) => "PM",
        (Language::Spanish | Language::Galician, false) => "a. m.",
        (Language::Spanish | Language::Galician, true) => "p. m.",
    }
}

/// How far the clock is from the computer's and whether its date differs: `+5:45`, `−3 · yesterday`,
/// `same time`.
pub fn detail(language: Language, ahead_seconds: i32, day: DayShift) -> String {
    let offset = offset(language, ahead_seconds);
    match day_word(language, day) {
        Some(day) => format!("{offset} · {day}"),
        None => offset,
    }
}

/// `+5:45`, `−3`, `+1`; the same time as the computer's in words. The minus is the real sign (U+2212).
pub fn offset(language: Language, ahead_seconds: i32) -> String {
    if ahead_seconds == 0 {
        return same_time(language).to_owned();
    }
    let sign = if ahead_seconds > 0 { '+' } else { '\u{2212}' };
    let minutes = ahead_seconds.unsigned_abs() / 60;
    let (hours, minutes) = (minutes / 60, minutes % 60);
    if minutes == 0 { format!("{sign}{hours}") } else { format!("{sign}{hours}:{minutes:02}") }
}

fn same_time(language: Language) -> &'static str {
    match language {
        Language::English => "same time",
        Language::Spanish => "misma hora",
        Language::Galician => "mesma hora",
    }
}

fn day_word(language: Language, day: DayShift) -> Option<&'static str> {
    match (language, day) {
        (_, DayShift::Today) => None,
        (Language::English, DayShift::Yesterday) => Some("yesterday"),
        (Language::English, DayShift::Tomorrow) => Some("tomorrow"),
        (Language::Spanish, DayShift::Yesterday) => Some("ayer"),
        (Language::Spanish, DayShift::Tomorrow) => Some("mañana"),
        (Language::Galician, DayShift::Yesterday) => Some("onte"),
        (Language::Galician, DayShift::Tomorrow) => Some("mañá"),
    }
}

/// The sky in words, for screen readers.
pub fn sky(language: Language, daylight: Daylight) -> &'static str {
    match (language, daylight) {
        (Language::English, Daylight::Day) => "daytime",
        (Language::English, Daylight::Twilight) => "dawn or dusk",
        (Language::English, Daylight::Night) => "night",
        (Language::Spanish, Daylight::Day) => "de día",
        (Language::Spanish, Daylight::Twilight) => "amanecer o anochecer",
        (Language::Spanish, Daylight::Night) => "de noche",
        (Language::Galician, Daylight::Day) => "de día",
        (Language::Galician, Daylight::Twilight) => "amencer ou solpor",
        (Language::Galician, Daylight::Night) => "de noite",
    }
}
