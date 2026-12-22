/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:14:43.977380
+ Revised: 	2026/12/22 23:38:17.178406
*/

//! The rendered UI tests: the real `deizar.exe` in its own window, cloaked, started on a scratch settings
//! folder with a fixed world (`harness::SPEC`). Each capture is compared with a reviewed baseline
//! (`snapshot`), and the colours are read from the theme's tokens (`theme`). Run them with
//! `cargo test --test desktop`; set `DEIZAR_SHOW_TEST_WINDOW=1` to watch a run, and
//! `DEIZAR_UPDATE_BASELINES=1` to record the baselines again (look at every one before committing).

mod frame;
mod harness;
mod isolation;
mod pages;
mod setup;
mod snapshot;
mod theme;
