//! NOTICE copies: the Go copy, the npm package and the C archive carry the root NOTICE,
//! and the NOTICE names libm as MIT only with a licence section.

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

#[test]
fn notice_has_libm_mit_and_its_section() {
    let notice = read("NOTICE");
    assert!(notice.contains("libm (Rust crate), version 0.2.16, MIT"));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
}
