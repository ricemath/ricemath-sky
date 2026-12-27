//! NOTICE in the crate package: the NOTICE names libm as MIT only, with its licence section.
//! The repository-only copy checks are in `tests/notice_copies_repo.rs`.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

#[test]
fn notice_has_libm_mit_and_its_section() {
    let notice = read("NOTICE");
    assert!(notice.contains("libm (Rust crate), version 0.2.16, MIT"));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
}
