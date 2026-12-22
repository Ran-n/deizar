/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.408691
+ Revised: 	2026/12/22 20:33:45.408691
*/

//! The window kit every feature shares: the settings they change and save (`settings`), the light or
//! dark look (`theme`), the interface language (`language`), the message line over the page
//! (`message`), and where the window opens and closes (`placement`).

pub mod language;
pub mod message;
pub mod placement;
pub mod settings;
pub mod theme;

pub use settings::SharedSettings;

/// A list for a Slint model.
pub fn model<T: Clone + 'static>(items: Vec<T>) -> slint::ModelRc<T> {
    slint::ModelRc::new(slint::VecModel::from(items))
}
