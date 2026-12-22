/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:45.033521
+ Revised: 	2026/12/22 20:33:45.033521
*/

//! The window and every screen, generated from `ui/*.slint` (`ui`), and the country flags (`flags`).

pub mod flags;

pub mod ui {
    slint::include_modules!();
}
