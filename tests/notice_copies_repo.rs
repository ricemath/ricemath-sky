//! Repository-only NOTICE copy checks: the Go copy equals the root NOTICE, and the npm
//! package and C archive ship NOTICE. These paths are not in the crate package, so this
//! file is excluded from the package in Cargo.toml.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

#[test]
fn go_notice_equals_root_notice() {
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

#[test]
fn npm_and_c_archive_ship_notice() {
    assert!(read("wasm/build-npm.sh").contains("NOTICE"));
    assert!(read("wasm/js/package.json").contains("\"NOTICE\""));
    assert!(read(".github/workflows/c-release.yml").contains("NOTICE"));
}
