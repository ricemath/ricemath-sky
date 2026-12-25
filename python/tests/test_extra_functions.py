# Copyright (c) 2026 Kevin J. Rice
"""Compare the added C-library functions with the reference rows of tests/data/ (read in place)."""

import math
from pathlib import Path
from typing import cast

import pytest

import pyrmathsky as sky

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_NAMES = {
    "day_of_week", "jd_from_unix", "unix_from_jd", "equation_of_time", "sun_hour_angle",
    "sun_horizontal", "equinox_solstice", "next_solar_longitude", "lunar_shadow_radii",
    "next_lunar_eclipse", "next_solar_eclipse", "next_moon_apsis", "next_moon_node",
    "parallactic_angle", "precess_equatorial", "equatorial_to_galactic",
    "galactic_to_equatorial", "equatorial_to_ecliptic", "horizontal_to_equatorial",
}  # fmt: skip
_SCALAR = {
    "day_of_week", "jd_from_unix", "unix_from_jd", "equation_of_time", "sun_hour_angle",
    "equinox_solstice", "next_solar_longitude", "parallactic_angle",
}  # fmt: skip


def _rows() -> list[tuple[str, str, tuple[float, ...], str, float, float, str]]:
    """Return (function, variant, inputs, error, oracle, tolerance, period) of every row."""
    rows = []
    for path in sorted(_DATA.glob("*.tsv")):
        for line in path.read_text(encoding="utf-8").splitlines():
            f = line.split("\t")
            if line.startswith("#") or f[0] not in _NAMES:
                continue
            if path.stem == "calendar":
                name, variant, args, error, oracle, tol, period = (
                    f[0],
                    "-",
                    f[1:4],
                    f[4],
                    f[5],
                    f[7],
                    "-",
                )
            elif path.stem == "frame_inverses":
                name, variant, args, error, oracle, tol, period = (
                    f[0],
                    f[4],
                    f[1:4],
                    f[9],
                    f[5],
                    f[6],
                    f[7],
                )
            else:
                name, variant, args, error, oracle, tol, period = (
                    f[0],
                    f[1],
                    f[2:9],
                    f[9],
                    f[10],
                    f[12],
                    f[13],
                )
            inputs = tuple(float(a) for a in args if a != "-")
            number = float(oracle) if oracle != "-" else math.nan
            rows.append(
                (name, variant, inputs, error, number, float(tol) if tol != "-" else 0.0, period),
            )
    return rows


def _call(name: str, inputs: tuple[float, ...]) -> object:
    """Call the public function; integer arguments are the year and the season number."""
    if name == "equinox_solstice":
        return sky.equinox_solstice(int(inputs[0]), int(inputs[1]))
    return getattr(sky, name)(*inputs)


@pytest.mark.parametrize(("name", "variant", "inputs", "error", "oracle", "tol", "period"), _rows())
def test_reference_rows(name, variant, inputs, error, oracle, tol, period) -> None:
    """Agree with every oracle row within its tolerance; an error row raises SkyError."""
    if error != "-":
        with pytest.raises(sky.SkyError):
            _call(name, inputs)
        return
    result = _call(name, inputs)
    value = result if name in _SCALAR else getattr(result, variant)
    difference = float(cast("float", value)) - oracle
    if period == "tau":
        difference = (difference + math.pi) % math.tau - math.pi
    assert abs(difference) <= tol, f"{name} {variant} {inputs}"


def test_invalid_input_each_function() -> None:
    """Reject one invalid input of the functions that the data rows do not cover."""
    with pytest.raises(sky.InvalidInputError):
        sky.equinox_solstice(2024, 4)
    with pytest.raises(sky.InvalidInputError):
        sky.lunar_shadow_radii(math.nan)
    with pytest.raises(sky.InvalidInputError):
        sky.next_moon_apsis(math.inf)
    with pytest.raises(sky.SkyError):
        sky.next_solar_longitude(2451545.0, math.nan)
    with pytest.raises(sky.SkyError):
        sky.sun_horizontal(math.nan, 69.0, 0.5, 0.1)


def test_lunar_shadow_radii_record() -> None:
    """Return a record of umbra and penumbra, penumbra the larger."""
    result = sky.lunar_shadow_radii(2086295.0)
    assert result.umbra < result.penumbra
