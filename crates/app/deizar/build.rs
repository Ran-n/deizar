/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:54:40.176244
+ Revised: 	2026/12/22 18:54:40.176244
*/

//! Gives the Windows exe its icon, which Explorer, the Start menu and the uninstall entry show, and
//! its details: the name Task Manager shows, the company and the product (the version comes from Cargo).

/// The repository's assets/ folder holds it (DEIZAR_REPO is set in .cargo/config.toml).
const ICON: &str = concat!(env!("DEIZAR_REPO"), "/assets/logo.ico");

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    // a build without its icon is broken, so a failure stops the build
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .set("FileDescription", "Deizar")
            .set("ProductName", "Deizar")
            .set("CompanyName", "Breren")
            .set("LegalCopyright", "© 2026 Ran#. PayBack License (PBL) v2.0")
            .compile()
            .unwrap_or_else(|error| panic!("could not embed {ICON} in the exe: {error}"));
    }
}
