//! Given/When/Then checks for validation report lint clearance.

#[test]
fn validation_report_has_no_lint_exceptions() {
    // Given the report source, when inspected, then the three lint exceptions are absent.
    let source = include_str!("../examples/validation_report.rs");
    assert!(!source.contains("#[expect"));
}

#[test]
fn validation_report_leaves_the_baseline() {
    // Given the baseline, when the report count is checked, then its entry is gone.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let baseline = String::from_utf8(shown.stdout).unwrap();
    assert!(!baseline.contains("examples/validation_report.rs"));
}
