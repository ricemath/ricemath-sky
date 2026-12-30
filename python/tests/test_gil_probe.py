# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

# isort: split
from gil_probe import compare

import pyrmathsky as sky

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_gil_state() -> None:
    """Run the probe in a fresh process; show its stderr when it fails."""
    package_folder = str(Path(sky.__file__).resolve().parents[1])
    env = os.environ | {"PYTHONPATH": package_folder}
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    before, after = json.loads(done.stdout)
    assert compare(
        before=before, after=after, free_threaded=bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    )


def test_compare_rejects_wrong_pairs() -> None:
    """A changed state, or a lock on a free-threaded Python, fails."""
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=True, after=False, free_threaded=False)
    assert not compare(before=True, after=True, free_threaded=True)
