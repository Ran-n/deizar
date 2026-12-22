/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.148814
+ Revised: 	2026/12/22 20:33:43.148814
*/

//! The board: the clocks the user keeps, in their order, and the time converter when it is open. Each
//! change goes through here and is saved by the caller (`to_saved`); the screen only shows it.
//! `starting` is the first start's set, `converter` the converter's state.

pub mod converter;
pub mod starting;

pub use converter::Converter;
pub use starting::{Computer, STARTING_COUNTRIES, starting};

use deizar_config::SavedPlace;
use deizar_places::{Catalogue, Place};

/// What `Board::add` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Added {
    /// put at the end, at this index
    At(usize),
    /// it was already on the board, at this index; nothing changed
    AlreadyThere(usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Board {
    places: Vec<Place>,
    converter: Option<Converter>,
}

impl Board {
    pub fn new(places: Vec<Place>) -> Self {
        let mut board = Self::default();
        places.into_iter().for_each(|place| {
            board.add(place);
        });
        board
    }

    /// The board a settings file names, and the saved places this catalogue doesn't have (dropped,
    /// so the caller can log them). A converter naming a clock that isn't there is dropped too.
    pub fn from_saved(
        saved: &[SavedPlace],
        converter: Option<&deizar_config::SavedConverter>,
        catalogue: &Catalogue,
    ) -> (Self, Vec<SavedPlace>) {
        let mut board = Self::default();
        let mut dropped = Vec::new();
        for entry in saved {
            match Place::from_saved(entry, catalogue) {
                Some(place) => {
                    board.add(place);
                }
                None => dropped.push(entry.clone()),
            }
        }
        board.converter = converter.and_then(|saved| Converter::from_saved(saved, board.places.len()));
        (board, dropped)
    }

    pub fn to_saved(&self, catalogue: &Catalogue) -> Vec<SavedPlace> {
        self.places.iter().filter_map(|place| place.to_saved(catalogue)).collect()
    }

    pub fn places(&self) -> &[Place] {
        &self.places
    }

    pub fn converter(&self) -> Option<&Converter> {
        self.converter.as_ref()
    }

    pub fn add(&mut self, place: Place) -> Added {
        if let Some(index) = self.places.iter().position(|kept| *kept == place) {
            return Added::AlreadyThere(index);
        }
        self.places.push(place);
        Added::At(self.places.len() - 1)
    }

    /// Takes the clock at `index` off; the converter closes when it was reading that clock.
    pub fn remove(&mut self, index: usize) -> Option<Place> {
        if index >= self.places.len() {
            return None;
        }
        let place = self.places.remove(index);
        self.converter = self.converter.take().and_then(|converter| converter.after_removal(index));
        Some(place)
    }

    /// Moves the clock at `from` to `to`, the others shifting over; false when either is off the board.
    pub fn move_place(&mut self, from: usize, to: usize) -> bool {
        if from >= self.places.len() || to >= self.places.len() {
            return false;
        }
        let place = self.places.remove(from);
        self.places.insert(to, place);
        if let Some(converter) = &mut self.converter {
            converter.after_move(from, to);
        }
        true
    }

    /// Opens the converter on the clock at `reference`, or moves it there; false when there is no such clock.
    pub fn open_converter(&mut self, converter: Converter) -> bool {
        if converter.reference >= self.places.len() {
            return false;
        }
        self.converter = Some(converter);
        true
    }

    pub fn close_converter(&mut self) {
        self.converter = None;
    }
}
