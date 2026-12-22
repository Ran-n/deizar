/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.612484
+ Revised: 	2026/12/10 11:31:37.612484
*/

//! The interface languages: which there are, their codes, and the one Windows is set to. They live
//! here because the saved settings name the language picked; what each language's texts say is in
//! `deizar-ui-texts`.

use serde::{Deserialize, Serialize};

/// An interface language. Its code (the serde name) is also its folder under `lang/` and the value
/// saved in `settings.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "gl")]
    Galician,
}

/// Every language, in the order the language picker lists them.
pub const LANGUAGES: [Language; 3] = [Language::English, Language::Spanish, Language::Galician];

impl Language {
    /// The locale code, which is also the folder name under `lang/` and the serde name above (a test
    /// checks they agree).
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::Galician => "gl",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        LANGUAGES.into_iter().find(|language| language.code() == code)
    }

    /// The language Windows is set to (`gl`, `gl-ES`, `es-MX`, …) when the app has it, English
    /// otherwise. Only the part before the first `-` counts, so every region of a language is it.
    pub fn from_locale(locale: Option<&str>) -> Self {
        let primary = locale.and_then(|locale| locale.split(['-', '_']).next()).unwrap_or_default();
        Self::from_code(&primary.to_ascii_lowercase()).unwrap_or(Self::English)
    }

    pub fn from_system() -> Self {
        Self::from_locale(sys_locale::get_locale().as_deref())
    }

    /// The language's place in [`LANGUAGES`].
    pub fn index(self) -> usize {
        LANGUAGES.iter().position(|language| *language == self).unwrap_or_default()
    }
}

/// The region of Windows' locale, upper case: `ES` from `gl-ES`, `MX` from `es_MX`; `None` for a
/// locale without one.
pub fn region_from_locale(locale: Option<&str>) -> Option<String> {
    let region = locale?
        .split(['-', '_'])
        .skip(1)
        .find(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()))?;
    Some(region.to_ascii_uppercase())
}

pub fn system_region() -> Option<String> {
    region_from_locale(sys_locale::get_locale().as_deref())
}
