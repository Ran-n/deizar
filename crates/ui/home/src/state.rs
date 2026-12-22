/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.882481
+ Revised: 	2026/12/22 20:33:44.882481
*/

//! What the home page keeps between events: the board, the last search's places, the timer, and what
//! it needs to draw (the settings, the clock, the computer's zone).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use deizar_board::{Board, Computer, starting};
use deizar_clock::{Clock, until_next_minute};
use deizar_places::{Place, catalogue};
use deizar_ui_shared::ui::AppWindow;
use deizar_ui_texts::errors::error_message;
use deizar_ui_workspace::{SharedSettings, message};
use jiff::tz::TimeZone;
use slint::{ComponentHandle, Timer, TimerMode, Weak};

use crate::{Surroundings, tiles};

pub(crate) struct State {
    pub window: Weak<AppWindow>,
    pub board: RefCell<Board>,
    pub settings: SharedSettings,
    pub clock: Arc<dyn Clock>,
    pub local: TimeZone,
    /// the places the search last listed, in the order shown
    pub results: RefCell<Vec<Place>>,
    pub timer: Timer,
    /// why the last time typed in the converter was refused; cleared by the next change
    pub converter_error: RefCell<String>,
}

impl State {
    pub fn new(window: &AppWindow, settings: &SharedSettings, surroundings: Surroundings) -> Self {
        let Surroundings { clock, local, region } = surroundings;
        let computer = Computer { zone: &local, region: region.as_deref(), now: clock.now() };
        let board = saved_board(settings, computer);
        let state = Self {
            window: window.as_weak(),
            board: RefCell::new(board),
            settings: settings.clone(),
            clock,
            local,
            results: RefCell::new(Vec::new()),
            timer: Timer::default(),
            converter_error: RefCell::new(String::new()),
        };
        if !settings.read(|settings| settings.board_set_up) {
            state.save();
        }
        state
    }

    /// Draws the board as it is now.
    pub fn refresh(&self) {
        if let Some(window) = self.window.upgrade() {
            tiles::show(self, &window);
        }
    }

    /// Redraws on the next whole minute, then every minute after.
    pub fn schedule_tick(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.timer.start(TimerMode::SingleShot, until_next_minute(self.clock.now()), move || {
            if let Some(state) = weak.upgrade() {
                state.refresh();
                state.schedule_tick();
            }
        });
    }

    /// Writes the board and the converter to the settings file; a failure is shown.
    pub fn save(&self) {
        let board = self.board.borrow();
        let places = board.to_saved(catalogue());
        let converter = board.converter().map(|converter| converter.to_saved());
        let saved = self.settings.change(|settings| {
            settings.places = places;
            settings.converter = converter;
            settings.board_set_up = true;
        });
        if let (Err(error), Some(window)) = (saved, self.window.upgrade()) {
            message::show_error(&window, &error_message(self.settings.language(), &error));
        }
    }

    pub fn remove(&self, index: i32) {
        let removed = usize::try_from(index).ok().and_then(|index| self.board.borrow_mut().remove(index));
        if removed.is_some() {
            self.changed();
        }
    }

    pub fn move_place(&self, from: i32, to: i32) {
        let (Ok(from), Ok(to)) = (usize::try_from(from), usize::try_from(to)) else { return };
        if self.board.borrow_mut().move_place(from, to) {
            self.changed();
        }
    }

    /// After a change to the board: saved, then drawn.
    pub fn changed(&self) {
        self.save();
        self.refresh();
    }
}

/// The saved board, or the first start's when nothing was saved yet; saved places this catalogue
/// doesn't have are logged and left out.
fn saved_board(settings: &SharedSettings, computer: Computer) -> Board {
    let saved = settings.get();
    if !saved.board_set_up {
        return starting(catalogue(), computer);
    }
    let (board, dropped) = Board::from_saved(&saved.places, saved.converter.as_ref(), catalogue());
    for place in dropped {
        log::warn!("the saved clock {place:?} isn't in this version's catalogue; left out");
    }
    board
}
