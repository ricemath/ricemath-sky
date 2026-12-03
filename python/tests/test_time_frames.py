#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check time/frame results and caller-owned error details."""

import math
from unittest import TestCase

CHECK = TestCase()

import pytest
import ricemath_sky as sky


def test_c_example() -> None:
    """Match the documented C example at nine decimal places."""
    jd = sky.julian_day(2024, 6, 21.0)
    dt = sky.delta_t(2024.5)
    CHECK.assertEqual(f"{jd:.9f}", "2460482.500000000")
    CHECK.assertEqual(f"{dt:.9f}", "74.167962250")
    CHECK.assertEqual(f"{sky.tt_from_ut1(jd, dt):.9f}", "2460482.500858426")


@pytest.mark.parametrize(
    ("args", "code", "field"),
    [
        ((2024, 13, 1.0), 513, "month"),
        ((2**31, 1, 1.0), 257, "year"),
        ((2024, -1, 1.0), 513, "month"),
        ((2024, 2**32, 1.0), 513, "month"),
    ],
)
def test_invalid_integer(args: tuple[int, int, float], code: int, field: str) -> None:
    """Reject invalid months and integers before C narrowing."""
    with pytest.raises(sky.InvalidInputError) as caught:
        sky.julian_day(*args)
    error = caught.value
    CHECK.assertEqual((error.code, error.kind, error.kind_name), (code, 1, "invalid_input"))
    CHECK.assertEqual((error.position, error.field), ((code >> 8) - 1, field))
    CHECK.assertTrue(error.reason)


def test_nan_detail() -> None:
    """Report the field and reason belonging to the current call."""
    with pytest.raises(sky.InvalidInputError) as caught:
        sky.mean_obliquity(math.nan)
    CHECK.assertEqual(
        (caught.value.code, caught.value.position, caught.value.field),
        (257, 0, "jd_tt"),
    )
    CHECK.assertTrue(caught.value.reason)
