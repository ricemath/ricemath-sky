#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the rows with the same bits as one thread; the GIL stays off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import FUNCTIONS, load_rows
from test_threads import snapshot

_THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given every R row, four threads give the same bits as one thread."""
    rows, count = load_rows()
    if len(rows) != count or {row.name for row in rows} != set(FUNCTIONS):
        pytest.fail("Expected every function and the exact native row count")
    serial = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=_THREADS) as pool:
        threaded = list(pool.map(snapshot, rows))
    for row, expected, actual in zip(rows, serial, threaded, strict=True):
        if actual != expected:
            pytest.fail(f"Four-thread result differs: {row.name} {row.row_id}")


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, it is still off after it."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = check() if check else None\n"
        "import pyrmathsky\n"
        "after = check() if check else None\n"
        "assert not (before is False and after is not False), (before, after)\n"
    )
    result = subprocess.run(  # noqa: S603
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    if result.returncode != 0:
        pytest.fail(result.stderr)
