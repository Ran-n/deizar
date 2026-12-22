/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.919767
+ Revised: 	2026/12/22 20:33:44.919767
*/

//! The Settings page's own choices: light or dark, the 24- or 12-hour clock, and the language. Each is
//! saved at once and applied to the window; `reword` then lets the features redraw their texts (the
//! clocks, the update lines), which this crate doesn't know.

use std::rc::Rc;

use deizar_config::{ClockFormat, LANGUAGES, Language};
use deizar_ui_shared::flags::language_flag;
use deizar_ui_shared::ui::{AppWindow, LanguageOption, Preferences};
use deizar_ui_texts::errors::error_message;
use deizar_ui_texts::native_name;
use deizar_ui_workspace::theme::{self, Look};
use deizar_ui_workspace::{SharedSettings, language, message, model};
use slint::ComponentHandle;

/// Redraws whatever shows words or times, after a choice changed them.
pub type Reword = Rc<dyn Fn()>;

pub fn wire(window: &AppWindow, settings: &SharedSettings, reword: Reword) {
    let preferences = window.global::<Preferences>();
    let options: Vec<LanguageOption> = LANGUAGES
        .iter()
        .map(|language| LanguageOption {
            code: language.code().into(),
            name: native_name(*language).into(),
            flag: language_flag(language.code()),
        })
        .collect();
    preferences.set_languages(model(options));
    show(window, settings);
    let (weak, shared) = (window.as_weak(), settings.clone());
    preferences.on_choose_theme(move |dark| {
        let look = if dark { Look::Dark } else { Look::Light };
        if let Some(window) = weak.upgrade() {
            theme::apply(&window, look);
            save(&window, &shared, |settings| settings.theme = Some(look.choice()));
        }
    });
    let (weak, shared, again) = (window.as_weak(), settings.clone(), reword.clone());
    preferences.on_choose_twelve_hour(move |twelve| {
        if let Some(window) = weak.upgrade() {
            let clock = if twelve { ClockFormat::H12 } else { ClockFormat::H24 };
            save(&window, &shared, |settings| settings.clock = clock);
            show(&window, &shared);
            again();
        }
    });
    let (weak, shared) = (window.as_weak(), settings.clone());
    preferences.on_choose_language(move |code| {
        let (Some(window), Some(chosen)) = (weak.upgrade(), Language::from_code(&code)) else { return };
        language::apply(&window, chosen);
        save(&window, &shared, |settings| settings.language = Some(chosen));
        reword();
    });
}

/// Shows the saved choices on the page.
pub fn show(window: &AppWindow, settings: &SharedSettings) {
    let twelve = settings.read(|settings| settings.clock) == ClockFormat::H12;
    window.global::<Preferences>().set_twelve_hour(twelve);
}

fn save(window: &AppWindow, settings: &SharedSettings, edit: impl FnOnce(&mut deizar_config::Settings)) {
    if let Err(error) = settings.change(edit) {
        message::show_error(window, &error_message(settings.language(), &error));
    }
}
