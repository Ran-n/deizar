/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:02:54.909859
+ Revised: 	2026/12/22 18:02:54.909859
*/

//! What one clock shows at an instant, next to the computer's own time.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::{Daylight, daylight};

/// The place's date against the computer's: a clock across the date line can be a day apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayShift {
    Yesterday,
    Today,
    Tomorrow,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub time: ZonedDateTime,
    /// how far the place's clock is ahead of the computer's (negative behind), in seconds
    pub ahead_seconds: i32,
    pub day: DayShift,
    pub daylight: Daylight,
}

/// The clock of a place in `zone` at `position` (latitude, longitude), at `at`, against a computer in `local`.
pub fn read(zone: &TimeZone, position: (f64, f64), at: Timestamp, local: &TimeZone) -> Reading {
    let time = at.to_zoned_datetime(zone.clone());
    let here = at.to_zoned_datetime(local.clone());
    let ahead_seconds = time.offset().seconds() - here.offset().seconds();
    Reading {
        day: shift(time.date(), here.date()),
        daylight: daylight(at, position.0, position.1),
        ahead_seconds,
        time,
    }
}

fn shift(there: Date, here: Date) -> DayShift {
    match there.cmp(&here) {
        std::cmp::Ordering::Less => DayShift::Yesterday,
        std::cmp::Ordering::Equal => DayShift::Today,
        std::cmp::Ordering::Greater => DayShift::Tomorrow,
    }
}
