/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.722792
+ Revised: 	2026/12/22 20:33:44.722792
*/

//! Settings › About wired: the licence texts in its fold, and each link opened in the browser or the
//! mail program. A link that doesn't open says so on the message line, with the address to copy.

use std::rc::Rc;

use deizar_about::{LICENCE_TEXT, Link, third_party};
use deizar_ui_shared::ui::{About, AboutLink, AppWindow, ThirdPartyLicence};
use deizar_ui_workspace::{SharedSettings, message, model};
use slint::ComponentHandle;

/// Opens an address; Windows' default program in the app, a recorder in the tests.
pub type Opener = Rc<dyn Fn(&str) -> Result<(), String>>;

pub fn wire(window: &AppWindow, settings: &SharedSettings, opener: Opener) {
    let about = window.global::<About>();
    about.set_licence_text(LICENCE_TEXT.into());
    let entries: Vec<ThirdPartyLicence> = third_party()
        .into_iter()
        .map(|entry| ThirdPartyLicence { name: entry.name.into(), text: entry.text.into() })
        .collect();
    about.set_third_party(model(entries));
    let (weak, settings) = (window.as_weak(), settings.clone());
    about.on_open(move |link| {
        let address = link_of(link).address();
        if let Err(reason) = opener(&address) {
            log::error!("could not open {address}: {reason}");
            if let Some(window) = weak.upgrade() {
                message::show_error(
                    &window,
                    &deizar_ui_texts::about::not_opened(settings.language(), &address, &reason),
                );
            }
        }
    });
}

/// The version line under the name: the running version and which build it is.
pub fn show_version(window: &AppWindow, line: &str) {
    window.global::<About>().set_version_line(line.into());
}

/// Windows' default program for an address.
pub fn default_opener() -> Opener {
    Rc::new(|address| {
        #[cfg(windows)]
        {
            deizar_windows::shell::open_with_default_program(address).map_err(|code| format!("Windows answered {code}"))
        }
        #[cfg(not(windows))]
        {
            Err(format!("no program opens {address} here"))
        }
    })
}

fn link_of(link: AboutLink) -> Link {
    match link {
        AboutLink::Website => Link::Website,
        AboutLink::Source => Link::Source,
        AboutLink::Releases => Link::Releases,
        AboutLink::Changelog => Link::Changelog,
        AboutLink::Issues => Link::Issues,
        AboutLink::Contact => Link::Contact,
    }
}
