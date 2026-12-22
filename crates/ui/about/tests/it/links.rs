/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:23.169786
+ Revised: 	2026/12/22 19:44:17.326960
*/

//! The links: each one opens its own address, and a refused one says so with the address to copy.

use deizar_ui_shared::ui::{About, AboutLink, AppWindow};
use slint::ComponentHandle;

use super::scene;

const ADDRESSES: [(AboutLink, &str); 6] = [
    (AboutLink::Website, "https://breren.com"),
    (AboutLink::Source, "https://github.com/Ran-n/deizar"),
    (AboutLink::Releases, "https://github.com/Ran-n/deizar/releases"),
    (AboutLink::Changelog, "https://github.com/Ran-n/deizar/blob/main/CHANGELOG.md"),
    (AboutLink::Issues, "https://github.com/Ran-n/deizar/issues"),
    (AboutLink::Contact, "mailto:ran.hash@proton.me"),
];

fn click(window: &AppWindow, link: AboutLink) {
    window.global::<About>().invoke_open(link);
}

#[test]
fn each_link_opens_its_own_address() {
    let scene = scene(None);
    for (link, address) in ADDRESSES {
        click(&scene.window, link);
        assert_eq!(scene.opened.borrow().last().map(String::as_str), Some(address), "{link:?}");
    }
    assert_eq!(scene.opened.borrow().len(), ADDRESSES.len(), "one open per click");
    assert!(!scene.window.get_message_is_error(), "every link opened: no message");
}

#[test]
fn a_refused_link_says_so_with_its_address_and_the_reason() {
    let scene = scene(Some("Windows answered 31"));
    click(&scene.window, AboutLink::Website);
    let message = scene.window.get_message();
    assert!(message.contains("https://breren.com"), "{message}");
    assert!(message.contains("Windows answered 31"), "{message}");
    assert!(scene.window.get_message_is_error());
}
