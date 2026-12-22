/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:41:51.343842
+ Revised: 	2026/12/22 17:31:53.320250
*/

//! The real mouse and keyboard, for the opt-in real-input UI tests only (Windows): what posted
//! messages can't prove, such as the system's own title-bar drag.
//!
//! [`pointer`] presses and moves; every press first checks that the window under the cursor
//! belongs to the expected process, so a stale position never clicks the user's desktop.
//! [`screen`] finds out what is where. Posted, cursor-free input lives in [`crate::test_window`].

pub mod pointer;
pub mod screen;
