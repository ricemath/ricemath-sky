//! Helper for tests that start another program.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Resolve Cargo's output directory using the same working directory as the package tests.
pub(crate) fn target_dir(root: &Path) -> PathBuf {
    let configured = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"));
    if configured.is_absolute() {
        configured
    } else {
        root.join(configured)
    }
}

/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        let _ = writeln!(std::io::stderr(), "SKIP: {program} is not installed");
    }
    starts
}
