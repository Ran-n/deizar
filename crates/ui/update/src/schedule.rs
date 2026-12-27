/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:17.616516
+ Revised: 	2026/12/27 13:52:06.079006
*/

//! When the next automatic check is due, and the watch for a database from a newer version. Each
//! timer is stopped by its generation: a timer planned before a change of schedule does nothing.

use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use deizar_update::{Build, next_check_at};

use crate::rules::{CheckOrigin, NEWER_DATA_POLL};
use crate::updater::Updater;

impl Updater {
    /// Plans the next automatic check; any earlier plan stops counting. No timer when automatic
    /// checks are off (the user's switch, the test driver, or a build from source).
    pub(crate) fn schedule(&self) {
        let generation = {
            let mut state = self.core.state.borrow_mut();
            state.generation += 1;
            state.generation
        };
        self.core.timers.borrow_mut().schedule = None;
        if !self.automatic() {
            return;
        }
        let wait = self.wait_for_next_check();
        let weak = Rc::downgrade(&self.core);
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::SingleShot, wait, move || {
            let Some(core) = weak.upgrade() else { return };
            let updater = Updater { core };
            if updater.core.state.borrow().generation == generation {
                updater.check(CheckOrigin::Timer);
            }
        });
        self.core.timers.borrow_mut().schedule = Some(timer);
    }

    /// Whether automatic checks run at all for this copy and this user.
    fn automatic(&self) -> bool {
        self.core.services.automatic_checks
            && self.core.services.build != Build::Source
            && self.core.settings.read(|settings| settings.check_automatically)
    }

    /// How long until the next automatic check, from this run's own checks only: the saved last check
    /// is what the settings remember, and never puts off the check at the start.
    ///
    /// The timer counts the time the computer slept, and [`Updater::watch_newer_data`] wakes the event
    /// loop twice a second, so a check that fell due in a sleep runs as soon as the computer is back.
    fn wait_for_next_check(&self) -> Duration {
        let now = self.now().as_second();
        let (started, last) = {
            let state = self.core.state.borrow();
            (state.started, state.checked)
        };
        let due = next_check_at(started, last, now);
        Duration::from_secs(u64::try_from(due.saturating_sub(now)).unwrap_or(0))
    }

    /// Polls the newer-data flag; a raised one starts the check for newer data.
    pub(crate) fn watch_newer_data(&self) {
        let weak = Rc::downgrade(&self.core);
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, NEWER_DATA_POLL, move || {
            let Some(core) = weak.upgrade() else { return };
            if core.services.newer_data.swap(false, Ordering::SeqCst) {
                Updater { core }.newer_data();
            }
        });
        self.core.timers.borrow_mut().newer = Some(timer);
    }
}
