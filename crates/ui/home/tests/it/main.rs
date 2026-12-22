/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:50:12.972122
+ Revised: 	2026/12/22 18:36:51.191455
*/

//! The home page wired to a real window on Slint's headless backend, with a fixed clock and a scratch
//! settings file. The tests are grouped by topic: the board, search and add, and the converter.

mod board;
mod converter;
mod search;

use std::sync::Arc;

use deizar_clock::FixedClock;
use deizar_config::{ConfigStore, Language, SavedPlace, Settings};
use deizar_ui_home::{Home, Surroundings, wire};
use deizar_ui_shared::ui::{AppWindow, Board, ClockTile};
use deizar_ui_workspace::SharedSettings;
use slint::{ComponentHandle, Model};

/// 2026-12-22 09:00 UTC: 10:00 in Madrid, a winter morning.
const NOW: &str = "2026-12-22T09:00:00Z";

struct Scene {
    _dir: tempfile::TempDir,
    window: AppWindow,
    settings: SharedSettings,
    home: Home,
    clock: Arc<FixedClock>,
}

fn scene_with(saved: Settings, language: Language) -> Scene {
    i_slint_backend_testing::init_no_event_loop();
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::in_dir(dir.path());
    let settings = SharedSettings::new(store, saved, language);
    let clock = Arc::new(FixedClock::new(NOW.parse().unwrap()));
    let (window, home) = open(&settings, &clock);
    Scene { _dir: dir, window, settings, home, clock }
}

/// A new window wired to these settings and clock, as the app opens again. The test backend is set up
/// once per thread, so a second window is opened here rather than through `scene_with`.
fn open(settings: &SharedSettings, clock: &Arc<FixedClock>) -> (AppWindow, Home) {
    let window = AppWindow::new().unwrap();
    let local = jiff::tz::TimeZone::get("Europe/Madrid").unwrap();
    let surroundings = Surroundings { clock: clock.clone(), local, region: Some("ES".to_owned()) };
    let home = wire(&window, settings, surroundings);
    (window, home)
}

fn scene() -> Scene {
    scene_with(Settings::default(), Language::English)
}

fn saved(places: &[(&str, Option<(&str, &str)>)]) -> Settings {
    let places = places
        .iter()
        .map(|(country, city)| SavedPlace {
            country: (*country).to_owned(),
            city: city.map(|(name, _)| name.to_owned()),
            zone: city.map(|(_, zone)| zone.to_owned()),
        })
        .collect();
    Settings { board_set_up: true, places, ..Settings::default() }
}

fn tiles(window: &AppWindow) -> Vec<ClockTile> {
    window.global::<Board>().get_tiles().iter().collect()
}

fn labels(window: &AppWindow) -> Vec<String> {
    tiles(window).iter().map(|tile| tile.label.to_string()).collect()
}
