//! Given/When/Then regression checks for lint standard v1 enforcement.
use std::process::Command;

#[test]
fn fixed_configuration_and_exception_guards() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given malformed lint inputs, when checked, then each violation is reported.
    let script = r#"
import pathlib
import runpy
import tempfile

checks = runpy.run_path('tools/lint/check_lints.py')
assert '[lint.per-file-ignores]' not in checks['TEXTS']['tools/lint/ruff.toml']
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    (root / 'tools/lint').mkdir(parents=True)
    source = root / 'sample.rs'
    source.write_text('#' + '[cfg_attr(any(unix, windows), allow(dead_code))]\nfn f() {}')
    faults = []
    checks['count_exceptions'](root, faults)
    assert any('allow attribute' in fault for fault in faults), faults
    source.write_text('#' + '[cfg_attr(any(unix, windows), expect(dead_code))]\nfn f() {}')
    faults = []
    counts = checks['count_exceptions'](root, faults)
    assert any('without reason' in fault for fault in faults), faults
    assert counts == {'sample.rs': 1}, counts
    source.write_text('#' + '[cfg_attr(unix, expect(dead_code, unused_variables, reason = "platform"))]')
    faults = []
    assert checks['count_exceptions'](root, faults) == {'sample.rs': 2}
    assert not faults, faults
    (root / 'sample.js').write_text('// NOL' + 'INTNEXTLINE\n// cppcheck-' + 'suppress example\n')
    assert checks['count_exceptions'](root, [])['sample.js'] == 2
    baseline = root / 'tools/lint/baseline.txt'
    for invalid in ['sample.rs nope', 'sample.rs 1\nsample.rs 1', 'sample.rs -1']:
        baseline.write_text(invalid)
        faults = []
        checks['check_r4'](root, {'sample.rs': 1}, faults)
        assert faults, invalid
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
