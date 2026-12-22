/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:02:57.362126
+ Revised: 	2026/12/22 18:02:57.362126
*/

//! The board as the page shows it: one tile per clock at the instant shown (now, or the converter's
//! picked time), and the converter's bar.

use deizar_clock::{Conversion, Daylight, Reading, convert, read};
use deizar_config::{ClockFormat, Language};
use deizar_places::{Place, catalogue};
use deizar_ui_shared::flags::flag;
use deizar_ui_shared::ui::{AppWindow, Board as BoardGlobal, ClockTile, Sky};
use deizar_ui_texts::{calendar, clock, converter as words};
use deizar_ui_workspace::model;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use slint::ComponentHandle;

use crate::state::State;

/// What the board is drawn with, worked out once per redraw.
struct Scene {
    language: Language,
    format: ClockFormat,
    at: Timestamp,
    /// the converter's reference clock, while it is open
    reference: Option<usize>,
}

pub(crate) fn show(state: &State, window: &AppWindow) {
    let language = state.settings.language();
    let format = state.settings.read(|settings| settings.clock);
    let conversion = converted(state);
    let at = conversion.map_or_else(|| state.clock.now(), |(_, conversion)| conversion.instant());
    let reference = state.board.borrow().converter().map(|converter| converter.reference);
    let scene = Scene { language, format, at, reference };
    let tiles: Vec<ClockTile> = state
        .board
        .borrow()
        .places()
        .iter()
        .enumerate()
        .filter_map(|(index, place)| tile(state, &scene, index, *place))
        .collect();
    let global = window.global::<BoardGlobal>();
    global.set_tiles(model(tiles));
    show_converter(state, &global, &scene, conversion);
}

/// The converter's picked time as an instant, with the reference clock's zone; `None` while it is
/// closed or its date is beyond the zone database.
fn converted(state: &State) -> Option<(DateTime, Conversion)> {
    let board = state.board.borrow();
    let converter = board.converter()?;
    let zone = zone_of(*board.places().get(converter.reference)?)?;
    match convert(&zone, converter.picked) {
        Ok(conversion) => Some((converter.picked, conversion)),
        Err(error) => {
            log::warn!("the converter's time {} doesn't convert: {error}", converter.picked);
            None
        }
    }
}

fn tile(state: &State, scene: &Scene, index: usize, place: Place) -> Option<ClockTile> {
    let parts = place.resolve(catalogue())?;
    let zone = TimeZone::get(parts.zone).ok()?;
    let reading = read(&zone, (parts.latitude, parts.longitude), scene.at, &state.local);
    let (time, suffix) = clock::time(scene.language, &reading.time, scene.format);
    Some(ClockTile {
        flag: flag(&parts.country.code),
        time: time.into(),
        suffix: suffix.into(),
        label: place.label(catalogue(), scene.language).into(),
        detail: clock::detail(scene.language, reading.ahead_seconds, reading.day).into(),
        sky: sky(&reading),
        sky_text: clock::sky(scene.language, reading.daylight).into(),
        reference: scene.reference == Some(index),
    })
}

fn sky(reading: &Reading) -> Sky {
    match reading.daylight {
        Daylight::Day => Sky::Day,
        Daylight::Twilight => Sky::Twilight,
        Daylight::Night => Sky::Night,
    }
}

fn show_converter(state: &State, global: &BoardGlobal, scene: &Scene, conversion: Option<(DateTime, Conversion)>) {
    let board = state.board.borrow();
    let open = board.converter().zip(conversion);
    global.set_converting(open.is_some());
    let Some((converter, (picked, conversion))) = open else { return };
    let Some(place) = board.places().get(converter.reference).copied() else { return };
    let label = place.label(catalogue(), scene.language);
    let shown_there = zone_of(place).map(|zone| conversion.instant().to_zoned_datetime(zone));
    let picked_text = clock::wall_line(scene.language, picked.hour(), picked.minute(), scene.format);
    let note = match (conversion, &shown_there) {
        (Conversion::Skipped(_), Some(shown)) => {
            words::skipped(scene.language, &picked_text, &clock::time_line(scene.language, shown, scene.format), &label)
        }
        (Conversion::Repeated(_), _) => words::repeated(scene.language, &picked_text, &label),
        _ => String::new(),
    };
    if let Some(parts) = place.resolve(catalogue()) {
        global.set_converter_flag(flag(&parts.country.code));
    }
    global.set_converter_place(label.into());
    global.set_converter_time(picked_text.into());
    global.set_converter_date(calendar::date_line(scene.language, picked.date()).into());
    global.set_converter_note(note.into());
    global.set_converter_error(state.converter_error.borrow().as_str().into());
}

pub(crate) fn zone_of(place: Place) -> Option<TimeZone> {
    TimeZone::get(place.resolve(catalogue())?.zone).ok()
}
