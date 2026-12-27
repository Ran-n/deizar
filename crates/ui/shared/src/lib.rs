/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.033521
+ Revised: 	2026/12/27 14:16:07.744707
*/

//! The window and every screen, generated from `ui/*.slint` (`ui`), and the country flags (`flags`).

pub mod flags;

#[expect(
    clippy::cognitive_complexity,
    reason = "Slint generates one match over every element that a screen reader reads"
)]
pub mod ui {
    slint::include_modules!();
}
