/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:43.946398
+ Revised: 	2026/12/22 20:33:43.946398
*/

//! What one clock shows the time of: a country (its capital's zone) or a city. Saved by name, not by
//! its row in the catalogue, so a newer catalogue still finds it (`deizar-board`).

use deizar_config::{Language, SavedPlace};

use crate::{Catalogue, City, Country};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// a row of `Catalogue::countries`
    Country(usize),
    /// a row of `Catalogue::cities`
    City(usize),
}

/// The parts of a place a clock needs, looked up once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Where<'a> {
    pub country: &'a Country,
    /// none for the country itself
    pub city: Option<&'a City>,
    pub zone: &'a str,
    pub latitude: f64,
    pub longitude: f64,
}

impl Place {
    /// Its parts; `None` for a row the catalogue doesn't have.
    pub fn resolve(self, catalogue: &Catalogue) -> Option<Where<'_>> {
        match self {
            Self::Country(index) => {
                let country = catalogue.countries.get(index)?;
                Some(Where {
                    country,
                    city: None,
                    zone: &country.zone,
                    latitude: country.latitude,
                    longitude: country.longitude,
                })
            }
            Self::City(index) => {
                let city = catalogue.cities.get(index)?;
                let country = catalogue.country(&city.country)?;
                Some(Where {
                    country,
                    city: Some(city),
                    zone: &city.zone,
                    latitude: city.latitude,
                    longitude: city.longitude,
                })
            }
        }
    }

    /// The name a clock is labelled with: the country's in `language`, or the city's.
    pub fn label(self, catalogue: &Catalogue, language: Language) -> String {
        match self.resolve(catalogue) {
            Some(Where { city: Some(city), .. }) => city.name.clone(),
            Some(Where { country, .. }) => country.name(language).to_owned(),
            None => String::new(),
        }
    }

    pub fn to_saved(self, catalogue: &Catalogue) -> Option<SavedPlace> {
        let parts = self.resolve(catalogue)?;
        Some(SavedPlace {
            country: parts.country.code.clone(),
            city: parts.city.map(|city| city.name.clone()),
            zone: parts.city.map(|city| city.zone.clone()),
        })
    }

    /// The place a saved one names; `None` when this catalogue has no such country or city.
    pub fn from_saved(saved: &SavedPlace, catalogue: &Catalogue) -> Option<Self> {
        match &saved.city {
            None => catalogue.country_index(&saved.country).map(Self::Country),
            Some(name) => catalogue.city_index(&saved.country, name, saved.zone.as_deref()).map(Self::City),
        }
    }
}
