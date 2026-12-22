/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.389009
+ Revised: 	2026/12/22 20:33:44.389009
*/

//! `deizar-datagen <geonames> <cldr> <tz> <flags> <repository>`: builds the place catalogue from the
//! downloaded sources and writes it into the repository (see the library's documentation and
//! docs/development.md, "Place data").

use std::path::PathBuf;
use std::process::ExitCode;

use deizar_datagen::{Sources, build, write};

const USAGE: &str = "usage: deizar-datagen <geonames folder> <cldr folder> <tz folder> <flags folder> <repository>";

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [geonames, cldr, tz, flags, repository] = arguments.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let sources = Sources { geonames: geonames.clone(), cldr: cldr.clone(), tz: tz.clone(), flags: flags.clone() };
    match run(&sources, repository) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("deizar-datagen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(sources: &Sources, repository: &std::path::Path) -> Result<(), String> {
    let catalogue = build(sources)?;
    catalogue.notes.iter().for_each(|note| println!("note: {note}"));
    let data = repository.join("crates/model/places/data");
    let flags = repository.join("crates/ui/shared/flags");
    write::write_all(&catalogue, &sources.flags, &data, &flags)?;
    println!(
        "{} countries, {} cities written to {}",
        catalogue.countries.len(),
        catalogue.cities.len(),
        data.display()
    );
    Ok(())
}
