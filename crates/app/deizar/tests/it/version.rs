/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:00:34.518892
+ Revised: 	2026/12/22 19:44:18.139991
*/

//! `deizar --version`: the built exe prints `Deizar <version>` on its own line, to stdout, and exits.

use std::process::Command;

#[test]
fn version_prints_the_name_and_the_version_and_exits() {
    let output = Command::new(env!("CARGO_BIN_EXE_deizar")).arg("--version").output().expect("the exe starts");
    assert!(output.status.success(), "exit: {:?}", output.status);
    assert_eq!(String::from_utf8_lossy(&output.stdout), format!("Deizar {}\n", env!("CARGO_PKG_VERSION")));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
}
