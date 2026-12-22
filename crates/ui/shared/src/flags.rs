/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.996436
+ Revised: 	2026/12/22 20:33:44.996436
*/

//! The flags of the countries the catalogue knows (flag-icons, MIT), compiled in from `flags/` and
//! turned into images on first use, one per country.

use std::cell::RefCell;
use std::collections::HashMap;

use slint::Image;

include!(concat!(env!("OUT_DIR"), "/flags.rs"));

thread_local! {
    /// Slint images belong to the UI thread; each flag is drawn from its SVG once.
    static LOADED: RefCell<HashMap<String, Image>> = RefCell::new(HashMap::new());
}

/// The codes there are flags for, lower case, sorted.
pub fn codes() -> impl Iterator<Item = &'static str> {
    FLAGS.iter().map(|(code, _)| *code)
}

/// The flag of `code` (`ES` or `es`); an empty image for a code without one, which is logged.
pub fn flag(code: &str) -> Image {
    let code = code.to_ascii_lowercase();
    LOADED.with(|loaded| loaded.borrow_mut().entry(code.clone()).or_insert_with(|| load(&code)).clone())
}

fn load(code: &str) -> Image {
    let Some((_, svg)) = FLAGS.iter().find(|(known, _)| *known == code) else {
        log::warn!("no flag for {code:?}");
        return Image::default();
    };
    Image::load_from_svg_data(svg).unwrap_or_else(|error| {
        log::error!("the flag of {code} doesn't draw: {error}");
        Image::default()
    })
}

/// The flag shown beside a language's name in the language picker (`en`, `es`, `gl`).
pub fn language_flag(code: &str) -> Image {
    let svg: &[u8] = match code {
        "en" => include_bytes!("../languages/en.svg"),
        "es" => include_bytes!("../languages/es.svg"),
        "gl" => include_bytes!("../languages/gl.svg"),
        _ => {
            log::warn!("no flag for the language {code:?}");
            return Image::default();
        }
    };
    Image::load_from_svg_data(svg).unwrap_or_else(|error| {
        log::error!("the flag of the language {code} doesn't draw: {error}");
        Image::default()
    })
}
