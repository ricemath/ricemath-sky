# Copyright (c) 2026 Kevin J. Rice
"""Check every batch binding with native, readonly, and strided buffers."""

import array
import ctypes as ct
import math
import struct
import unittest
from collections.abc import Iterator
from contextlib import contextmanager

import pyrmathsky as sky

SENTINEL = -7.0


@contextmanager
def raises(kind: type[Exception]) -> Iterator[list[Exception]]:
    """Capture the expected boundary exception without a test dependency."""
    caught = []
    try:
        yield caught
    except kind as error:
        caught.append(error)
    else:
        msg = "expected a boundary exception"
        raise AssertionError(msg)


def require(*, condition: bool) -> None:
    """Fail the buffer check when an observable condition is false."""
    if not condition:
        msg = "batch buffer result differs from the scalar contract"
        raise AssertionError(msg)


class BatchBuffers(unittest.TestCase):
    """Scalar bits and row errors survive the buffer boundary."""

    def test_buffers(self) -> None:
        """Check each selected function at each required length."""
        for name in (
            "mean_obliquity",
            "greenwich_mean_sidereal_time",
            "illuminated_fraction",
            "tt_from_ut1",
            "ut1_from_tt",
        ):
            scalar = getattr(sky, name)
            bulk = getattr(sky, name + "_batch")
            valid = 1.0 if name == "illuminated_fraction" else 2_451_545.0
            binary = name in {"tt_from_ut1", "ut1_from_tt"}
            for size in (0, 1, 63, 64, 65, 200):
                source = array.array("d", (valid + i / 1000 for i in range(size)))
                offset = array.array("d", [64.0] * size)
                backing = array.array("d", [SENTINEL] * (2 * size))
                target = memoryview(backing)[::2]
                inputs = [memoryview(source).toreadonly()]
                if binary:
                    inputs.append(memoryview(offset))
                bulk(*inputs, target)
                for i, value in enumerate(target):
                    args = (source[i], 64.0) if binary else (source[i],)
                    expected_bits = struct.pack("d", scalar(*args))
                    require(condition=struct.pack("d", value) == expected_bits)
                require(condition=all(x == SENTINEL for x in backing[1::2]))
                with raises(ValueError):
                    bulk(*inputs, array.array("d", [42.0] * (size + 1)))
                if not size:
                    continue
                for bad in (math.nan, math.inf, -1.0 if valid == 1.0 else 0.0):
                    changed = offset if binary else source
                    index = size // 2
                    original = changed[index]
                    changed[index] = 1_000_001.0 if binary and bad == 0.0 else bad
                    with raises(sky.InvalidInputError) as caught:
                        bulk(*inputs, target)
                    require(condition=caught[0].index == index)
                    require(condition=math.isnan(target[index]))
                    changed[index] = original
                    for i, value in enumerate(target):
                        if i != index:
                            args = (source[i], 64.0) if binary else (source[i],)
                            expected_bits = struct.pack("d", scalar(*args))
                            require(condition=struct.pack("d", value) == expected_bits)
                with raises(TypeError):
                    bulk(*inputs, target.toreadonly())
                with raises(TypeError):
                    bulk(*inputs, array.array("f", [0.0] * size))
            native = (ct.c_double * 1)(valid)
            result = (ct.c_double * 1)()
            bulk(native, array.array("d", [64.0]), result) if binary else bulk(native, result)
            require(condition=result[0] == (scalar(valid, 64.0) if binary else scalar(valid)))
            # Both input and output can be strided; bytes represent a readonly input buffer.
            source = array.array("d", [valid, -99.0, valid + 0.001, -99.0])
            result = array.array("d", [0.0, 0.0])
            inputs = [memoryview(source)[::2]]
            if binary:
                inputs.append(memoryview(array.array("d", [64.0, 64.0]).tobytes()).cast("d"))
            bulk(*inputs, result)
            require(condition=result[0] == (scalar(valid, 64.0) if binary else scalar(valid)))


if __name__ == "__main__":
    unittest.main()
