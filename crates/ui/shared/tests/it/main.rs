/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:59:43.779729
+ Revised: 	2026/12/22 19:25:58.459410
*/

//! The flags (every one compiled in draws, and an unknown code gives an empty image) and the translations
//! (complete in every language, see `i18n`).

mod i18n;

use deizar_ui_shared::flags::{codes, flag};

#[test]
fn every_flag_draws() {
    i_slint_backend_testing::init_no_event_loop();
    let codes: Vec<&str> = codes().collect();
    assert!(codes.len() >= 240, "{}", codes.len());
    for code in codes {
        let size = flag(code).size();
        assert!(size.width > 0 && size.height > 0, "{code} draws nothing");
    }
}

#[test]
fn a_code_is_found_in_either_case_and_an_unknown_one_is_empty() {
    i_slint_backend_testing::init_no_event_loop();
    assert_eq!(flag("ES").size(), flag("es").size());
    assert_eq!(flag("zz").size().width, 0);
}
