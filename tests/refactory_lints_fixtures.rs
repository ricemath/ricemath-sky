//! Given/When/Then regression checks for the lint and fixture checker cleanup.

use std::fs;
use std::process::Command;

#[test]
fn cleared_findings_leave_the_ruff_baseline() {
    // Given the cleanup, when the baseline is read, then only the subprocess finding remains.
    let baseline = fs::read_to_string("tools/lint/ruff-baseline.toml").unwrap();
    assert!(!baseline.contains("tools/check_fixtures.py"));
    for line in baseline
        .lines()
        .filter(|line| line.contains("tools/lint/check_lints.py"))
    {
        assert_eq!(line, "\"tools/lint/check_lints.py\" = [\"S603\"]");
    }
}

#[test]
fn fixture_checker_preserves_diagnostics() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    // Given valid and damaged manifests, when checked, then success and each fault stay observable.
    let script = r"
import contextlib
import hashlib
import io
import pathlib
import runpy
import tempfile

checks = runpy.run_path('tools/check_fixtures.py')
main = checks['main']
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    fix = root / 'tests/fixtures'
    fix.mkdir(parents=True)
    main.__globals__.update(ROOT=root, FIX=fix, NEEDED=['generator.py'])
    generator = root / 'generator.py'
    generator.write_bytes(b'generator')
    fixture = fix / 'values.tsv'
    data = (checks['HEADER'] + 'test\ncolumn\nvalue\n').encode()
    fixture.write_bytes(data)
    manifest = fix / 'MANIFEST'
    entries = [f'{hashlib.sha256(data).hexdigest()} 1 tests/fixtures/values.tsv',
               f'{hashlib.sha256(generator.read_bytes()).hexdigest()} - generator.py']
    manifest.write_text('# manifest\n\n' + '\n'.join(entries))
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        main()
    assert out.getvalue() == 'check_fixtures: 2 files match tests/fixtures/MANIFEST\n'
    fixture.write_bytes(b'column\n')
    (fix / 'extra.tsv').write_bytes(b'')
    manifest.write_text(entries[0] + '\n' + '0 - missing.py\n')
    err = io.StringIO()
    with contextlib.redirect_stderr(err):
        try:
            main()
        except SystemExit as error:
            assert error.code == 1
        else:
            raise AssertionError('damaged fixture accepted')
    assert err.getvalue().splitlines() == [
        'check_fixtures: tests/fixtures/values.tsv: sha256 differs from MANIFEST (hand edit, or generator not run)',
        'check_fixtures: tests/fixtures/values.tsv: first line is not the generator header',
        'check_fixtures: tests/fixtures/values.tsv: 0 data rows, MANIFEST says 1',
        'check_fixtures: missing.py: listed in MANIFEST but missing',
        'check_fixtures: tests/fixtures/extra.tsv: not listed in tests/fixtures/MANIFEST',
        'check_fixtures: generator.py: must be listed in tests/fixtures/MANIFEST',
    ], err.getvalue()
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
