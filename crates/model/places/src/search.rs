/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.027773
+ Revised: 	2026/12/22 20:33:44.027773
*/

//! Finding places by name: what is typed and every name are folded (`fold`), and a name matches when it,
//! or one of its words, starts with the text typed. Countries come first (under any of their names, in
//! every language), then cities; within each, an exact name beats one that starts with the text, which
//! beats a word inside the name, and bigger cities come before smaller ones.

use crate::{Catalogue, Place, fold};

/// One result, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub place: Place,
    /// 0 the whole name, 1 the start of it, 2 the start of one of its words
    pub rank: u8,
}

/// At most `limit` places whose names match `typed`; none for nothing typed.
pub fn search(catalogue: &Catalogue, typed: &str, limit: usize) -> Vec<Hit> {
    let typed = fold(typed);
    if typed.is_empty() || limit == 0 {
        return Vec::new();
    }
    let countries = catalogue.countries.iter().enumerate().filter_map(|(index, country)| {
        best_rank(&country.keys, &typed).map(|rank| Hit { place: Place::Country(index), rank })
    });
    let mut hits: Vec<Hit> = countries.collect();
    hits.sort_by_key(|hit| hit.rank);
    let mut cities: Vec<Hit> = catalogue
        .cities
        .iter()
        .enumerate()
        .filter_map(|(index, city)| best_rank(&city.keys, &typed).map(|rank| Hit { place: Place::City(index), rank }))
        .collect();
    // a stable sort: the catalogue lists the most populous city first, and that order stays within a rank
    cities.sort_by_key(|hit| hit.rank);
    hits.extend(cities);
    hits.truncate(limit);
    hits
}

fn best_rank(keys: &[String], typed: &str) -> Option<u8> {
    keys.iter().filter_map(|key| rank(key, typed)).min()
}

fn rank(key: &str, typed: &str) -> Option<u8> {
    if key == typed {
        Some(0)
    } else if key.starts_with(typed) {
        Some(1)
    } else if key.match_indices(' ').any(|(at, _)| key[at + 1..].starts_with(typed)) {
        Some(2)
    } else {
        None
    }
}
