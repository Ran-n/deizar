/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:42.743801
+ Revised: 	2026/12/22 20:33:42.743801
*/

//! Settings › About: the addresses its links open, in one place, and the licence texts the app ships
//! (its own, and the third-party ones from `THIRD-PARTY-LICENSES.md`, cut into one entry per section).

/// The app's name as people read it: the window title, `--version`, Windows' installed apps.
pub const DISPLAY_NAME: &str = "Deizar";
/// The main repository; GitLab and Codeberg mirror it.
pub const REPOSITORY: &str = "https://github.com/Ran-n/deizar";
/// The publisher's site.
pub const WEBSITE: &str = "https://breren.com";
/// The author's address (CONTRIBUTORS).
pub const CONTACT: &str = "ran.hash@proton.me";

/// Deizar's own licence, as the repository's LICENSE holds it.
pub const LICENCE_TEXT: &str = include_str!("../../../../LICENSE");
const THIRD_PARTY: &str = include_str!("../../../../THIRD-PARTY-LICENSES.md");

/// The links the About section offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Website,
    Source,
    Releases,
    Changelog,
    Issues,
    Contact,
}

impl Link {
    pub const ALL: [Self; 6] =
        [Self::Website, Self::Source, Self::Releases, Self::Changelog, Self::Issues, Self::Contact];

    /// Where the link leads: always an `https://` page or a `mailto:` address, never a program.
    pub fn address(self) -> String {
        match self {
            Self::Website => WEBSITE.to_owned(),
            Self::Source => REPOSITORY.to_owned(),
            Self::Releases => format!("{REPOSITORY}/releases"),
            Self::Changelog => format!("{REPOSITORY}/blob/main/CHANGELOG.md"),
            Self::Issues => format!("{REPOSITORY}/issues"),
            Self::Contact => format!("mailto:{CONTACT}"),
        }
    }
}

/// One entry of the third-party licences: a section of `THIRD-PARTY-LICENSES.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThirdParty {
    pub name: String,
    pub text: String,
}

/// Every `## ` section of `THIRD-PARTY-LICENSES.md`, its heading as the name and its body as plain
/// text (a table's rows become `name version: licence` lines).
pub fn third_party() -> Vec<ThirdParty> {
    sections(THIRD_PARTY)
}

pub fn sections(markdown: &str) -> Vec<ThirdParty> {
    let mut entries: Vec<ThirdParty> = Vec::new();
    for line in markdown.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            entries.push(ThirdParty { name: heading.trim().to_owned(), text: String::new() });
        } else if let Some(entry) = entries.last_mut() {
            let plain = plain_line(line);
            if !plain.is_empty() || !entry.text.ends_with("\n\n") {
                entry.text.push_str(&plain);
                entry.text.push('\n');
            }
        }
    }
    entries.iter_mut().for_each(|entry| entry.text = entry.text.trim().to_owned());
    entries
}

/// A table row as `name version: licence`, a table's head and rule dropped, links as their text.
fn plain_line(line: &str) -> String {
    let line = line.trim();
    if line.starts_with("|---") || line.starts_with("| Crate |") || line.starts_with("| Source |") {
        return String::new();
    }
    if let Some(row) = line.strip_prefix('|') {
        let cells: Vec<String> = row.trim_end_matches('|').split('|').map(|cell| unlink(cell.trim())).collect();
        return match cells.as_slice() {
            [name, version, licence] => format!("{name} {version}: {licence}"),
            other => other.join(" · "),
        };
    }
    unlink(line)
}

/// `[text](address)` as `text`.
fn unlink(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|at| open + at) else { break };
        let Some(end) = rest[close..].find(')').map(|at| close + at) else { break };
        plain.push_str(&rest[..open]);
        plain.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    plain.push_str(rest);
    plain.replace('`', "")
}
