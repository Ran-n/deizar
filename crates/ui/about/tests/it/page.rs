/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:26.979253
+ Revised: 	2026/12/22 19:44:17.406228
*/

//! The About page's texts: the version line shown once set, the licence, and one entry per third-party
//! section of THIRD-PARTY-LICENSES.md.

use deizar_about::third_party;
use deizar_ui_about::show_version;
use deizar_ui_shared::ui::About;
use slint::{ComponentHandle, Model};

use super::scene;

#[test]
fn the_version_line_is_what_it_was_set_to() {
    let scene = scene(None);
    assert_eq!(scene.window.global::<About>().get_version_line().as_str(), "");
    show_version(&scene.window, "Deizar 0.1.0 · windows-x86_64");
    assert_eq!(scene.window.global::<About>().get_version_line().as_str(), "Deizar 0.1.0 · windows-x86_64");
}

#[test]
fn the_licence_text_is_the_payback_licence() {
    let scene = scene(None);
    let licence = scene.window.global::<About>().get_licence_text();
    assert!(licence.contains("PayBack License (PBL)"), "the licence name is in the text");
    assert!(licence.contains("Version 2.0"));
}

#[test]
fn every_third_party_section_is_listed_with_its_text() {
    let scene = scene(None);
    let shown = scene.window.global::<About>().get_third_party();
    let sections = third_party();
    assert_eq!(shown.row_count(), sections.len());
    for (row, section) in shown.iter().zip(&sections) {
        assert_eq!(row.name.as_str(), section.name);
        assert_eq!(row.text.as_str(), section.text);
    }
    assert!(shown.iter().any(|row| row.name.starts_with("Rust crates")), "the crates are listed");
    assert!(shown.iter().any(|row| row.name.starts_with("GeoNames")), "the place data is listed");
}
