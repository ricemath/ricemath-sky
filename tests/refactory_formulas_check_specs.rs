//! Given/When/Then checks for the formulas.py and `check_specs.py` lint clearance.

use std::fs;
use std::process::{Command, Output};

mod tool_present;

#[test]
fn cleared_files_leave_the_lint_baselines() {
    // Given the two cleared files, when the baselines are read, then neither file is listed
    // and the validation report has also left the Rust baseline.
    let ruff_baseline = fs::read_to_string("tools/lint/ruff-baseline.toml").unwrap();
    assert!(!ruff_baseline.contains("tools/oracle/formulas.py"));
    assert!(!ruff_baseline.contains("tools/check_specs.py"));
    let shown = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .output()
        .unwrap();
    assert!(shown.status.success());
    let rust_baseline = String::from_utf8(shown.stdout).unwrap();
    assert!(!rust_baseline.contains("formulas.py"));
    assert!(!rust_baseline.contains("check_specs.py"));
    assert!(!rust_baseline.contains("examples/validation_report.rs"));
    for path in ["tools/oracle/formulas.py", "tools/check_specs.py"] {
        let source = fs::read_to_string(path).unwrap();
        assert!(!source.contains("#[expect"), "{path}");
    }
}

#[test]
fn cleared_files_pass_ruff_standard_v1() {
    // Given Ruff on PATH and an unusable cache, when strict Ruff runs, then it passes.
    let Some(output) = run_ruff(
        Command::new("ruff")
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
            ),
    ) else {
        return;
    };
    assert!(
        output.status.success(),
        "ruff exited with {}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_ruff(command: &mut Command) -> Option<Output> {
    match command.output() {
        Ok(output) => Some(output),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Like check_r5, leave tool availability to the gate's prerequisite check.
            eprintln!("SKIPPED: ruff is not on PATH; tools/gate.sh requires it");
            None
        }
        Err(error) => panic!("could not run ruff: {error}"),
    }
}

#[test]
fn cleared_files_test_handles_missing_ruff() {
    if Command::new("python3").arg("--version").output().is_err() {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given no executables on PATH, when R5's Ruff launcher runs, then it reports no output.
    // Clear PATH inside the host interpreter instead of restarting a foreign test binary.
    let script = r"
import os
import pathlib
import runpy
checks = runpy.run_path('tools/lint/check_lints.py')
os.environ['PATH'] = ''
root = pathlib.Path.cwd()
assert checks['run_ruff'](root, ['tools/check_specs.py']) is None
faults = []
checks['check_r5'](root, faults)
assert not faults, faults
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "missing Ruff must be handled without failure:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn lint_checker_does_not_require_a_writable_ruff_cache() {
    if Command::new("python3").arg("--version").output().is_err() {
        println!("SKIP: python3 cannot start");
        return;
    }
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
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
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
