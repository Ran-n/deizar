/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.528954
+ Revised: 	2026/12/22 20:33:44.528954
*/

//! Writes the catalogue as the app reads it: tab-separated, one row per line, a header line first,
//! coordinates to two decimals (about a kilometre, plenty for sunrise and sunset). Only the flags of
//! the countries kept are copied.

use std::fmt::Write as _;
use std::path::Path;

use crate::{Catalogue, LANGUAGES};

pub fn countries_tsv(catalogue: &Catalogue) -> String {
    let mut text = format!("code\tzone\tlatitude\tlongitude\t{}\n", LANGUAGES.join("\t"));
    for row in &catalogue.countries {
        let _ = writeln!(
            text,
            "{}\t{}\t{:.2}\t{:.2}\t{}",
            row.code,
            row.zone,
            row.latitude,
            row.longitude,
            row.names.join("\t")
        );
    }
    text
}

pub fn cities_tsv(catalogue: &Catalogue) -> String {
    let mut text = "name\tcountry\tzone\tlatitude\tlongitude\tpopulation\taliases\n".to_owned();
    for row in &catalogue.cities {
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}",
            row.name,
            row.country,
            row.zone,
            row.latitude,
            row.longitude,
            row.population,
            row.aliases.join("|")
        );
    }
    text
}

fn fail(path: &Path, error: &std::io::Error) -> String {
    format!("could not write {}: {error}", path.display())
}

/// Writes both tables into `data` and the kept countries' flags (lower-case names) into `flags_out`,
/// after removing the flags already there.
pub fn write_all(catalogue: &Catalogue, flags_in: &Path, data: &Path, flags_out: &Path) -> Result<(), String> {
    std::fs::create_dir_all(data).map_err(|error| fail(data, &error))?;
    std::fs::write(data.join("countries.tsv"), countries_tsv(catalogue)).map_err(|error| fail(data, &error))?;
    std::fs::write(data.join("cities.tsv"), cities_tsv(catalogue)).map_err(|error| fail(data, &error))?;
    if flags_out.exists() {
        std::fs::remove_dir_all(flags_out).map_err(|error| fail(flags_out, &error))?;
    }
    std::fs::create_dir_all(flags_out).map_err(|error| fail(flags_out, &error))?;
    for row in &catalogue.countries {
        let name = format!("{}.svg", row.code.to_lowercase());
        std::fs::copy(flags_in.join(&name), flags_out.join(&name))
            .map_err(|error| fail(&flags_out.join(&name), &error))?;
    }
    Ok(())
}
