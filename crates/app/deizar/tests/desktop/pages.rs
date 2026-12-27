/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:25.020773
+ Revised: 	2026/12/27 13:52:05.852086
*/

//! The screens of the app, each captured in light and dark, at the normal and the minimum window size, and
//! in Spanish at the minimum size (the longest labels). Every capture is checked for its look first
//! (`assert_look`), then compared with its baseline.

use deizar_desktop::test_window::Capture;

use crate::harness::Run;
use crate::setup::Setup;
use crate::snapshot;
use crate::theme::{Look, Theme, count_of};

/// The normal window: the size the app opens at.
const WIDE: (u32, u32) = (960, 600);
/// The minimum window: the smallest size the app allows.
const NARROW: (u32, u32) = (420, 320);

#[derive(Clone, Copy)]
enum Page {
    Home,
    Settings,
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Settings => "settings",
        }
    }
}

/// The gear button at the top right of the home page, its centre in client pixels for a window `width` wide.
fn gear_at(width: u32) -> (i32, i32) {
    (width as i32 - 31, 29)
}

/// The window once `page` is open: the home page, or Settings opened by its gear. `home` is the settled
/// home page, so a click's result is awaited as a change from it.
fn open_page(run: &Run, page: Page, width: u32, home: &Capture) -> Capture {
    match page {
        Page::Home => run.settled_capture(),
        Page::Settings => {
            let (x, y) = gear_at(width);
            run.click(x, y);
            run.settled_after(home)
        }
    }
}

/// Starts the app in `language` and `look`, opens `page`, and checks and records the window.
fn check_screen(page: Page, look: Look, language: &'static str, size: (u32, u32)) {
    let run = Run::start(Setup::new(look.setting(), language).sized(size.0, size.1));
    let home = run.settled_capture();
    let capture = open_page(&run, page, size.0, &home);
    assert_look(&capture, &Theme::load(), look);
    let name = format!("{}-{language}-{}-{}x{}", page.name(), look.setting(), size.0, size.1);
    snapshot::check(&name, &capture);
    run.quit();
}

/// A point of the narrow Settings page to turn the wheel over.
const OVER_THE_PAGE: (i32, i32) = (200, 200);

