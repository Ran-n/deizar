/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:59:31.974888
+ Revised: 	2026/12/22 19:26:02.318395
*/

//! Finds the `@tr(...)` strings in the Slint files: the msgid each one is translated under.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The msgid of every `@tr` in the `.slint` files under `folder`.
pub fn msgids(folder: &Path) -> BTreeSet<String> {
    slint_files(folder).iter().flat_map(|file| msgids_in(&read(file))).collect()
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_else(|error| panic!("{} can't be read: {error}", file.display()))
}

fn slint_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).expect("a UI folder is readable") {
            let path = entry.expect("a UI folder entry is readable").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "slint") {
                files.push(path);
            }
        }
    }
    files
}

/// The msgid of each `@tr(...)` in `text`: its first string, or the one after `"context" =>`.
/// A plural `@tr("one" | "many" % n)` is keyed by its first string.
fn msgids_in(text: &str) -> Vec<String> {
    text.match_indices("@tr(").filter_map(|(at, _)| msgid_at(&text[at + "@tr(".len()..])).collect()
}

fn msgid_at(rest: &str) -> Option<String> {
    let (first, after) = literal(rest.trim_start())?;
    match after.trim_start().strip_prefix("=>") {
        Some(body) => literal(body.trim_start()).map(|(msgid, _)| msgid),
        None => Some(first),
    }
}

/// The Slint string literal at the start of `text`, with its escapes read, and the text after it.
fn literal(text: &str) -> Option<(String, &str)> {
    let body = text.strip_prefix('"')?;
    let mut value = String::new();
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((value, &body[at + 1..])),
            '\\' => value.push(chars.next()?.1),
            _ => value.push(c),
        }
    }
    None
}
