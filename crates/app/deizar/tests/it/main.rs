/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:33.573495
+ Revised: 	2026/12/22 19:44:17.941704
*/

//! The app crate's own checks: the built exe's `--version`, and the layering of the whole workspace read
//! from `cargo metadata`.

mod architecture;
mod version;
