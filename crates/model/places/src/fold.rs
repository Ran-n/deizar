/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.664706
+ Revised: 	2026/12/22 20:33:43.664706
*/

//! The key two spellings of a name share: lower case, accents taken off (`São Paulo` and `sao paulo`
//! match), punctuation and runs of spaces turned into one space, so `Saint-Étienne` matches
//! `saint etienne`. Letters of other scripts are kept as they are.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    let mut space = false;
    for c in text.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            if space && !folded.is_empty() {
                folded.push(' ');
            }
            folded.push(special(c));
            space = false;
        } else {
            space = true;
        }
    }
    folded
}

/// Letters that don't decompose into a base letter and an accent.
fn special(c: char) -> char {
    match c {
        'ø' => 'o',
        'ł' => 'l',
        'đ' => 'd',
        'ı' => 'i',
        'ß' => 's',
        _ => c,
    }
}
