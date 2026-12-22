/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.434565
+ Revised: 	2026/12/22 20:33:43.434565
*/

//! Whether the sun is up at a place: its height above the horizon from the low-precision solar
//! position of the Astronomical Almanac (about 0.01° between 1950 and 2050, far better than a clock
//! needs). Day starts at -0.833°, where the sun's upper edge shows through the air; civil twilight
//! reaches down to -6°.

use jiff::Timestamp;

/// What the sky is like at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Daylight {
    Day,
    /// civil twilight: the sun just below the horizon, dawn or dusk
    Twilight,
    Night,
}

/// The height where sunrise and sunset happen, in degrees.
pub const SUNRISE_ELEVATION: f64 = -0.833;
/// The lowest height of civil twilight, in degrees.
pub const TWILIGHT_ELEVATION: f64 = -6.0;

pub fn daylight(at: Timestamp, latitude: f64, longitude: f64) -> Daylight {
    let elevation = solar_elevation(at, latitude, longitude);
    if elevation >= SUNRISE_ELEVATION {
        Daylight::Day
    } else if elevation >= TWILIGHT_ELEVATION {
        Daylight::Twilight
    } else {
        Daylight::Night
    }
}

/// The sun's height above the horizon at a place, in degrees (negative below it). Latitude north and
/// longitude east are positive.
pub fn solar_elevation(at: Timestamp, latitude: f64, longitude: f64) -> f64 {
    // days since 2000-01-01 12:00 UTC (J2000.0)
    let days = at.as_millisecond() as f64 / 86_400_000.0 - 10_957.5;
    let mean_anomaly = (357.529 + 0.985_600_28 * days).to_radians();
    let mean_longitude = 280.459 + 0.985_647_36 * days;
    let ecliptic_longitude =
        (mean_longitude + 1.915 * mean_anomaly.sin() + 0.020 * (2.0 * mean_anomaly).sin()).to_radians();
    let obliquity = (23.439 - 0.000_000_36 * days).to_radians();
    let right_ascension = (obliquity.cos() * ecliptic_longitude.sin()).atan2(ecliptic_longitude.cos());
    let declination = (obliquity.sin() * ecliptic_longitude.sin()).asin();
    let sidereal_degrees = 280.460_618_37 + 360.985_647_366_29 * days + longitude;
    let hour_angle = sidereal_degrees.to_radians() - right_ascension;
    let latitude = latitude.to_radians();
    let sine = latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos();
    sine.clamp(-1.0, 1.0).asin().to_degrees()
}
