/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:59:30.929755
+ Revised: 	2026/12/22 19:26:01.055006
*/

//! A reader for the gettext `.po` files the app ships: entries, plural forms, continuation lines and escapes.

/// One catalogue entry: the source text, its plural source if it has one, and one translation per form.
#[derive(Debug, Default)]
pub struct Entry {
    pub msgid: String,
    pub msgid_plural: Option<String>,
    pub msgstr: Vec<String>,
}

/// The string a continuation line adds to.
#[derive(Clone, Copy)]
enum Target {
    Msgid,
    Plural,
    Form(usize),
}

/// Every entry of a `.po` file. The header (the entry with an empty msgid) is left out.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut current: Option<Entry> = None;
    let mut target = Target::Msgid;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            finish(&mut entries, current.take());
        } else if let Some(rest) = line.strip_prefix("msgid_plural ") {
            current.get_or_insert_with(Entry::default).msgid_plural = Some(unquote(rest));
            target = Target::Plural;
        } else if let Some(rest) = line.strip_prefix("msgid ") {
            finish(&mut entries, current.take());
            current = Some(Entry { msgid: unquote(rest), ..Entry::default() });
            target = Target::Msgid;
        } else if let Some(rest) = line.strip_prefix("msgstr[") {
            let entry = current.get_or_insert_with(Entry::default);
            target = set_form(entry, rest);
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            current.get_or_insert_with(Entry::default).msgstr = vec![unquote(rest)];
            target = Target::Form(0);
        } else if line.starts_with('"')
            && let Some(entry) = current.as_mut()
        {
            append(entry, target, &unquote(line));
        }
    }
    finish(&mut entries, current.take());
    entries
}

/// Keeps an entry that has a msgid (the header has none).
fn finish(entries: &mut Vec<Entry>, entry: Option<Entry>) {
    if let Some(entry) = entry
        && !entry.msgid.is_empty()
    {
        entries.push(entry);
    }
}

/// `rest` is `N] "text"`: stores the text as plural form N.
fn set_form(entry: &mut Entry, rest: &str) -> Target {
    let (index, text) = rest.split_once(']').expect("a plural form has its closing bracket");
    let index: usize = index.parse().expect("a plural form has a number");
    if entry.msgstr.len() <= index {
        entry.msgstr.resize(index + 1, String::new());
    }
    entry.msgstr[index] = unquote(text);
    Target::Form(index)
}

fn append(entry: &mut Entry, target: Target, text: &str) {
    match target {
        Target::Msgid => entry.msgid.push_str(text),
        Target::Plural => entry.msgid_plural.get_or_insert_with(String::new).push_str(text),
        Target::Form(index) => entry.msgstr[index].push_str(text),
    }
}

/// The text inside the quotes of `raw`, with its escapes read (`\n`, `\t`, `\"`, `\\`).
fn unquote(raw: &str) -> String {
    let inner = raw.trim().strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).unwrap_or_default();
    let mut text = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            text.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some(other) => text.push(other),
            None => {}
        }
    }
    text
}
