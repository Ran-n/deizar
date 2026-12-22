/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:36.116877
+ Revised: 	2026/12/22 19:44:18.263256
*/

//! The layering of the workspace (docs/design-decisions.md D1 and D4), checked on `cargo metadata`: the
//! model never uses the UI or the app, the platform never uses the UI, the feature screens never use each
//! other, and only `ui/shared` compiles Slint.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// The UI crates every feature screen may share: the window kit, the texts and the Slint window.
const SHARED_UI: [&str; 3] = ["deizar-ui-shared", "deizar-ui-texts", "deizar-ui-workspace"];

/// One workspace crate as `cargo metadata` describes it.
struct Package {
    /// its folder under `crates/`: `model`, `platform`, `ui`, `app` or `tools`
    layer: String,
    /// the workspace crates it uses, outside its tests
    uses: BTreeSet<String>,
    /// every crate it names as a dependency, of any kind (build scripts included)
    names: BTreeSet<String>,
}

type Workspace = BTreeMap<String, Package>;

fn layer_of(manifest_path: &str) -> String {
    let path = manifest_path.replace('\\', "/");
    path.split("/crates/").nth(1).and_then(|rest| rest.split('/').next()).unwrap_or_default().to_owned()
}

fn workspace() -> Workspace {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).expect("cargo metadata answers JSON");
    let packages: Vec<&serde_json::Value> = metadata["packages"].as_array().into_iter().flatten().collect();
    let members: BTreeSet<&str> = packages.iter().filter_map(|package| package["name"].as_str()).collect();
    packages
        .iter()
        .map(|package| {
            let dependencies: Vec<&serde_json::Value> =
                package["dependencies"].as_array().into_iter().flatten().collect();
            let names = dependencies.iter().filter_map(|d| d["name"].as_str()).map(str::to_owned).collect();
            let uses = dependencies
                .iter()
                .filter(|d| d["kind"].as_str() != Some("dev"))
                .filter_map(|d| d["name"].as_str())
                .filter(|name| members.contains(name))
                .map(str::to_owned)
                .collect();
            let layer = layer_of(package["manifest_path"].as_str().unwrap_or_default());
            (package["name"].as_str().unwrap_or_default().to_owned(), Package { layer, uses, names })
        })
        .collect()
}

/// Each `crate → used` where a crate of `layer` uses a crate `forbidden` names.
fn breaks(packages: &Workspace, layer: &str, forbidden: impl Fn(&str) -> bool) -> Vec<String> {
    packages
        .iter()
        .filter(|(_, package)| package.layer == layer)
        .flat_map(|(name, package)| {
            package.uses.iter().filter(|used| forbidden(used)).map(move |used| format!("{name} → {used}"))
        })
        .collect()
}

fn is_ui_or_app(packages: &Workspace, name: &str) -> bool {
    packages.get(name).is_some_and(|package| package.layer == "ui" || package.layer == "app")
}

#[test]
fn the_model_uses_neither_the_ui_nor_the_app() {
    let packages = workspace();
    let found = breaks(&packages, "model", |used| is_ui_or_app(&packages, used));
    assert!(found.is_empty(), "model crates use no UI or app crate:\n{}", found.join("\n"));
}

#[test]
fn the_platform_never_uses_the_ui_or_the_app() {
    let packages = workspace();
    let found = breaks(&packages, "platform", |used| is_ui_or_app(&packages, used));
    assert!(found.is_empty(), "platform crates never use the UI:\n{}", found.join("\n"));
}

#[test]
fn the_feature_screens_never_use_each_other() {
    let packages = workspace();
    let features: BTreeSet<&str> = packages
        .iter()
        .filter(|(name, package)| package.layer == "ui" && !SHARED_UI.contains(&name.as_str()))
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(features.len() >= 4, "home, settings, about and update are screens: {features:?}");
    let found: Vec<String> = features
        .iter()
        .flat_map(|feature| {
            let used = &packages[*feature].uses;
            used.iter()
                .filter(|other| features.contains(other.as_str()))
                .map(move |other| format!("{feature} → {other}"))
        })
        .collect();
    assert!(found.is_empty(), "a feature screen uses only the shared UI crates:\n{}", found.join("\n"));
}

#[test]
fn only_the_shared_ui_compiles_slint() {
    let packages = workspace();
    let compilers: Vec<&str> = packages
        .iter()
        .filter(|(_, package)| package.names.contains("slint-build"))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(compilers, ["deizar-ui-shared"], "Slint is compiled once, in ui/shared");
}
