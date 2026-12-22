/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.292873
+ Revised: 	2026/12/22 20:33:43.292873
*/

//! The time converter's one rule: a date and time picked on one clock is read in that clock's zone as
//! an instant, which every other clock then shows. Twice a year in many zones the picked time is not
//! plain: in the spring gap it never happens (02:30 when clocks jump from 02:00 to 03:00), so the
//! instant is the one the clocks reach once they've jumped (03:30, as clocks moved forward would
//! show it); in the autumn fold it happens twice, so the earlier one is used. Both cases are named,
//! so the screen can say so.

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::{AmbiguousOffset, TimeZone};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conversion {
    Exact(Timestamp),
    /// the picked time falls in a gap and never happens there; `Timestamp` is where the clocks are
    /// once they've moved forward by the gap
    Skipped(Timestamp),
    /// the picked time happens twice there; `Timestamp` is the first time
    Repeated(Timestamp),
}

impl Conversion {
    pub fn instant(self) -> Timestamp {
        match self {
            Self::Exact(at) | Self::Skipped(at) | Self::Repeated(at) => at,
        }
    }
}

/// `picked` read on a clock in `zone`; an error only for a date beyond what the zone database covers.
pub fn convert(zone: &TimeZone, picked: DateTime) -> Result<Conversion, jiff::Error> {
    let ambiguous = zone.to_ambiguous_timestamp(picked);
    match ambiguous.offset() {
        AmbiguousOffset::Unambiguous { .. } => ambiguous.compatible().map(Conversion::Exact),
        AmbiguousOffset::Gap { .. } => ambiguous.compatible().map(Conversion::Skipped),
        AmbiguousOffset::Fold { .. } => ambiguous.earlier().map(Conversion::Repeated),
    }
}
