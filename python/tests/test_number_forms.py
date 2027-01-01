"""Number type dispatch and generated coverage of the shared examples."""

from fractions import Fraction

import pytest

import pyrmathsky as sky


def test_exact_time_form() -> None:
    """Integer and fraction arguments keep exact time arithmetic."""
    result = sky.tt_from_ut1(2451545, Fraction(64))
    assert isinstance(result, Fraction)
    assert result == Fraction(2451545) + Fraction(64, 86400)


def test_rounded_large_integer_is_rejected() -> None:
    """A rounded form must not silently lose integer bits."""
    with pytest.raises((ValueError, OverflowError)):
        sky.jd_from_unix(2**53 + 1)
