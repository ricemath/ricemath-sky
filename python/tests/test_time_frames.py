"""Check time/frame results and caller-owned error details."""

import math

import pytest
import ricemath_sky as sky


def test_c_example() -> None:
    """Match the documented C example at nine decimal places."""
    jd = sky.julian_day(2024, 4, 8.75)
    dt = sky.delta_t(2024.0)
    assert f"{jd:.9f}" == "2460409.250000000"
    assert f"{dt:.9f}" == "73.871344000"
    assert f"{sky.tt_from_ut1(jd, dt):.9f}" == "2460409.250854992"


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
    assert (error.code, error.kind, error.kind_name) == (code, 1, "invalid_input")
    assert (error.position, error.field) == ((code >> 8) - 1, field)
    assert error.reason


def test_nan_detail() -> None:
    """Report the field and reason belonging to the current call."""
    with pytest.raises(sky.InvalidInputError) as caught:
        sky.mean_obliquity(math.nan)
    assert (caught.value.code, caught.value.position, caught.value.field) == (257, 0, "jd_tt")
    assert caught.value.reason
