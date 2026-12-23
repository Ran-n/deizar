/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:14:44.293513
+ Revised: 	2026/12/23 23:11:24.275997
*/

//! What a run starts with: the saved look, the language and the window's size, written as the run's
//! `settings.toml` before the app starts.

/// What a run starts with: the saved look and language, and the window's size (logical pixels) if the run
/// needs one other than the default.
#[derive(Clone, Copy)]
pub struct Setup {
    pub theme: &'static str,
    pub language: &'static str,
    pub size: Option<(u32, u32)>,
    /// the window is on the screen, not cloaked (only the real-input group and a test of the cloak need it)
    pub shown: bool,
    /// the converter is open at 09:30 on the second clock, a place with a long name
    pub converting: bool,
}

impl Setup {
    /// The look and language of a run, with the default size.
    pub const fn new(theme: &'static str, language: &'static str) -> Self {
        Self { theme, language, size: None, shown: false, converting: false }
    }

    /// The same run with its window on the screen.
    pub const fn shown(self) -> Self {
        Self { shown: true, ..self }
    }

    /// The same run with two clocks and the converter open.
    pub const fn converting(self) -> Self {
        Self { converting: true, ..self }
    }

    /// The same run in a window of `width` × `height` logical pixels.
    pub const fn sized(self, width: u32, height: u32) -> Self {
        Self { size: Some((width, height)), ..self }
    }

    /// The `settings.toml` this run starts from: the look, the language and the window's place and size.
    pub fn settings_text(self) -> String {
        let mut text = format!("format = 1\nlanguage = \"{}\"\ntheme = \"{}\"\n", self.language, self.theme);
        if self.converting {
            text += "board_set_up = true\n";
        }
        if let Some((width, height)) = self.size {
            text += &format!("\n[window]\nx = 100\ny = 100\nwidth = {width}\nheight = {height}\n");
        }
        if self.converting {
            text += "\n[converter]\nreference = 1\ntime = \"2026-07-15T09:30\"\n";
            text += "\n[[place]]\ncountry = \"US\"\n\n[[place]]\ncountry = \"AE\"\n";
        }
        text
    }
}
