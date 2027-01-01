#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent public calls with serial results and retained errors."""

import struct
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from time import monotonic

import pytest

from .test_replay import FUNCTIONS, ReplayRow, from_bits, load_rows

# The split below keeps one order that both ruff configs accept.
# isort: split
import pyrmathsky as sky

_MAX_SECONDS = 20.0


def snapshot(row: ReplayRow) -> tuple:
    """Capture exact result bits or the exception class, code and field."""
    function, decode, encode = FUNCTIONS[row.name]
    try:
        result = function(*decode(from_bits(row.arguments)))
    except sky.SkyError as error:
        return type(error), error.code, error.field
    return tuple(struct.pack(">d", value) for value in encode(result))


def test_concurrent_calls_equal_serial_bits() -> None:
    """Given every R row, eight workers replay it four times within 20 seconds."""
    started = monotonic()
    rows, count = load_rows()
    if len(rows) != count or {row.name for row in rows} != set(FUNCTIONS):
        pytest.fail("Expected every function and the exact native row count")
    serial = [snapshot(row) for row in rows]
    # The C library keeps no state; each call has its own detail struct.
    # A body callback runs on the calling thread. ctypes releases the Python
    # lock during the C call (and reacquires it for the Python callback).
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(snapshot, rows * 4)):
            row = rows[index % count]
            if actual != serial[index % count]:
                pytest.fail(f"Concurrent result differs: {row.name} {row.row_id}")
    if monotonic() - started >= _MAX_SECONDS:
        pytest.fail("Concurrent replay exceeded 20 seconds")


def test_thread_errors_remain_per_call() -> None:
    """Given simultaneous different failures, retained exceptions stay independent."""
    barrier = Barrier(2, timeout=5)

    def fail_call(month: int) -> sky.SkyError:
        """Keep only the exception after both threads have completed their call."""
        barrier.wait()
        with pytest.raises(sky.InvalidInputError) as caught:
            sky.julian_day(2024, month, 32.0)
        error = caught.value
        barrier.wait()
        return error

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(fail_call, 13)
        second = pool.submit(fail_call, 6)
        month_error, day_error = first.result(), second.result()
    if (month_error.code, month_error.field) != (513, "month"):
        pytest.fail("First thread lost its month error")
    if (day_error.code, day_error.field) != (769, "day"):
        pytest.fail("Second thread lost its day error")
