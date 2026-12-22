/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.961496
+ Revised: 	2026/12/22 18:55:02.450214
*/

//! The settings file: what it keeps, its format (a checked-in golden file), damaged and newer files,
//! the folder it lives in, and the interface languages it names.

use std::fs;
use std::path::Path;

use deizar_config::{
    CONFIG_FILE_NAME, ClockFormat, ConfigStore, FORMAT, LANGUAGES, Language, SavedConverter, SavedPlace, Settings,
    ThemeChoice, WindowPlace, local_dir_in, log_dir_in, region_from_locale,
};
use deizar_error::AppError;

const GOLDEN: &str = include_str!("../golden/settings-v1.toml");

/// Settings with every field set, the golden file's content.
fn sample() -> Settings {
    Settings {
        language: Some(Language::Galician),
        theme: Some(ThemeChoice::Dark),
        clock: ClockFormat::H12,
        check_automatically: false,
        last_check: Some(1_766_400_000),
        skipped_version: Some("0.2.0".to_owned()),
        last_run_version: Some("0.1.0".to_owned()),
        update_failed: None,
        board_set_up: true,
        converter: Some(SavedConverter { reference: 1, time: "2026-12-22T09:30".to_owned() }),
        window: Some(WindowPlace { x: 10, y: 20, width: 900, height: 600, maximized: false }),
        places: vec![
            SavedPlace { country: "ES".to_owned(), city: None, zone: None },
            SavedPlace {
                country: "US".to_owned(),
                city: Some("Los Angeles".to_owned()),
                zone: Some("America/Los_Angeles".to_owned()),
            },
        ],
        ..Settings::default()
    }
}

fn store() -> (tempfile::TempDir, ConfigStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::in_dir(dir.path());
    (dir, store)
}

#[test]
fn load_returns_none_on_first_run() {
    let (_dir, store) = store();
    assert_eq!(store.load().unwrap(), None);
}

#[test]
fn save_then_load_round_trips() {
    let (_dir, store) = store();
    store.save(&sample()).unwrap();
    assert_eq!(store.load().unwrap(), Some(sample()));
}

#[test]
fn save_leaves_no_temporary_file() {
    let (dir, store) = store();
    store.save(&sample()).unwrap();
    let names: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, [CONFIG_FILE_NAME]);
}

/// The file outlives every version: what this one writes must stay what the golden file holds, and
/// the golden file must keep loading into the same fields.
#[test]
fn the_written_format_is_the_golden_one() {
    let (_dir, store) = store();
    store.save(&sample()).unwrap();
    assert_eq!(fs::read_to_string(store.path()).unwrap().replace("\r\n", "\n"), GOLDEN.replace("\r\n", "\n"));
}

#[test]
fn the_golden_file_loads() {
    let (_dir, store) = store();
    fs::write(store.path(), GOLDEN).unwrap();
    assert_eq!(store.load().unwrap(), Some(sample()));
}

#[test]
fn an_empty_file_reads_as_the_defaults() {
    let (_dir, store) = store();
    fs::write(store.path(), "").unwrap();
    let settings = store.load().unwrap().unwrap();
    assert_eq!(settings, Settings::default());
    assert!(settings.check_automatically, "updates are checked unless turned off");
    assert_eq!(settings.clock, ClockFormat::H24);
}

#[test]
fn a_file_from_a_newer_layout_is_refused() {
    let (_dir, store) = store();
    fs::write(store.path(), format!("format = {}\n", FORMAT + 1)).unwrap();
    assert!(matches!(store.load(), Err(AppError::NewerSettings { found, .. }) if found == FORMAT + 1));
}

#[test]
fn a_refused_file_is_kept_aside_before_it_is_replaced() {
    let (dir, store) = store();
    fs::write(store.path(), "this is = = not toml").unwrap();
    assert!(matches!(store.load(), Err(AppError::ConfigParse { .. })));
    store.save(&Settings::default()).unwrap();
    let kept = fs::read_to_string(dir.path().join(format!("{CONFIG_FILE_NAME}.bad"))).unwrap();
    assert_eq!(kept, "this is = = not toml");
}

#[test]
fn a_settings_file_that_cannot_be_read_is_reported() {
    let (_dir, store) = store();
    fs::create_dir(store.path()).unwrap();
    assert!(matches!(store.load(), Err(AppError::Io { .. })), "a folder where the file should be");
}

#[test]
fn settings_that_cannot_be_written_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let in_the_way = dir.path().join("settings");
    fs::write(&in_the_way, b"a file where the folder should be").unwrap();
    let result = ConfigStore::in_dir(&in_the_way).save(&sample());
    assert!(matches!(result, Err(AppError::Io { .. })), "{result:?}");
}

#[test]
fn a_skipped_version_that_is_not_a_version_reads_as_none() {
    let (_dir, store) = store();
    fs::write(store.path(), "skipped_version = \"soon\"\n").unwrap();
    assert_eq!(store.load().unwrap().unwrap().skipped_version, None);
    fs::write(store.path(), format!("skipped_version = \"1.0.0-{}\"\n", "x".repeat(70))).unwrap();
    assert_eq!(store.load().unwrap().unwrap().skipped_version, None, "longer than the limit");
}

