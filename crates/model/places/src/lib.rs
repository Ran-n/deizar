/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.883251
+ Revised: 	2026/12/22 20:33:43.883251
*/

//! The countries and cities Deizar knows: 248 countries (each with its capital's time zone and place)
//! and every city of 15 000 people or more, read from the tables in `data/` that `deizar-datagen`
//! writes (docs/development.md, "Place data"). `catalogue` loads them once, `place` is what a clock
//! shows, `search` finds places by any of their names, `fold` is the spelling-insensitive key both use.

pub mod catalogue;
pub mod fold;
pub mod place;
pub mod search;

pub use catalogue::{Catalogue, City, Country, catalogue};
pub use fold::fold;
pub use place::Place;
pub use search::{Hit, search};
