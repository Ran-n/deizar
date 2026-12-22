/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.519495
+ Revised: 	2026/12/22 23:36:49.378802
*/

//! The light or dark look: the saved choice, or the one Windows uses. The colours are in
//! `deizar-ui-shared`'s `ui/theme.slint`.

use std::io;
use std::sync::atomic::{AtomicU8, Ordering};

use deizar_config::ThemeChoice;
use deizar_ui_shared::ui::AppWindow;
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::window::Theme;

/// The key of Windows' own light or dark setting (Settings › Personalisation › Colours).
#[cfg(windows)]
const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// The look to draw: the saved choice, or Windows' when the user hasn't picked one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Light,
    Dark,
}

impl Look {
    pub fn from_choice(choice: Option<ThemeChoice>, windows: Look) -> Self {
        match choice {
            Some(ThemeChoice::Dark) => Self::Dark,
            Some(ThemeChoice::Light) => Self::Light,
            None => windows,
        }
    }

    pub fn choice(self) -> ThemeChoice {
        match self {
            Self::Light => ThemeChoice::Light,
            Self::Dark => ThemeChoice::Dark,
        }
    }
}

/// Whether Windows is set to dark for apps. Read from the registry because the window's own colour
/// scheme isn't known until it is on the screen.
#[cfg(windows)]
pub fn windows_look() -> Look {
    use deizar_windows::registry::{self, Hive};
    look_from(registry::read_number(Hive::CurrentUser, PERSONALIZE_KEY, "AppsUseLightTheme"))
}

/// Away from Windows there is no setting to read: the light look.
#[cfg(not(windows))]
pub fn windows_look() -> Look {
    Look::Light
}

/// `AppsUseLightTheme` 0 is dark; 1, a missing value (Windows' own default is light) or a registry that
/// can't be read (logged) is light.
pub fn look_from(value: io::Result<Option<u32>>) -> Look {
    match value {
        Ok(Some(0)) => Look::Dark,
        Ok(_) => Look::Light,
        Err(error) => {
            log::warn!("couldn't read whether Windows is set to dark; using the light look: {error}");
            Look::Light
        }
    }
}

/// The look the window should have, for a native window created later (see [`window_theme`]):
/// 0 none yet, 1 light, 2 dark.
static WANTED: AtomicU8 = AtomicU8::new(0);

/// Sets the look native windows are created with. Slint reads a window's attributes when the window
/// object is built, before any look is applied to it, so this runs before `AppWindow::new`.
pub fn prefer(look: Look) {
    WANTED.store(if look == Look::Dark { 2 } else { 1 }, Ordering::Relaxed);
}

pub fn apply(window: &AppWindow, look: Look) {
    window.invoke_apply_theme(look == Look::Dark);
    prefer(look);
    // Slint tells the window frame its colour scheme only on Linux desktops; on Windows the title bar
    // would follow Windows' own setting. Before the native window exists, `prefer` has done it.
    window.window().with_winit_window(|native| native.set_theme(Some(theme_of(look))));
    log::info!("theme: {look:?}");
}

/// The theme for a native window being created: the last look applied, or Windows' own before any.
/// The app passes it to the windowing backend when it selects it.
pub fn window_theme() -> Option<Theme> {
    match WANTED.load(Ordering::Relaxed) {
        1 => Some(Theme::Light),
        2 => Some(Theme::Dark),
        _ => None,
    }
}

fn theme_of(look: Look) -> Theme {
    match look {
        Look::Light => Theme::Light,
        Look::Dark => Theme::Dark,
    }
}
