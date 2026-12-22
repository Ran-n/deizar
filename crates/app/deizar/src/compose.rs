/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:54:42.441006
+ Revised: 	2026/12/22 23:36:50.147147
*/

//! The composition root: the only place that knows every feature. It builds the window with the saved
//! language and look, puts it where it was, and wires the home page, Settings, About and the updater to it.

use std::rc::Rc;

use deizar_ui_about::Opener;
use deizar_ui_home::{Home, Surroundings};
use deizar_ui_shared::ui::AppWindow;
use deizar_ui_update::{UpdateServices, Updater};
use deizar_ui_workspace::theme::{self, Look};
use deizar_ui_workspace::{SharedSettings, language, placement};
use slint::ComponentHandle;

/// A window wired to its features, not yet running.
pub struct Session {
    pub window: AppWindow,
    pub settings: SharedSettings,
    pub home: Home,
    pub updater: Updater,
}

/// What `open` needs from outside the window: the computer around it and how links open.
pub struct Ports {
    pub surroundings: Surroundings,
    /// whether Windows is set to dark, for a user who hasn't picked a look
    pub windows_look: Look,
    pub opener: Opener,
    pub update: UpdateServices,
}

pub fn open(settings: &SharedSettings, ports: Ports) -> Result<Session, String> {
    let look = Look::from_choice(settings.read(|settings| settings.theme), ports.windows_look);
    // before the window is built: its native window takes the look's title bar from the start
    theme::prefer(look);
    let window = AppWindow::new().map_err(|error| error.to_string())?;
    language::apply(&window, settings.language());
    theme::apply(&window, look);
    let home = deizar_ui_home::wire(&window, settings, ports.surroundings);
    let updater = deizar_ui_update::wire(&window, settings, ports.update);
    deizar_ui_settings::wire(&window, settings, reworder(&window, &home, &updater));
    deizar_ui_about::wire(&window, settings, ports.opener);
    deizar_ui_about::show_version(&window, &updater.version_line());
    // before run() shows the window, so it appears in its place
    placement::apply(&window, settings.read(|settings| settings.window).as_ref());
    remember_placement_on_close(&window, settings);
    Ok(Session { window, settings: settings.clone(), home, updater })
}

/// After a change of language: every feature redraws the texts it writes from Rust.
fn reworder(window: &AppWindow, home: &Home, updater: &Updater) -> Rc<dyn Fn()> {
    let (weak, home, updater) = (window.as_weak(), home.clone(), updater.clone());
    Rc::new(move || {
        home.refresh();
        updater.reword();
        if let Some(window) = weak.upgrade() {
            deizar_ui_about::show_version(&window, &updater.version_line());
        }
    })
}

/// Notes the window's place as it closes, by its close button or Alt+F4.
fn remember_placement_on_close(window: &AppWindow, settings: &SharedSettings) {
    let (weak, settings) = (window.as_weak(), settings.clone());
    window.window().on_close_requested(move || {
        if let Some(window) = weak.upgrade() {
            placement::remember(&window, &settings);
        }
        slint::CloseRequestResponse::HideWindow
    });
}
