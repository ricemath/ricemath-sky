# Copyright (c) 2026 Kevin J. Rice
"""Number type dispatch and generated coverage of the shared examples."""

from fractions import Fraction

import pytest

import pyrmathsky as sky


def test_exact_time_form() -> None:
    """Integer and fraction arguments keep exact time arithmetic."""
    result = sky.tt_from_ut1(2451545, Fraction(64))
    if not isinstance(result, Fraction):
        pytest.fail("exact result is not a Fraction")
    if result != Fraction(2451545) + Fraction(64, 86400):
        pytest.fail("exact time result differs")


def test_rounded_large_integer_is_rejected() -> None:
    """A rounded form must not silently lose integer bits."""
    with pytest.raises((ValueError, OverflowError)):
        sky.jd_from_unix(2**53 + 1)
