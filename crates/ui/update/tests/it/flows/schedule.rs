/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 13:52:04.652327
+ Revised: 	2026/12/27 13:52:04.652327
*/

//! When the updater checks by itself: at every start, then an hour after an answer and a quarter of an
//! hour after a check that didn't settle it. Slint's timers run on the mock clock.

use std::time::Duration;

use deizar_config::Settings;

use crate::support::{Options, Rig, Serve, WAIT};

const MINUTE: Duration = Duration::from_secs(60);

fn automatic(serve: Serve, settings: Settings) -> Rig {
    Rig::with(Options { automatic: true, settings, ..Options::serving(serve) })
}

/// Lets `time` pass and any check it starts end; how often GitHub has been asked so far.
fn asked_after(rig: &Rig, time: Duration) -> usize {
    i_slint_backend_testing::mock_elapsed_time(time);
    rig.updater.wait_for_work(WAIT);
    rig.forge.hits("/github")
}

#[test]
fn every_start_checks_two_seconds_in_however_recent_the_last_check_was() {
    // the rig's clock stands at this very second, so the last run checked just now
    let rig = automatic(Serve::Newer, Settings { last_check: Some(1_800_000_000), ..Settings::default() });
    assert_eq!(asked_after(&rig, Duration::from_millis(1_900)), 0, "the window is drawn first");
    assert_eq!(asked_after(&rig, Duration::from_millis(200)), 1);
    assert_eq!(rig.updater.offer_version().map(|version| version.to_string()).as_deref(), Some("1.1.0"));
}

#[test]
fn an_open_app_asks_again_an_hour_after_an_answer() {
    let rig = automatic(Serve::Same, Settings::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 59 * MINUTE), 1);
    assert_eq!(asked_after(&rig, 2 * MINUTE), 2);
}

fn is_asked_about_after_a_quarter_of_an_hour(serve: Serve) {
    let rig = automatic(serve, Settings::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 14 * MINUTE), 1);
    assert_eq!(asked_after(&rig, 2 * MINUTE), 2);
}

#[test]
fn a_failure_is_asked_about_again_after_a_quarter_of_an_hour() {
    is_asked_about_after_a_quarter_of_an_hour(Serve::BothDown);
}

#[test]
fn a_release_still_going_up_is_asked_about_again_after_a_quarter_of_an_hour() {
    is_asked_about_after_a_quarter_of_an_hour(Serve::NoBinary);
}

#[test]
fn a_check_that_fell_due_in_a_sleep_runs_once_on_the_way_back() {
    let rig = automatic(Serve::Same, Settings::default());
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
    assert_eq!(asked_after(&rig, 9 * 60 * MINUTE), 2);
}

#[test]
fn switched_off_nothing_is_asked_and_switched_on_it_asks_at_once() {
    let rig = automatic(Serve::Same, Settings { check_automatically: false, ..Settings::default() });
    assert_eq!(asked_after(&rig, 120 * MINUTE), 0);
    rig.updater.set_automatic(deizar_ui_update::rules::AutoCheck::On);
    assert_eq!(asked_after(&rig, Duration::from_secs(3)), 1);
}
