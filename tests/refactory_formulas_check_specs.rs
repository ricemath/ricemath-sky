//! Given/When/Then checks for the formulas.py and `check_specs.py` lint clearance.

use std::fs;
use std::process::Command;

#[test]
fn cleared_files_leave_the_lint_baselines() {
    // Given the two cleared files, when the baselines are read, then neither file is listed
    // and the unrelated Rust count is unchanged.
    let ruff_baseline = fs::read_to_string("tools/lint/ruff-baseline.toml").unwrap();
    assert!(!ruff_baseline.contains("tools/oracle/formulas.py"));
    assert!(!ruff_baseline.contains("tools/check_specs.py"));
    let rust_baseline = fs::read_to_string("tools/lint/baseline.txt").unwrap();
    assert!(!rust_baseline.contains("formulas.py"));
    assert!(!rust_baseline.contains("check_specs.py"));
    assert!(rust_baseline.contains("examples/validation_report.rs 3"));
    for path in ["tools/oracle/formulas.py", "tools/check_specs.py"] {
        let source = fs::read_to_string(path).unwrap();
        assert!(!source.contains("#[expect"), "{path}");
    }
}

#[test]
fn cleared_files_pass_ruff_standard_v1() {
    // Given formulas.py and check_specs.py, when ruff runs on the strict config, then it passes.
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "tools/oracle/formulas.py",
            "tools/check_specs.py",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "ruff exited with {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
