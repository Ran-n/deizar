/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:59:30.407977
+ Revised: 	2026/12/22 19:25:59.705570
*/

//! The translations are complete: every `@tr` string of the Slint UI has a translation in every language
//! folder, every translation is used by the UI, and each translation keeps the placeholders of its source.

mod po;
mod slint;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use po::Entry;

/// Fewer `@tr` strings than this means the Slint folder wasn't found, so the checks would pass for nothing.
const MIN_SOURCES: usize = 40;

const CATALOGUE: &str = "LC_MESSAGES/deizar-ui-shared.po";

fn crate_path(part: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(part)
}

/// The language codes: one folder each under `lang/`, sorted.
fn languages() -> Vec<String> {
    let mut codes: Vec<String> = fs::read_dir(crate_path("lang"))
        .expect("the lang folder is readable")
        .map(|entry| entry.expect("a lang folder entry is readable").file_name().to_string_lossy().into_owned())
        .collect();
    codes.sort();
    codes
}

fn entries(code: &str) -> Vec<Entry> {
    let path = crate_path("lang").join(code).join(CATALOGUE);
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{} can't be read: {error}", path.display()));
    po::parse(&text)
}

fn sources() -> BTreeSet<String> {
    let found = slint::msgids(&crate_path("ui"));
    assert!(found.len() >= MIN_SOURCES, "only {} @tr strings found in ui/", found.len());
    found
}

/// A plural entry has one translation per plural form; a singular one has one.
fn has_every_form(entry: &Entry) -> bool {
    let forms = if entry.msgid_plural.is_some() { 2 } else { 1 };
    entry.msgstr.len() == forms && entry.msgstr.iter().all(|form| !form.trim().is_empty())
}

/// The `{…}` placeholders of `text`, sorted, so a translation may reorder them.
fn placeholders(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| format!("{{{name}}}")))
        .collect();
    found.sort();
    found
}

#[test]
fn the_languages_are_spanish_and_galician() {
    assert_eq!(languages(), ["es", "gl"]);
}

#[test]
fn every_slint_string_has_a_translation_in_every_language() {
    let sources = sources();
    for code in languages() {
        let entries = entries(&code);
        for msgid in &sources {
            let entry = entries.iter().find(|entry| &entry.msgid == msgid);
            let entry = entry.unwrap_or_else(|| panic!("{code}: no entry for {msgid:?}"));
            assert!(has_every_form(entry), "{code}: {msgid:?} has an empty or missing translation");
        }
    }
}

#[test]
fn every_entry_is_used_by_a_slint_file() {
    let sources = sources();
    for code in languages() {
        for entry in entries(&code) {
            assert!(sources.contains(&entry.msgid), "{code}: {:?} is used by no .slint file", entry.msgid);
        }
    }
}

#[test]
fn every_translation_keeps_the_placeholders_of_its_source() {
    for code in languages() {
        for entry in entries(&code) {
            let expected = placeholders(&entry.msgid);
            for form in &entry.msgstr {
                assert_eq!(placeholders(form), expected, "{code}: {:?} -> {form:?}", entry.msgid);
            }
        }
    }
}