#[test]
fn an_unknown_language_code_is_reported() {
    let (_dir, store) = store();
    fs::write(store.path(), "language = \"xx\"\n").unwrap();
    assert!(matches!(store.load(), Err(AppError::ConfigParse { .. })));
}

#[test]
fn an_override_folder_wins_over_the_system_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::location(Some(dir.path().to_path_buf()), Some(r"C:\elsewhere".into())).unwrap();
    assert_eq!(store.path(), dir.path().join(CONFIG_FILE_NAME));
}

#[test]
fn without_an_override_the_publishers_folder_inside_the_system_one_is_used() {
    let store = ConfigStore::location(None, Some(r"C:\Users\me\AppData\Roaming".into())).unwrap();
    assert_eq!(store.path(), Path::new(r"C:\Users\me\AppData\Roaming\Breren\deizar\settings.toml"));
}

#[test]
fn the_log_goes_to_the_local_folder_or_beside_an_override() {
    assert_eq!(
        log_dir_in(None, Some(r"C:\Users\me\AppData\Local".into())).unwrap(),
        Path::new(r"C:\Users\me\AppData\Local\Breren\deizar\logs")
    );
    assert_eq!(
        log_dir_in(Some(r"D:\scratch".into()), Some(r"C:\elsewhere".into())).unwrap(),
        Path::new(r"D:\scratch\logs")
    );
    assert_eq!(log_dir_in(None, None), None);
}

/// Update downloads go here: the computer's own app data, or the scratch folder of a test run.
#[test]
fn local_folder_is_this_computers_app_data_or_the_override() {
    assert_eq!(
        local_dir_in(None, Some(r"C:\Users\me\AppData\Local".into())).unwrap(),
        Path::new(r"C:\Users\me\AppData\Local\Breren\deizar")
    );
    assert_eq!(
        local_dir_in(Some(r"D:\scratch".into()), Some(r"C:\elsewhere".into())).unwrap(),
        Path::new(r"D:\scratch")
    );
    assert_eq!(local_dir_in(None, None), None);
}

#[test]
fn no_settings_folder_at_all_is_reported() {
    assert!(matches!(ConfigStore::location(None, None), Err(AppError::NoConfigDir)));
}

#[test]
fn every_language_code_round_trips_and_matches_its_serde_name() {
    for language in LANGUAGES {
        assert_eq!(Language::from_code(language.code()), Some(language));
        let written = toml::to_string(&Settings { language: Some(language), ..Settings::default() }).unwrap();
        assert!(written.contains(&format!("language = \"{}\"", language.code())), "{written}");
        assert_eq!(LANGUAGES[language.index()], language);
    }
}

#[test]
fn the_windows_language_picks_the_interface_language() {
    assert_eq!(Language::from_locale(Some("gl-ES")), Language::Galician);
    assert_eq!(Language::from_locale(Some("es_MX")), Language::Spanish);
    assert_eq!(Language::from_locale(Some("EN-us")), Language::English);
    assert_eq!(Language::from_locale(Some("fr-FR")), Language::English, "a language the app hasn't");
    assert_eq!(Language::from_locale(None), Language::English);
}

#[test]
fn the_region_is_read_from_the_locale() {
    assert_eq!(region_from_locale(Some("gl-ES")).as_deref(), Some("ES"));
    assert_eq!(region_from_locale(Some("es_mx")).as_deref(), Some("MX"));
    assert_eq!(region_from_locale(Some("zh-Hans-CN")).as_deref(), Some("CN"), "a script part before it");
    assert_eq!(region_from_locale(Some("en")), None);
    assert_eq!(region_from_locale(None), None);
}

proptest::proptest! {
    /// Any settings written are read back the same.
    #[test]
    fn any_settings_round_trip(
        language in proptest::option::of(proptest::sample::select(LANGUAGES.to_vec())),
        dark in proptest::option::of(proptest::bool::ANY),
        twelve in proptest::bool::ANY,
        last_check in proptest::option::of(0i64..4_000_000_000),
        cities in proptest::collection::vec("[A-Za-zÀ-ÿ' -]{1,30}", 0..6),
    ) {
        let (_dir, store) = store();
        let places = cities.into_iter().map(|city| SavedPlace { country: "FR".to_owned(), city: Some(city), zone: Some("Europe/Paris".to_owned()) }).collect();
        let theme = dark.map(|dark| if dark { ThemeChoice::Dark } else { ThemeChoice::Light });
        let clock = if twelve { ClockFormat::H12 } else { ClockFormat::H24 };
        let settings = Settings { language, theme, clock, last_check, places, ..Settings::default() };
        store.save(&settings).unwrap();
        proptest::prop_assert_eq!(store.load().unwrap(), Some(settings));
    }
}
