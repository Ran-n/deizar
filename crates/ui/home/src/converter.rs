/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.763462
+ Revised: 	2026/12/22 20:33:44.763462
*/

//! The time converter: opened on a clock at the time that clock shows now, its picked time moved by
//! steps or typed, and closed by "Back to now". Each change is saved, so the converter opens again as
//! it was.

use deizar_board::Converter;
use deizar_clock::parse_time;
use deizar_ui_texts::converter as words;

use crate::state::State;
use crate::tiles::zone_of;

/// Opens the converter on the clock at `index` at its time now, or, while it is open, moves it to that
/// clock keeping the instant shown.
pub(crate) fn open(state: &State, index: i32) {
    let Ok(index) = usize::try_from(index) else { return };
    let Some(place) = state.board.borrow().places().get(index).copied() else { return };
    let Some(zone) = zone_of(place) else { return };
    let instant = shown_instant(state).unwrap_or_else(|| state.clock.now());
    let picked = instant.to_zoned_datetime(zone).datetime();
    let opened = state.board.borrow_mut().open_converter(Converter::new(index, picked));
    if opened {
        state.converter_error.borrow_mut().clear();
        state.changed();
    }
}

pub(crate) fn close(state: &State) {
    state.board.borrow_mut().close_converter();
    state.converter_error.borrow_mut().clear();
    state.changed();
}

pub(crate) fn shift(state: &State, minutes: i32) {
    let shifted = state.board.borrow().converter().map(|converter| converter.shifted(i64::from(minutes)));
    if let Some(converter) = shifted {
        state.board.borrow_mut().open_converter(converter);
        state.converter_error.borrow_mut().clear();
        state.changed();
    }
}

/// A typed time on the same date; one that doesn't read is answered on the bar and changes nothing.
pub(crate) fn set_time(state: &State, typed: &str) {
    let Some(converter) = state.board.borrow().converter().copied() else { return };
    let language = state.settings.language();
    let picked =
        parse_time(typed).and_then(|(hour, minute)| converter.picked.with().hour(hour).minute(minute).build().ok());
    match picked {
        Some(picked) => {
            state.board.borrow_mut().open_converter(Converter::new(converter.reference, picked));
            state.converter_error.borrow_mut().clear();
            state.changed();
        }
        None => {
            *state.converter_error.borrow_mut() = words::unreadable_time(language).to_owned();
            state.refresh();
        }
    }
}

/// The instant the board shows while the converter is open.
fn shown_instant(state: &State) -> Option<jiff::Timestamp> {
    let board = state.board.borrow();
    let converter = board.converter()?;
    let zone = zone_of(*board.places().get(converter.reference)?)?;
    deizar_clock::convert(&zone, converter.picked).ok().map(deizar_clock::Conversion::instant)
}
