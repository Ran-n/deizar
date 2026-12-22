/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 20:33:44.959118
+ Revised: 	2026/12/22 20:33:44.959118
*/

//! Compiles the Slint UI with its bundled translations, and lists the flags for `flags.rs`.

use std::fmt::Write as _;
use std::path::Path;

use slint_build::{CompilerConfiguration, DefaultTranslationContext};

fn main() {
    compile_ui();
    list_flags();
}

fn compile_ui() {
    // Translations live in lang/<code>/LC_MESSAGES/deizar-ui-shared.po and are bundled into the exe.
    // No per-component context, so each English string is translated once wherever it appears.
    // Debug builds (tests, coverage) keep element ids, which the UI tests find elements by.
    let debug = std::env::var("PROFILE").is_ok_and(|profile| profile == "debug");
    let config = CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_bundled_translations("lang")
        .with_default_translation_context(DefaultTranslationContext::None)
        .with_debug_info(debug);
    slint_build::compile_with_config("ui/app-window.slint", config).expect("Slint UI failed to compile");
}

/// Writes `$OUT_DIR/flags.rs`: one `("es", include_bytes!(…))` entry per file in flags/, sorted by code.
fn list_flags() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("flags");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut codes: Vec<String> = std::fs::read_dir(&folder)
        .expect("the flags folder is readable")
        .map(|entry| entry.expect("a flag file is readable").file_name().to_string_lossy().into_owned())
        .filter_map(|name| name.strip_suffix(".svg").map(str::to_owned))
        .collect();
    codes.sort();
    let mut table = String::from("pub(crate) static FLAGS: &[(&str, &[u8])] = &[\n");
    for code in codes {
        let path = folder.join(format!("{code}.svg"));
        let _ = writeln!(table, "    ({code:?}, include_bytes!({:?})),", path.display().to_string());
    }
    table.push_str("];\n");
    let out = Path::new(&std::env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("flags.rs");
    std::fs::write(out, table).expect("flags.rs can be written");
}
