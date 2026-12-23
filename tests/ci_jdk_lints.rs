//! Offline regression checks for the release-runner JDK installer.

use std::process::Command;

#[test]
fn jdk_helper_has_no_lint_findings() {
    // Given the helper, when Ruff runs without a baseline, then all v1 rules pass.
    let output = Command::new("ruff")
        .args([
            "check",
            "--no-cache",
            "--config",
            "tools/lint/ruff.toml",
            "java/ci-jdk.py",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn jdk_installation_preserves_release_runner_behavior() {
    // Given local archives, when installed, then exports and version checks stay intact.
    let script = r#"
import hashlib
import io
import json
import os
import pathlib
import runpy
import subprocess
import tarfile
import tempfile
import zipfile
from unittest.mock import patch

for system, machine, suffix in [('Linux', 'x86_64', ''),
                                ('Darwin', 'arm64', ''),
                                ('Windows', 'AMD64', '.exe')]:
    payload = b'offline test executable'
    member = f'jdk-25/bin/java{suffix}'
    data = io.BytesIO()
    if system == 'Windows':
        with zipfile.ZipFile(data, 'w') as archive:
            archive.writestr(member, payload)
    else:
        with tarfile.open(fileobj=data, mode='w:gz') as archive:
            entry = tarfile.TarInfo(member)
            entry.size = len(payload)
            entry.mode = 0o755
            archive.addfile(entry, io.BytesIO(payload))
    packed = data.getvalue()
    for fault in ('none', 'checksum', 'scheme', 'version'):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            env_file = root / 'env'
            path_file = root / 'path'
            package = {'name': 'jdk.zip' if suffix else 'jdk.tar.gz',
                       'link': 'https://example.invalid/jdk?release=25#archive',
                       'checksum': hashlib.sha256(packed).hexdigest()}
            if fault == 'checksum':
                package['checksum'] = 'invalid'
            if fault == 'scheme':
                package['link'] = 'file:///jdk'
            requests = []
            def download(url, *, timeout):
                requests.append((url, timeout))
                if len(requests) == 1:
                    return io.BytesIO(json.dumps([{'binary': {'package': package}}]).encode())
                assert url == package['link'], url
                return io.BytesIO(packed)
            environment = {'RUNNER_TEMP': directory, 'GITHUB_ENV': str(env_file),
                           'GITHUB_PATH': str(path_file)}
            failure = subprocess.CalledProcessError(7, 'java') if fault == 'version' else None
            with patch.dict(os.environ, environment), \
                 patch('platform.system', return_value=system), \
                 patch('platform.machine', return_value=machine), \
                 patch('urllib.request.urlopen', side_effect=download), \
                 patch('subprocess.run', side_effect=failure) as run:
                try:
                    runpy.run_path('java/ci-jdk.py')
                except SystemExit as error:
                    assert fault in ('checksum', 'scheme'), (fault, error)
                    expected = ('JDK checksum mismatch' if fault == 'checksum'
                                else 'JDK download URL must use HTTPS')
                    assert error.code == expected
                    assert not env_file.exists() and not path_file.exists()
                    run.assert_not_called()
                    assert len(requests) == (1 if fault == 'scheme' else 2)
                    continue
                except subprocess.CalledProcessError as error:
                    assert fault == 'version' and error.returncode == 7
                else:
                    assert fault == 'none', fault
            home = root / 'sky-jdk/jdk-25'
            assert (home / f'bin/java{suffix}').read_bytes() == payload
            assert env_file.read_text() == f'JAVA_HOME={home}\n'
            assert path_file.read_text() == f'{home / "bin"}\n'
            assert len(requests) == 2 and requests[0][1] == 60 and requests[1][1] == 120
            args, keywords = run.call_args
            assert args[0][1:] == ['-version']
            assert keywords['executable'] == str(home / f'bin/java{suffix}')
            assert keywords['check'] is True
print('JDK installer: 12 offline platform and failure cases passed')
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