/// The part of the narrow Settings page a scrolled baseline shows.
#[derive(Clone, Copy)]
enum Part {
    Middle,
    End,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

/// Settings at the minimum size, scrolled to `part`: the rows past the first screen (the
/// language, the updates and About), which the unscrolled page never shows.
fn check_scrolled(look: Look, language: &'static str, part: Part) {
    let run = Run::start(Setup::new(look.setting(), language).sized(NARROW.0, NARROW.1));
    let home = run.settled_capture();
    open_page(&run, Page::Settings, NARROW.0, &home);
    // the page must be laid out before the wheel turns, or the turn lands on the page's first layout
    run.settled_capture();
    let scrolled = match part {
        Part::Middle => run.scrolled_down(OVER_THE_PAGE, 4),
        Part::End => run.scrolled_to_end(OVER_THE_PAGE),
    };
    assert_look(&scrolled, &Theme::load(), look);
    snapshot::check(
        &format!("settings-{}-{language}-{}-{}x{}", part.name(), look.setting(), NARROW.0, NARROW.1),
        &scrolled,
    );
    run.quit();
}

/// The language button of the Settings page, its centre in client pixels.
const PICKER_WIDE: (i32, i32) = (107, 346);
/// The same at the minimum size, once the page is scrolled to its middle.
const PICKER_NARROW: (i32, i32) = (107, 170);

/// The language list open on the Settings page, over the card under it.
fn check_languages(look: Look, language: &'static str, size: (u32, u32)) {
    let run = Run::start(Setup::new(look.setting(), language).sized(size.0, size.1));
    let home = run.settled_capture();
    let mut page = open_page(&run, Page::Settings, size.0, &home);
    let mut picker = PICKER_WIDE;
    if size == NARROW {
        run.settled_capture();
        page = run.scrolled_down(OVER_THE_PAGE, 4);
        picker = PICKER_NARROW;
    }
    run.click(picker.0, picker.1);
    let open = run.opened_over(&page);
    assert_look(&open, &Theme::load(), look);
    snapshot::check(&format!("languages-{language}-{}-{}x{}", look.setting(), size.0, size.1), &open);
    run.quit();
}

/// The converter, open on a place with a long name: every step and "Back to now" must be inside the window.
fn check_converter(look: Look, language: &'static str, size: (u32, u32)) {
    let run = Run::start(Setup::new(look.setting(), language).sized(size.0, size.1).converting());
    let capture = run.settled_capture();
    assert_look(&capture, &Theme::load(), look);
    snapshot::check(&format!("converter-{language}-{}-{}x{}", look.setting(), size.0, size.1), &capture);
    run.quit();
}

/// The window is in the scheme: most of it is the canvas or surface token of `look`, its text colour reads on
/// that background at WCAG AA (4.5:1), and the text is drawn in it.
fn assert_look(capture: &Capture, theme: &Theme, look: Look) {
    let total = (capture.width * capture.height) as usize;
    let backgrounds = count_of(capture, theme.get("canvas", look)) + count_of(capture, theme.get("surface", look));
    assert!(backgrounds * 2 > total, "most of the window is not the {look:?} background colours");
    let text = theme.get("text", look);
    let canvas = theme.get("canvas", look);
    assert!(text.contrast(canvas) >= 4.5, "the {look:?} text is below 4.5:1 on its canvas");
    assert!(count_of(capture, text) > 100, "no {look:?} text is drawn in the text colour");
}

#[test]
fn first_start_board_is_fixed_by_the_spec() {
    let run = Run::start(Setup::new("light", "en").sized(WIDE.0, WIDE.1));
    let capture = run.settled_capture();
    snapshot::check("first-start-en-light-960x600", &capture);
    run.quit();
}

#[test]
fn home_light_normal() {
    check_screen(Page::Home, Look::Light, "en", WIDE);
}

#[test]
fn home_dark_normal() {
    check_screen(Page::Home, Look::Dark, "en", WIDE);
}

#[test]
fn home_light_minimum() {
    check_screen(Page::Home, Look::Light, "en", NARROW);
}

#[test]
fn home_dark_minimum() {
    check_screen(Page::Home, Look::Dark, "en", NARROW);
}

#[test]
fn home_spanish_light_minimum() {
    check_screen(Page::Home, Look::Light, "es", NARROW);
}

#[test]
fn home_spanish_dark_minimum() {
    check_screen(Page::Home, Look::Dark, "es", NARROW);
}

#[test]
fn settings_light_normal() {
    check_screen(Page::Settings, Look::Light, "en", WIDE);
}

#[test]
fn settings_dark_normal() {
    check_screen(Page::Settings, Look::Dark, "en", WIDE);
}

#[test]
fn settings_light_minimum() {
    check_screen(Page::Settings, Look::Light, "en", NARROW);
}

#[test]
fn settings_dark_minimum() {
    check_screen(Page::Settings, Look::Dark, "en", NARROW);
}

#[test]
fn settings_spanish_light_minimum() {
    check_screen(Page::Settings, Look::Light, "es", NARROW);
}

#[test]
fn settings_spanish_dark_minimum() {
    check_screen(Page::Settings, Look::Dark, "es", NARROW);
}

#[test]
fn settings_middle_light_minimum() {
    check_scrolled(Look::Light, "en", Part::Middle);
}

#[test]
fn settings_middle_dark_minimum() {
    check_scrolled(Look::Dark, "en", Part::Middle);
}

#[test]
fn settings_end_light_minimum() {
    check_scrolled(Look::Light, "en", Part::End);
}

#[test]
fn settings_end_dark_minimum() {
    check_scrolled(Look::Dark, "en", Part::End);
}

#[test]
fn settings_end_spanish_light_minimum() {
    check_scrolled(Look::Light, "es", Part::End);
}

#[test]
fn settings_end_spanish_dark_minimum() {
    check_scrolled(Look::Dark, "es", Part::End);
}

#[test]
fn converter_light_normal() {
    check_converter(Look::Light, "en", WIDE);
}

#[test]
fn converter_dark_normal() {
    check_converter(Look::Dark, "en", WIDE);
}

#[test]
fn converter_light_minimum() {
    check_converter(Look::Light, "en", NARROW);
}

#[test]
fn converter_dark_minimum() {
    check_converter(Look::Dark, "en", NARROW);
}

#[test]
fn converter_spanish_light_normal() {
    check_converter(Look::Light, "es", WIDE);
}

#[test]
fn converter_spanish_light_minimum() {
    check_converter(Look::Light, "es", NARROW);
}

#[test]
fn languages_light_normal() {
    check_languages(Look::Light, "en", WIDE);
}

#[test]
fn languages_dark_normal() {
    check_languages(Look::Dark, "en", WIDE);
}

#[test]
fn languages_light_minimum() {
    check_languages(Look::Light, "en", NARROW);
}

#[test]
fn languages_dark_minimum() {
    check_languages(Look::Dark, "en", NARROW);
}

#[test]
fn languages_galician_light_normal() {
    check_languages(Look::Light, "gl", WIDE);
}

#[test]
fn languages_galician_dark_normal() {
    check_languages(Look::Dark, "gl", WIDE);
}
