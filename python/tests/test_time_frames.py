#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check Rust result bits and call-specific errors."""

import math
import struct
from dataclasses import astuple

import pytest
import ricemath_sky as sky

# Hex patterns captured from one direct Rust core run, not Python or ctypes.
_BITS = """
calendar_date 2451545.0 409f400000000000,3ff0000000000000,3ff8000000000000;calendar_date 2460482.5
409fa00000000000,4018000000000000,4035000000000000;delta_t 2024.5 40528abfe4bcad9b;delta_t 1900.0
c00651eb851eb852;tt_from_ut1 2451545.0,64.0 4142b42c801845c9;tt_from_ut1 2460482.5,74.16796225
4142c5a1401c20ff;ut1_from_tt 2451545.0,64.0 4142b42c7fe7ba37;ut1_from_tt 2460482.5,74.16796225
4142c5a13fe3df01;mean_obliquity 2451545.0 3fda2e9395ca7c40;mean_obliquity 2460482.5
3fda2daaa4e43162;nutation 2451545.0 bf11d524b5277f55,befd49e973eae230;nutation 2460482.5
bef1ca7f07b85314,3f04fd469a59fc0c;ecliptic_to_equatorial 1.2,0.1,0.4
3ff278865c568769,3fde18452fee8d48;ecliptic_to_equatorial 5.8,-0.2,0.41
4017a5427e829d32,bfd7d2d9ea92a11c;equatorial_to_horizontal 0.5,0.2,0.9
400ec9761ef883f5,3fe86118d63284ab;equatorial_to_horizontal -2.1,-0.3,-0.5
4000dc0a1413fcf8,bfd244975de3f8e2;greenwich_mean_sidereal_time 2451545.0
40139470b64f8e0f;greenwich_mean_sidereal_time 2460482.5
4012d3d69bb1a502;greenwich_apparent_sidereal_time 2451545.0,2451545.0007
4013946059d322a7;greenwich_apparent_sidereal_time 2460482.5,2460482.5008
4012d3d2870f00c3;angular_separation 1.0,0.2,2.0,-0.3 3ff1b713e814b05c;angular_separation
0.0,0.0,1e-10,0.0 3ddb7cdfd9d7bdbb;julian_day 2024,6,21.0 4142c5a140000000;julian_day 0,2,29.5
413a431f00000000
"""


@pytest.mark.parametrize("row", _BITS.replace("\n", " ").strip().split(";"))
def test_rust_bits(row: str) -> None:
    """Preserve every result bit for two inputs of every public function."""
    name, arguments, expected = row.split()
    args = [float(value) for value in arguments.split(",")]
    if name == "julian_day":
        args[:2] = map(int, args[:2])
    result = getattr(sky, name)(*args)
    values = (
        astuple(result)
        if isinstance(result, (sky.CalendarDate, sky.Nutation, sky.Equatorial, sky.Horizontal))
        else (result,)
    )
    if ",".join(struct.pack(">d", float(value)).hex() for value in values) != expected:
        pytest.fail(f"Rust bits differ: {row}")


def test_c_example() -> None:
    """Match the three time values printed in docs/c-api.md."""
    jd, dt = sky.julian_day(2024, 6, 21.0), sky.delta_t(2024.5)
    actual = tuple(f"{value:.9f}" for value in (jd, dt, sky.tt_from_ut1(jd, dt)))
    if actual != ("2460482.500000000", "74.167962250", "2460482.500858426"):
        pytest.fail(f"C example differs: {actual}")


@pytest.mark.parametrize(
    ("name", "args", "code", "field", "reason"),
    [
        ("julian_day", (2024, 13, 1.0), 513, "month", "must be in 1 ..= 12"),
        ("julian_day", (2**31, 1, 1.0), 257, "year", "integer outside C type range"),
        ("julian_day", (-(2**31) - 1, 1, 1.0), 257, "year", "integer outside C type range"),
        ("julian_day", (2024, -1, 1.0), 513, "month", "integer outside C type range"),
        ("julian_day", (2024, 2**32, 1.0), 513, "month", "integer outside C type range"),
        (
            "mean_obliquity",
            (math.nan,),
            257,
            "jd_tt",
            "must be finite and within 365250 days of J2000.0",
        ),
    ],
)
def test_error_detail(
    name: str,
    args: tuple[float, ...],
    code: int,
    field: str,
    reason: str,
) -> None:
    """Reject invalid inputs with the detail belonging to the current call."""
    with pytest.raises(sky.InvalidInputError) as caught:
        getattr(sky, name)(*args)
    error = caught.value
    actual = (error.code, error.kind, error.kind_name, error.position, error.field)
    if actual != (code, 1, "invalid_input", (code >> 8) - 1, field) or error.reason != reason:
        pytest.fail(f"Incorrect detail: {actual}")
