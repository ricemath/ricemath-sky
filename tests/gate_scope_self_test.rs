//! Runs the self-test of `tools/gate_scope.py`: the review gate leaves out only the steps of the
//! languages that a change does not touch. The crate package has no tools/ folder, so the test
//! passes with a message when python3 or the script is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let out = match Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .output()
    {
        Ok(out) => out,
        Err(err) => {
            eprintln!("gate_scope self-test skipped: python3 is not available: {err}");
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{stdout}"
    );
    assert!(
        stdout.contains("gate_scope self-test: ok"),
        "unexpected output: {stdout}"
    );
}
