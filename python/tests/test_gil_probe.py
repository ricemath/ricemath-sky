# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

# isort: split
import pytest

import pyrmathsky as sky

from .gil_probe import compare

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
    if done.returncode != 0:
        pytest.fail(done.stderr)
    before, after = json.loads(done.stdout)
    free_threaded = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    if not compare(before=before, after=after, free_threaded=free_threaded):
        pytest.fail(f"GIL state changed or on: {before} -> {after}")


def test_compare_rejects_wrong_pairs() -> None:
    """A changed state, or a lock on a free-threaded Python, fails."""
    good = [(True, True, False), (False, False, True)]
    bad = [(False, True, False), (True, False, False), (True, True, True)]
    for before, after, free in good:
        if not compare(before=before, after=after, free_threaded=free):
            pytest.fail(f"good pair rejected: {before} {after} {free}")
    for before, after, free in bad:
        if compare(before=before, after=after, free_threaded=free):
            pytest.fail(f"bad pair accepted: {before} {after} {free}")
