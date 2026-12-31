//! Given/When/Then regressions for the language gap checker and per-language storage.

use std::path::Path;
use std::process::Command;

fn check(arguments: &[&str]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = root.join("tools/check_language_functions.py");
    if !tool.is_file() {
        // The published crate does not include repository tools.
        assert!(!root.join(".git").exists(), "language checker is missing");
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .args(arguments)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn language_gap_storage_and_merge_regressions() {
    // Given temporary language lists, when the checker self-tests, then it proves selective
    // shrinking writes, strict errors, and conflict-free merges between two languages.
    check(&["--self-test"]);
}

#[test]
fn language_function_parity() {
    // Given the C header and language sources, when checked, then every gap or exception is valid.
    check(&[]);
}
