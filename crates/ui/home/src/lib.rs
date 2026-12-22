/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.803705
+ Revised: 	2026/12/22 20:33:44.803705
*/

//! The home page wired to the board: `wire` reads the saved board (or makes the first start's), shows
//! a clock per place and keeps them right with a timer that fires on each new minute; `search` answers
//! the search field, `converter` the time converter, `tiles` turns the board into what the page shows.
//! Every change to the board is saved at once.

mod converter;
mod search;
mod state;
mod tiles;

use std::rc::Rc;
use std::sync::Arc;

use deizar_clock::Clock;
use deizar_ui_shared::ui::{AppWindow, Board as BoardGlobal};
use deizar_ui_workspace::SharedSettings;
use jiff::tz::TimeZone;
use slint::ComponentHandle;

use state::State;

/// The home page's wiring; dropping it stops its timer.
#[derive(Clone)]
pub struct Home {
    state: Rc<State>,
}

impl Home {
    /// Redraws every clock and the converter's bar, after a change of language, clock format or look.
    pub fn refresh(&self) {
        self.state.refresh();
    }

    /// Stops the minute timer; part of every quit.
    pub fn stop(&self) {
        self.state.timer.stop();
    }

    /// The clocks' places, in order, as saved (for the tests and the test driver).
    pub fn saved_places(&self) -> Vec<deizar_config::SavedPlace> {
        self.state.board.borrow().to_saved(deizar_places::catalogue())
    }
}

/// What the home page needs to know about the computer.
pub struct Surroundings {
    /// where "now" comes from
    pub clock: Arc<dyn Clock>,
    /// the computer's time zone
    pub local: TimeZone,
    /// Windows' region (`ES`), which picks the first start's own country
    pub region: Option<String>,
}

/// Wires the home page: the board from `settings` (the first start's when there is none yet).
pub fn wire(window: &AppWindow, settings: &SharedSettings, surroundings: Surroundings) -> Home {
    let state = Rc::new(State::new(window, settings, surroundings));
    connect(window, &state);
    state.refresh();
    state.schedule_tick();
    Home { state }
}

fn connect(window: &AppWindow, state: &Rc<State>) {
    let board = window.global::<BoardGlobal>();
    let on = |action: fn(&State, i32)| {
        let weak = Rc::downgrade(state);
        move |value: i32| {
            if let Some(state) = weak.upgrade() {
                action(&state, value);
            }
        }
    };
    board.on_add(on(search::add));
    board.on_remove(on(State::remove));
    board.on_convert_from(on(converter::open));
    board.on_shift(on(converter::shift));
    let weak = Rc::downgrade(state);
    board.on_move(move |from, to| {
        if let Some(state) = weak.upgrade() {
            state.move_place(from, to);
        }
    });
    let weak = Rc::downgrade(state);
    board.on_search(move |typed| {
        if let Some(state) = weak.upgrade() {
            search::search(&state, &typed);
        }
    });
    let weak = Rc::downgrade(state);
    board.on_close_converter(move || {
        if let Some(state) = weak.upgrade() {
            converter::close(&state);
        }
    });
    let weak = Rc::downgrade(state);
    board.on_set_time(move |typed| {
        if let Some(state) = weak.upgrade() {
            converter::set_time(&state, &typed);
        }
    });
}
