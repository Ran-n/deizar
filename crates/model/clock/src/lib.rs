/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.337707
+ Revised: 	2026/12/22 20:33:43.337707
*/

//! The time at a place: `reading` gives what one clock shows at an instant (its time, how far it is
//! from the computer's, whether its date is another day, and whether the sun is up there, from `sun`);
//! `convert` reads a time picked on one clock as an instant, saying when that time doesn't exist or
//! happens twice there; `source` is where "now" comes from, so tests can fix it; `typed` reads a time someone typed.

pub mod convert;
pub mod reading;
pub mod source;
pub mod sun;
pub mod typed;

pub use convert::{Conversion, convert};
pub use reading::{DayShift, Reading, read};
pub use source::{Clock, FixedClock, SystemClock, until_next_minute};
pub use sun::{Daylight, daylight, solar_elevation};
pub use typed::parse_time;
