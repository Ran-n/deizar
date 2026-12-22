/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.111166
+ Revised: 	2026/12/22 20:33:43.111166
*/

//! The time converter's state: which clock the picked time is read on, and the picked date and time
//! in that clock's zone. What it means as an instant is `deizar_clock::convert`.

use deizar_config::SavedConverter;
use jiff::civil::DateTime;

/// How the picked time is written in the settings file.
const SAVED_FORMAT: &str = "%Y-%m-%dT%H:%M";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Converter {
    /// the clock's index on the board
    pub reference: usize,
    /// the date and time picked on it, to the minute
    pub picked: DateTime,
}

impl Converter {
    pub fn new(reference: usize, picked: DateTime) -> Self {
        let picked = picked.with().second(0).subsec_nanosecond(0).build().unwrap_or(picked);
        Self { reference, picked }
    }

    /// The picked time moved by `minutes` (negative back), the reference unchanged; unchanged when the
    /// result would leave the calendar jiff covers.
    pub fn shifted(self, minutes: i64) -> Self {
        let picked = self.picked.checked_add(jiff::SignedDuration::from_mins(minutes)).unwrap_or(self.picked);
        Self { picked, ..self }
    }

    /// The saved converter, when it names a clock among `places` and a time that reads.
    pub fn from_saved(saved: &SavedConverter, places: usize) -> Option<Self> {
        let picked = DateTime::strptime(SAVED_FORMAT, &saved.time).ok();
        if picked.is_none() {
            log::warn!("the converter's saved time {:?} doesn't read; the converter starts closed", saved.time);
        }
        (saved.reference < places).then_some(()).and(picked).map(|picked| Self::new(saved.reference, picked))
    }

    pub fn to_saved(self) -> SavedConverter {
        SavedConverter { reference: self.reference, time: self.picked.strftime(SAVED_FORMAT).to_string() }
    }

    /// The converter once the clock at `removed` is gone: closed when that was its clock.
    pub(crate) fn after_removal(self, removed: usize) -> Option<Self> {
        match self.reference.cmp(&removed) {
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(Self { reference: self.reference - 1, ..self }),
            std::cmp::Ordering::Less => Some(self),
        }
    }

    /// Follows its clock when the clock at `from` moves to `to`.
    pub(crate) fn after_move(&mut self, from: usize, to: usize) {
        let reference = self.reference;
        self.reference = if reference == from {
            to
        } else if from < reference && reference <= to {
            reference - 1
        } else if to <= reference && reference < from {
            reference + 1
        } else {
            reference
        };
    }
}
