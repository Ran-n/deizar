/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:53:25.310187
+ Revised: 	2026/12/22 20:14:45.154957
*/

//! The colour tokens of `ui/shared/ui/theme.slint`, read from that file, so a check names a token and never
//! a copied hex value. Also the colour of a captured pixel and the WCAG contrast between two colours.

use std::collections::HashMap;

use deizar_desktop::test_window::Capture;

/// How far a channel may be from a token and still show it (anti-aliased text never reaches it exactly).
const TOLERANCE: u8 = 8;

/// The two looks every screen is checked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Light,
    Dark,
}

impl Look {
    /// The value of the setting that picks this look.
    pub fn setting(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// An opaque colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// `#rrggbb`.
    fn hex(text: &str) -> Self {
        let channel = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
        Self(channel(1), channel(3), channel(5))
    }

    /// The WCAG contrast ratio between two colours (1 to 21).
    pub fn contrast(self, other: Self) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn luminance(self) -> f64 {
        let linear = |channel: u8| {
            let value = f64::from(channel) / 255.0;
            if value <= 0.03928 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(self.0) + 0.7152 * linear(self.1) + 0.0722 * linear(self.2)
    }
}

/// How many pixels of `capture` show `colour` (within `TOLERANCE` per channel).
pub fn count_of(capture: &Capture, colour: Rgb) -> usize {
    let near = |channel: u8, wanted: u8| channel.abs_diff(wanted) <= TOLERANCE;
    capture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| near(pixel[0], colour.0) && near(pixel[1], colour.1) && near(pixel[2], colour.2))
        .count()
}

/// Every opaque colour token, light and dark.
pub struct Theme {
    tokens: HashMap<String, (Rgb, Rgb)>,
}

impl Theme {
    /// Reads the tokens from `theme.slint`; a file without them is a broken checkout, so it panics.
    pub fn load() -> Self {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/shared/ui/theme.slint");
        let source = std::fs::read_to_string(path).unwrap();
        let mut tokens = HashMap::new();
        for line in source.lines() {
            let Some(rest) = line.trim().strip_prefix("out property <color> ") else { continue };
            let Some((name, value)) = rest.split_once(": dark ? ") else { continue };
            let Some((dark, light)) = value.trim_end_matches(';').split_once(" : ") else { continue };
            // only opaque colours; shadows carry an alpha and never show as themselves
            if dark.len() == 7 && light.len() == 7 {
                tokens.insert(name.to_owned(), (Rgb::hex(dark), Rgb::hex(light)));
            }
        }
        assert!(tokens.len() > 15, "theme.slint's colours weren't found at {path}");
        Self { tokens }
    }

    /// The colour of token `name` in `look`.
    pub fn get(&self, name: &str, look: Look) -> Rgb {
        let (dark, light) = self.tokens[name];
        match look {
            Look::Dark => dark,
            Look::Light => light,
        }
    }
}
