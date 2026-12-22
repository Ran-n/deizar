/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.842429
+ Revised: 	2026/12/22 20:33:44.842429
*/

//! The search field: what is typed lists the matching places (countries first), each with its flag,
//! and adding one puts its clock at the end of the board and clears the field.

use deizar_places::{Place, catalogue};
use deizar_ui_shared::flags::flag;
use deizar_ui_shared::ui::{Board as BoardGlobal, SearchResult};
use deizar_ui_texts::places;
use deizar_ui_workspace::model;
use slint::ComponentHandle;

use crate::state::State;

/// How many places the list offers.
pub const RESULT_LIMIT: usize = 30;

pub(crate) fn search(state: &State, typed: &str) {
    let hits = deizar_places::search(catalogue(), typed, RESULT_LIMIT);
    let places: Vec<Place> = hits.into_iter().map(|hit| hit.place).collect();
    let language = state.settings.language();
    let board = state.board.borrow();
    let results: Vec<SearchResult> = places
        .iter()
        .filter_map(|place| {
            let parts = place.resolve(catalogue())?;
            let detail = match parts.city {
                None => places::country_detail(language, &zone_city(parts.zone)),
                Some(_) => places::city_detail(parts.country.name(language)),
            };
            Some(SearchResult {
                flag: flag(&parts.country.code),
                title: place.label(catalogue(), language).into(),
                detail: detail.into(),
                added: board.places().contains(place),
            })
        })
        .collect();
    drop(board);
    *state.results.borrow_mut() = places;
    if let Some(window) = state.window.upgrade() {
        window.global::<BoardGlobal>().set_results(model(results));
    }
}

/// Adds the listed place at `index` and clears the search.
pub(crate) fn add(state: &State, index: i32) {
    let place = usize::try_from(index).ok().and_then(|index| state.results.borrow().get(index).copied());
    let Some(place) = place else { return };
    state.board.borrow_mut().add(place);
    if let Some(window) = state.window.upgrade() {
        window.global::<BoardGlobal>().set_query("".into());
    }
    search(state, "");
    state.changed();
}

/// The city a zone is named after: `America/New_York` → `New York`.
fn zone_city(zone: &str) -> String {
    zone.rsplit('/').next().unwrap_or(zone).replace('_', " ")
}
