/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.836397
+ Revised: 	2026/12/27 13:52:05.920422
*/

//! When the next automatic check is due. Every start checks, however recent the last one was, so a new
//! version is said as soon as the app opens; the times below count only from this run's own checks.

use std::time::Duration;

/// The check at the start waits this long, so the window is drawn before it.
pub const FIRST_CHECK_DELAY: Duration = Duration::from_secs(2);
/// After an answer, while the app stays open.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);
/// After a check that failed, or found a release that is still going up.
pub const RETRY_INTERVAL: Duration = Duration::from_secs(15 * 60);

/// How this run's last check ended, and when, in seconds since the epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    /// With an answer.
    Answered(i64),
    /// Without one that settles it: every source failed, or the release has no file for this system yet.
    Unsettled(i64),
}

/// Seconds since the epoch when the next automatic check is due, in a run that began at `started`.
/// A check in the future (the clock was set back) waits at most one interval from `now`.
pub fn next_check_at(started: i64, last: Option<Checked>, now: i64) -> i64 {
    let (from, wait) = match last {
        None => (started, FIRST_CHECK_DELAY),
        Some(Checked::Answered(at)) => (at, CHECK_INTERVAL),
        Some(Checked::Unsettled(at)) => (at, RETRY_INTERVAL),
    };
    let wait = i64::try_from(wait.as_secs()).unwrap_or(i64::MAX);
    from.min(now).saturating_add(wait)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000_000;
    const HOUR: i64 = 60 * 60;

    #[test]
    fn every_start_checks_two_seconds_in() {
        assert_eq!(next_check_at(NOW, None, NOW), NOW + 2);
    }

    #[test]
    fn an_open_app_looks_again_an_hour_after_an_answer() {
        assert_eq!(next_check_at(NOW - 9, Some(Checked::Answered(NOW)), NOW), NOW + HOUR);
    }

    #[test]
    fn an_unsettled_check_is_made_again_after_a_quarter_of_an_hour() {
        assert_eq!(next_check_at(NOW - 9, Some(Checked::Unsettled(NOW)), NOW), NOW + HOUR / 4);
    }

    #[test]
    fn a_check_already_due_is_in_the_past() {
        assert_eq!(next_check_at(NOW - 9 * HOUR, Some(Checked::Answered(NOW - 8 * HOUR)), NOW), NOW - 7 * HOUR);
    }

    #[test]
    fn a_clock_set_back_costs_at_most_one_wait() {
        assert_eq!(next_check_at(NOW + 9 * HOUR, None, NOW), NOW + 2);
        assert_eq!(next_check_at(NOW, Some(Checked::Answered(NOW + 9 * HOUR)), NOW), NOW + HOUR);
    }
}
