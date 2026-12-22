/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.000632
+ Revised: 	2026/12/22 20:33:43.000632
*/

//! The About links and licence texts, and `THIRD-PARTY-LICENSES.md`, which names every crate built into
//! the app (as `cargo metadata` resolves Cargo.lock for Windows) and the data and artwork it ships. A
//! changed dependency fails `the_third_party_licences_are_up_to_date` until the file is written again:
//! `DEIZAR_UPDATE_GOLDEN=1 cargo test -p deizar-about`.

mod third_party;

use deizar_about::{LICENCE_TEXT, Link, sections, third_party};

#[test]
fn every_link_is_a_page_or_a_mail() {
    for link in Link::ALL {
        let address = link.address();
        assert!(address.starts_with("https://") || address.starts_with("mailto:"), "{link:?}: {address}");
    }
    assert_eq!(Link::Releases.address(), "https://github.com/Ran-n/deizar/releases");
}

#[test]
fn the_licence_is_the_payback_licence() {
    assert!(LICENCE_TEXT.contains("PayBack License (PBL)") && LICENCE_TEXT.contains("Version 2.0"));
}

#[test]
fn the_third_party_licences_cover_the_data_the_flags_and_the_crates() {
    let names: Vec<String> = third_party().into_iter().map(|entry| entry.name).collect();
    for expected in ["GeoNames", "Unicode CLDR", "IANA time zone database", "flag-icons", "Rust crates"] {
        assert!(names.iter().any(|name| name.starts_with(expected)), "{expected} missing from {names:?}");
    }
    let crates = third_party().into_iter().find(|entry| entry.name == "Rust crates").unwrap();
    assert!(crates.text.lines().any(|line| line.starts_with("slint ")), "a crate is one line: name version: licence");
}

#[test]
fn sections_read_headings_tables_and_links_as_plain_text() {
    let markdown = "# Title\n\nintro\n\n## One\n\nSee [the site](https://x.y) for `more`.\n\n## Two\n\n| Crate | Version | Licence |\n|---|---|---|\n| [a](https://a) | 1.0 | MIT |\n";
    let entries = sections(markdown);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "One");
    assert_eq!(entries[0].text, "See the site for more.");
    assert_eq!(entries[1].text, "a 1.0: MIT");
}
