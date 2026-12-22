/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.480901
+ Revised: 	2026/12/22 20:33:45.480901
*/

//! The settings the features share: one copy, changed through `change`, which saves the file each
//! time. A save that fails is shown on the message line and kept in memory, so the next change tries
//! again.

use std::cell::RefCell;
use std::rc::Rc;

use deizar_config::{ConfigStore, Language, Settings};
use deizar_error::Result;

#[derive(Clone)]
pub struct SharedSettings {
    inner: Rc<Inner>,
}

struct Inner {
    store: ConfigStore,
    settings: RefCell<Settings>,
    /// the language Windows is set to, for a user who hasn't picked one
    system_language: Language,
}

impl SharedSettings {
    pub fn new(store: ConfigStore, settings: Settings, system_language: Language) -> Self {
        Self { inner: Rc::new(Inner { store, settings: RefCell::new(settings), system_language }) }
    }

    /// A copy of the settings as they are now.
    pub fn get(&self) -> Settings {
        self.inner.settings.borrow().clone()
    }

    /// Reads one part of the settings.
    pub fn read<T>(&self, part: impl FnOnce(&Settings) -> T) -> T {
        part(&self.inner.settings.borrow())
    }

    /// Changes the settings and saves them; nothing is written when the change changed nothing.
    pub fn change(&self, edit: impl FnOnce(&mut Settings)) -> Result<()> {
        let before = self.get();
        edit(&mut self.inner.settings.borrow_mut());
        let after = self.get();
        if after == before {
            return Ok(());
        }
        self.inner.store.save(&after).inspect_err(|error| log::error!("could not save the settings: {error}"))
    }

    /// The interface language: the one picked, or Windows'.
    pub fn language(&self) -> Language {
        self.read(|settings| settings.language).unwrap_or(self.inner.system_language)
    }

    pub fn store(&self) -> &ConfigStore {
        &self.inner.store
    }
}
