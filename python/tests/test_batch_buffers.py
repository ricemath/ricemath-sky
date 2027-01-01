#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check every batch binding with native, readonly, and strided buffers."""

from __future__ import annotations

import array
import ctypes as ct
import math
import struct
from contextlib import contextmanager
from typing import TYPE_CHECKING, TypeVar
from unittest.mock import patch

import pyrmathsky as sky

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator

SENTINEL = -7.0
NAMES = (
    "mean_obliquity",
    "greenwich_mean_sidereal_time",
    "illuminated_fraction",
    "tt_from_ut1",
    "ut1_from_tt",
)
ErrorT = TypeVar("ErrorT", bound=Exception)


@contextmanager
def raises(kind: type[ErrorT]) -> Iterator[list[ErrorT]]:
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


def inputs_for(name: str, size: int) -> list[array.array[float]]:
    """Build valid scalar columns for a selected batch function."""
    valid = 1.0 if name == "illuminated_fraction" else 2_451_545.0
    inputs = [array.array("d", (valid + i / 1000 for i in range(size)))]
    if name in {"tt_from_ut1", "ut1_from_tt"}:
        inputs.append(array.array("d", [64.0] * size))
    return inputs


def check_bits(name: str, inputs: list[array.array[float]], target: Iterable[float]) -> None:
    """Compare each successful row with its scalar result, bit for bit."""
    scalar = getattr(sky, name)
    for values, result in zip(zip(*inputs, strict=True), target, strict=True):
        expected = scalar(*values)
        require(condition=struct.pack("d", result) == struct.pack("d", expected))


def test_buffers() -> None:
    """Check each selected function at each required length with strided outputs."""
    for name in NAMES:
        bulk = getattr(sky, name + "_batch")
        for size in (0, 1, 63, 64, 65, 200):
            inputs = inputs_for(name, size)
            backing = array.array("d", [SENTINEL] * (2 * size))
            target = memoryview(backing)[::2]
            bulk(*(memoryview(column).toreadonly() for column in inputs), target)
            check_bits(name, inputs, target)
            require(condition=all(x == SENTINEL for x in backing[1::2]))
            mismatched = array.array("d", [SENTINEL] * (size + 1))
            with raises(ValueError):
                bulk(*inputs, mismatched)
            require(condition=all(x == SENTINEL for x in mismatched))
            for position in range(len(inputs)):
                changed = inputs.copy()
                changed[position] = mismatched
                with raises(ValueError):
                    bulk(*changed, target)
                check_bits(name, inputs, target)


def test_public_backend_error() -> None:
    """Raise the public backend's exception after writing every batch row."""

    class PublicInvalidInputError(ValueError):
        """Represent a compiled backend's public exception class."""

    inputs = array.array("d", [math.nan, 2_451_545.0])
    target = array.array("d", [SENTINEL, SENTINEL])
    with raises(sky.InvalidInputError) as scalar_error:
        sky.mean_obliquity(math.nan)
    with (
        patch.object(sky, "InvalidInputError", PublicInvalidInputError),
        raises(PublicInvalidInputError) as caught,
    ):
        sky.mean_obliquity_batch(inputs, target)
    for field in ("code", "kind", "kind_name", "position", "field", "reason"):
        require(condition=getattr(caught[0], field) == getattr(scalar_error[0], field))
    require(condition=vars(caught[0])["index"] == 0)
    require(condition=math.isnan(target[0]))
    require(condition=target[1] == sky.mean_obliquity(inputs[1]))


def test_element_errors() -> None:
    """Keep other rows scalar-identical and report the one failed row's index."""
    for name in NAMES:
        bulk = getattr(sky, name + "_batch")
        for size in (1, 63, 64, 65, 200):
            inputs = inputs_for(name, size)
            index = size // 2
            changed = inputs[-1]
            invalid = -1.0 if name == "illuminated_fraction" else 0.0
            if name in {"tt_from_ut1", "ut1_from_tt"}:
                invalid = 1_000_001.0
            for bad in (math.nan, math.inf, invalid):
                original = changed[index]
                changed[index] = bad
                target = array.array("d", [SENTINEL] * size)
                with raises(sky.InvalidInputError) as caught:
                    bulk(*inputs, target)
                require(condition=caught[0].index == index)
                require(condition=math.isnan(target[index]))
                changed[index] = original
                target[index] = getattr(sky, name)(*(column[index] for column in inputs))
                check_bits(name, inputs, memoryview(target))


def test_binary_first_input_and_first_error() -> None:
    """Check timestamp errors and preserve the first error across both columns."""
    for name in ("tt_from_ut1", "ut1_from_tt"):
        bulk = getattr(sky, name + "_batch")
        for size in (1, 63, 64, 65, 200):
            inputs = inputs_for(name, size)
            index = size // 2
            for bad in (math.nan, math.inf):
                original = inputs[0][index]
                inputs[0][index] = bad
                target = array.array("d", [SENTINEL] * size)
                with raises(sky.InvalidInputError) as caught:
                    bulk(*inputs, target)
                require(condition=caught[0].index == index)
                require(condition=math.isnan(target[index]))
                inputs[0][index] = original
                target[index] = getattr(sky, name)(*(column[index] for column in inputs))
                check_bits(name, inputs, target)
        inputs = inputs_for(name, 3)
        inputs[0][0] = math.nan
        inputs[1][2] = math.inf
        target = array.array("d", [SENTINEL] * 3)
        with raises(sky.InvalidInputError) as caught:
            bulk(*inputs, target)
        require(condition=caught[0].index == 0)
        require(condition=math.isnan(target[0]) and math.isnan(target[2]))
        expected = getattr(sky, name)(inputs[0][1], inputs[1][1])
        require(condition=struct.pack("d", target[1]) == struct.pack("d", expected))


def test_buffer_rejections() -> None:
    """Reject readonly outputs and buffers that do not contain native doubles."""
    for name in NAMES:
        bulk = getattr(sky, name + "_batch")
        for size in (1, 63, 64, 65, 200):
            inputs = inputs_for(name, size)
            with raises(TypeError):
                bulk(*inputs, memoryview(array.array("d", [0.0] * size)).toreadonly())
            with raises(TypeError):
                bulk(*inputs, array.array("f", [0.0] * size))


def test_native_and_strided_inputs() -> None:
    """Accept ctypes arrays, strided inputs, and readonly double buffers."""
    for name in NAMES:
        scalar = getattr(sky, name)
        bulk = getattr(sky, name + "_batch")
        inputs = inputs_for(name, 1)
        native = [(ct.c_double * 1)(column[0]) for column in inputs]
        result = (ct.c_double * 1)()
        bulk(*native, result)
        require(condition=result[0] == scalar(*(column[0] for column in inputs)))
        columns = inputs_for(name, 2)
        strided = array.array("d", [columns[0][0], SENTINEL, columns[0][1], SENTINEL])
        views: list[memoryview[int] | memoryview[float]] = [memoryview(strided)[::2]]
        if name in {"tt_from_ut1", "ut1_from_tt"}:
            views.append(memoryview(columns[1].tobytes()).cast("d"))
        target = array.array("d", [0.0, 0.0])
        bulk(*views, target)
        check_bits(name, columns, memoryview(target))


if __name__ == "__main__":
    test_buffers()
    test_public_backend_error()
    test_element_errors()
    test_binary_first_input_and_first_error()
    test_buffer_rejections()
    test_native_and_strided_inputs()
