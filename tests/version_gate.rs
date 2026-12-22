//! Given/When/Then check of the gate step that compares the Python and crate versions.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const STEP: &str = "step \"Python package version equals the crate version\"\n";

fn run_step(folder: &Path) -> Output {
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    let rest = gate.split_once(STEP).expect("gate has the version step").1;
    let script = rest.split_once("\nstep \"").expect("a step follows").0;
    Command::new("bash")
        .args(["-euo", "pipefail", "-c", script])
        .current_dir(folder)
        .output()
        .unwrap()
}

#[test]
fn gate_step_passes_equal_versions_and_fails_different_ones() {
    if Command::new("python3").arg("--version").output().is_err() {
        println!("SKIP: python3 cannot start");
        return;
    }
    let real = run_step(Path::new("."));
    assert!(real.status.success(), "{real:?}");

    // Given a python/pyproject.toml whose version differs from the root Cargo.toml.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("version_gate");
    fs::create_dir_all(folder.join("python")).unwrap();
    let manifest = "[package]\nversion = \"2.0.0\"\n";
    fs::write(folder.join("Cargo.toml"), manifest).unwrap();
    let project = "[project]\nversion = \"2.0.1\"\n";
    fs::write(folder.join("python/pyproject.toml"), project).unwrap();

    // When the gate step runs, then it fails and names both versions.
    let result = run_step(&folder);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(
        error.contains("version 2.0.1 differs from Cargo.toml version 2.0.0"),
        "{error}"
    );
}
