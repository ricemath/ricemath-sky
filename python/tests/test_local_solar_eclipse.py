# Copyright (c) 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Replay the references of the Rust test of local_solar_eclipse through each Python layer."""

import math
from collections.abc import Callable
from pathlib import Path

import pytest

# isort: split
import pyrmathsky as sky

PACKAGE = vars(sky)

_REFERENCE = Path(__file__).resolve().parents[2] / "tests/reference/local_solar_eclipse.tsv"
_FIELDS = {
    "max": "maximum",
    "c1": "first_contact",
    "c2": "second_contact",
    "c3": "third_contact",
    "c4": "fourth_contact",
    "ratio": "moon_sun_ratio",
    "magnitude": "magnitude",
}
_MIN_ROWS = 50


def _value(result: object, name: str) -> float:
    """Return one reference field of a result; NaN when the result has no such field."""
    if name == "kind":
        return 0.0 if result is None else getattr(result, "kind", -1.0) + 1.0  # 0 is "none" here
    item = getattr(result, _FIELDS[name.removesuffix("_alt")], None)
    if isinstance(item, float):
        return item
    return getattr(item, "sun_altitude" if name.endswith("_alt") else "jd_tt", math.nan)


def _agrees(function: Callable[..., object], cells: list[str]) -> bool:
    """Tell whether one reference row agrees with both routes within its tolerance."""
    got = _value(function(*(float(x) for x in cells[2:7])), cells[1])
    route_o, tolerance, route_x = float(cells[7]), float(cells[9]), float(cells[10])
    return abs(got - route_o) <= tolerance and abs(got - route_x) <= tolerance + abs(
        route_x - route_o,
    )


@pytest.mark.parametrize("backend", ["ctypes", "pyo3"])
def test_replay_matches_the_rust_references(backend: str) -> None:
    """Given the references of the Rust test, when a layer runs, then each field agrees."""
    try:
        function = PACKAGE["_backend_function"](backend, "local_solar_eclipse")
    except LookupError:
        pytest.skip("the pyo3 module is not built")
    lines = _REFERENCE.read_text().splitlines()
    rows = [line.split("\t") for line in lines if line.startswith("local_solar_eclipse\t")]
    wrong = [cells for cells in rows if not _agrees(function, cells)]
    if wrong or len(rows) <= _MIN_ROWS:
        pytest.fail(f"{len(rows)} rows, wrong: {wrong[:3]}")


def test_invalid_latitude_is_named() -> None:
    """Given a latitude out of range, when the function runs, then the error names it."""
    with pytest.raises(sky.InvalidInputError) as caught:
        sky.local_solar_eclipse(2460409.26, 69.0, 1.6, 0.0, 0.0)
    if (caught.value.field, caught.value.position) != ("latitude", 2):
        pytest.fail(f"{caught.value.field} at {caught.value.position}")
