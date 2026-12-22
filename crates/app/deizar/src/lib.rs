/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:54:41.684288
+ Revised: 	2026/12/22 20:14:43.704559
*/

//! The app: `lifecycle` is the process around the window (logging, settings, the start and the clean
//! shutdown), `updating` the updater's concrete pieces, `compose` the composition root that builds the window and wires every feature to it.

pub mod compose;
pub mod lifecycle;
pub mod test_world;
pub mod updating;

pub use compose::{Session, open};
pub use lifecycle::{print_version, run};
