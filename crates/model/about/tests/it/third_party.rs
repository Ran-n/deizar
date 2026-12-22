/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.060966
+ Revised: 	2026/12/22 20:33:43.060966
*/

//! Writes and checks `THIRD-PARTY-LICENSES.md`: the data and artwork Deizar ships, each with its
//! licence, then every crate built into the app with its version and licence.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

const FILE: &str = "THIRD-PARTY-LICENSES.md";
const TARGET: &str = "x86_64-pc-windows-msvc";
const UNICODE_LICENCE: &str = include_str!("data/unicode-license-v3.txt");
const FLAG_ICONS_LICENCE: &str = include_str!("data/flag-icons-mit.txt");

/// A crate in the app: name, version, licence, and where to read its source.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Crate {
    name: String,
    version: String,
    licence: String,
    link: String,
}

fn metadata() -> Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET])
        .current_dir(env!("DEIZAR_REPO"))
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).expect("cargo metadata answers JSON")
}

/// The id of the app's own package among the workspace's members (`ours`).
fn app_package<'a>(metadata: &'a Value, ours: &BTreeSet<&str>) -> &'a str {
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|package| Some((package["name"].as_str()?, package["id"].as_str()?)))
        .find(|(name, id)| *name == "deizar" && ours.contains(id))
        .map(|(_, id)| id)
        .expect("the app's package")
}

/// Every package the app reaches from `root` through normal dependencies (not the ones only tests or
/// build scripts use).
fn reached_from<'a>(metadata: &'a Value, root: &'a str) -> BTreeSet<&'a str> {
    let nodes: HashMap<&str, &Value> = metadata["resolve"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| (node["id"].as_str().unwrap(), node))
        .collect();
    let mut reached = BTreeSet::new();
    let mut waiting = vec![root];
    while let Some(id) = waiting.pop() {
        for dependency in nodes[id]["deps"].as_array().unwrap() {
            let normal = dependency["dep_kinds"].as_array().unwrap().iter().any(|kind| kind["kind"].is_null());
            let next = dependency["pkg"].as_str().unwrap();
            if normal && reached.insert(next) {
                waiting.push(next);
            }
        }
    }
    reached
}

/// The crates the app is built from: those it reaches through normal dependencies, without the app's
/// own crates (the workspace's members).
fn crates_in_the_app(metadata: &Value) -> BTreeSet<Crate> {
    let ours: BTreeSet<&str> =
        metadata["workspace_members"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    let packages: HashMap<&str, &Value> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| (package["id"].as_str().unwrap(), package))
        .collect();
    reached_from(metadata, app_package(metadata, &ours))
        .into_iter()
        .filter(|id| !ours.contains(id))
        .map(|id| one_crate(packages[id]))
        .collect()
}

fn one_crate(package: &Value) -> Crate {
    let text = |key: &str| package[key].as_str().unwrap_or_default().to_owned();
    let (name, version) = (text("name"), text("version"));
    let licence = match package["license"].as_str() {
        Some(licence) => licence.to_owned(),
        None if package["license_file"].is_string() => "see its licence file".to_owned(),
        None => "not stated".to_owned(),
    };
    let from_registry = package["source"].as_str().is_some_and(|source| source.starts_with("registry+"));
    let link = if from_registry { format!("https://crates.io/crates/{name}/{version}") } else { text("repository") };
    Crate { name, version, licence, link }
}

/// The file's `metadata` header with the blank line after it, which rewriting the list keeps.
fn header(file: &str) -> &str {
    let end = file.find("# Third-party licences").unwrap_or(0);
    &file[..end]
}

fn data_sections() -> String {
    format!(
        "## GeoNames\n\n\
         The cities, their coordinates, populations and time zones, and each country's capital come from \
         [GeoNames](https://www.geonames.org) (`cities15000.txt` and `countryInfo.txt`, downloaded on 2026-12-22), \
         used under the [Creative Commons Attribution 4.0 licence](https://creativecommons.org/licenses/by/4.0/). \
         Deizar keeps some of the columns, rounds the coordinates to two decimals and leaves out the alternate \
         names of cities under a million people.\n\n\
         ## Unicode CLDR\n\n\
         The country names and the cities' names in English, Spanish and Galician come from the Unicode Common \
         Locale Data Repository, CLDR 49 ([cldr-json](https://github.com/unicode-org/cldr-json)), under this \
         licence:\n\n{UNICODE_LICENCE}\n\n\
         ## IANA time zone database\n\n\
         The time zones of the countries without a capital among the cities come from the time zone database's \
         `zone.tab` (2026b), and the time zone rules Deizar runs on are the database's release 2026f, bundled by \
         the jiff crate. The database is in the public domain.\n\n\
         ## flag-icons\n\n\
         The flags are [flag-icons](https://github.com/lipis/flag-icons) 7.5.0 (`flags/4x3`), under this \
         licence:\n\n{FLAG_ICONS_LICENCE}\n"
    )
}

fn written(crates: &BTreeSet<Crate>) -> String {
    let mut text = format!(
        "# Third-party licences\n\n\
         Deizar ships the data and artwork below, and is built with the open-source crates after them, each \
         under the licence named. Settings › About shows all of it under \"Read the licence\".\n\n\
         This file is written by `crates/model/about/tests/it/third_party.rs`; don't edit it by hand.\n\n{}\n",
        data_sections()
    );
    text += "## Rust crates\n\n\
             Every crate's page links to its source and the full licence text. Where a crate offers a choice \
             (`MIT OR Apache-2.0`), Deizar uses it under either. Slint, the toolkit the window is drawn with, is \
             used under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0; Settings › About \
             shows the attribution it asks for.\n\n\
             | Crate | Version | Licence |\n|---|---|---|\n";
    for one in crates {
        let name = if one.link.is_empty() { one.name.clone() } else { format!("[{}]({})", one.name, one.link) };
        text += &format!("| {name} | {} | {} |\n", one.version, one.licence);
    }
    text
}

#[test]
fn the_third_party_licences_are_up_to_date() {
    let crates = crates_in_the_app(&metadata());
    let names: BTreeSet<&str> = crates.iter().map(|one| one.name.as_str()).collect();
    for expected in ["slint", "jiff", "ureq", "ed25519-dalek", "blake3"] {
        assert!(names.contains(expected), "{expected} is built into the app");
    }
    for only_tests in ["proptest", "slint-build", "winresource"] {
        assert!(!names.contains(only_tests), "{only_tests} isn't in the app, only in its tests or build");
    }
    let path = PathBuf::from(env!("DEIZAR_REPO")).join(FILE);
    let current = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    let text = format!("{}{}", header(&current), written(&crates));
    if std::env::var_os("DEIZAR_UPDATE_GOLDEN").is_some_and(|value| value == "1") {
        std::fs::write(&path, &text).unwrap();
    }
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(on_disk == text, "{FILE} is out of date; write it again with DEIZAR_UPDATE_GOLDEN=1");
}
