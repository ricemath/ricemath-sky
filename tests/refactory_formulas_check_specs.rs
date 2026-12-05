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
    // Given Ruff on PATH and an unusable cache, when strict Ruff runs, then it passes.
    let output = Command::new("ruff")
        .args([
            "check",
            "--no-cache",
            "--config",
            "tools/lint/ruff.toml",
            "tools/oracle/formulas.py",
            "tools/check_specs.py",
        ])
        .env(
            "RUFF_CACHE_DIR",
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
        )
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Like check_r5, leave tool availability to the gate's prerequisite check.
            eprintln!("SKIPPED: ruff is not on PATH; tools/gate.sh requires it");
            return;
        }
        Err(error) => panic!("could not run ruff: {error}"),
    };
    assert!(
        output.status.success(),
        "ruff exited with {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn cleared_files_test_handles_missing_ruff() {
    // Given no executables on PATH, when the Ruff test runs, then it reports the missing tool.
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "cleared_files_pass_ruff_standard_v1",
            "--nocapture",
        ])
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Ruff test failed without Ruff:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("ruff is not on PATH"));
}

#[test]
fn lint_checker_does_not_require_a_writable_ruff_cache() {
    // Given a cache path that is a regular file, when R5 checks the strict baseline,
    // then it passes without attempting to create a cache directory.
    let script = r"
import pathlib
import runpy
checks = runpy.run_path('tools/lint/check_lints.py')
faults = []
checks['check_r5'](pathlib.Path.cwd(), faults)
assert not faults, faults
";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .env("RUFF_CACHE_DIR", root.join("Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "lint checker exited with {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn gate_python_lint_does_not_require_a_writable_ruff_cache() {
    // Given a cache path that is a regular file, when the gate's Python tool lint runs,
    // then it checks the sources successfully without creating a cache directory.
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    let commands: Vec<_> = gate
        .lines()
        .filter(|line| line.starts_with("ruff check "))
        .collect();
    assert_ne!(commands.len(), 0);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for command in commands {
        let output = Command::new("bash")
            .args(["-c", command])
            .current_dir(root)
            .env("RUFF_CACHE_DIR", root.join("Cargo.toml"))
            .output()
            .unwrap();
        if output.status.code() == Some(127) {
            assert!(String::from_utf8_lossy(&output.stderr).contains("ruff: command not found"));
            eprintln!("SKIPPED: ruff is not on PATH; tools/gate.sh requires it");
            return;
        }
        assert!(
            output.status.success(),
            "gate Python lint failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
