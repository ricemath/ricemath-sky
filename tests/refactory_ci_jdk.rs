//! Given/When/Then regression checks for the release JDK lint coverage.

use std::fs;
use std::process::Command;

mod tool_present;

#[test]
fn ci_jdk_keeps_only_the_documented_subprocess_exception() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    if !tool_present::tool_present("ruff", "--version") {
        return;
    }
    // Given the installer, when baseline pairs are checked, then its sole exception is verified.
    let script = r#"
import json
import pathlib
import runpy
import subprocess

checks = runpy.run_path('tools/lint/check_lints.py')
root = pathlib.Path.cwd()
source = root / 'java/ci-jdk.py'
result = subprocess.run(['ruff', 'check', '--no-cache', '--config',
                         'tools/lint/ruff.toml', '--output-format', 'json', str(source)],
                        capture_output=True, text=True, check=False)
assert result.returncode == 1, result
assert [finding['code'] for finding in json.loads(result.stdout)] == ['S603']
baseline = (root / 'tools/lint/ruff-baseline.toml').read_text()
assert '"java/ci-jdk.py" = ["S603"]' in baseline
for reason in ['checksum', 'run time', 'no shell']:
    assert reason in baseline, reason
faults = []
checks['check_r5'](root, faults)
assert not faults, faults
original = checks['check_r5'].__globals__['run_ruff']
def no_findings(directory, paths):
    assert 'java/ci-jdk.py' in paths, paths
    return subprocess.CompletedProcess([], 0, '[]', '')
checks['check_r5'].__globals__['run_ruff'] = no_findings
faults = []
checks['check_r5'](root, faults)
assert any('pairs differ' in fault for fault in faults), faults
checks['check_r5'].__globals__['run_ruff'] = original
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn gate_checks_the_release_jdk_installer() {
    // Given the gate, when its baseline Ruff command is read, then the installer is an input.
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    let ruff = gate
        .lines()
        .find(|line| {
            line.starts_with("ruff check --no-cache --config tools/lint/ruff-baseline.toml")
        })
        .unwrap();
    assert!(ruff.split_whitespace().any(|word| word == "java/ci-jdk.py"));
}
