# Copyright (c) 2026 Kevin J. Rice
"""Constellation lookup through ctypes and pyo3, with made-up rows (no real boundary table)."""

import math

import pytest

import pyrmathsky as sky

TAU = 2 * math.pi
# Made-up rows in the B1875.0 frame, ordered by non-increasing dec_low.
ROWS = [
    (0.0, math.pi, 1.0, "Aaa"),
    (0.0, TAU, 0.0, b"Bbb"),
    (0.0, TAU, -math.pi / 2, "Ccc"),
]
JD_B1875 = 2_405_889.25


def _backends() -> list[str]:
    names = ["ctypes"]
    if sky.BACKEND == "pyo3":
        names.append("pyo3")
    return names


@pytest.mark.parametrize("backend", _backends())
def test_b1875_lookup_picks_first_matching_row(backend: str) -> None:
    function = sky._backend_function(backend, "constellation_at_b1875")
    assert function(1.0, 1.2, ROWS) == "Aaa"
    assert function(4.0, 1.2, ROWS) == "Bbb"
    assert function(4.0, -1.0, ROWS) == "Ccc"


@pytest.mark.parametrize("backend", _backends())
def test_any_epoch_lookup_at_b1875_equals_b1875_lookup(backend: str) -> None:
    at = sky._backend_function(backend, "constellation_at")
    at_b1875 = sky._backend_function(backend, "constellation_at_b1875")
    for ra, dec in ((1.0, 1.2), (4.0, 0.5), (5.0, -0.7)):
        assert at(ra, dec, JD_B1875, ROWS) == at_b1875(ra, dec, ROWS)


@pytest.mark.parametrize("backend", _backends())
def test_no_row_gives_none(backend: str) -> None:
    function = sky._backend_function(backend, "constellation_at_b1875")
    assert function(1.0, 0.5, [(0.0, 0.5, 0.0, "Aaa")]) is None


@pytest.mark.parametrize("backend", _backends())
def test_errors_are_invalid_input(backend: str) -> None:
    at = sky._backend_function(backend, "constellation_at")
    at_b1875 = sky._backend_function(backend, "constellation_at_b1875")
    with pytest.raises(sky.InvalidInputError):
        at_b1875(math.nan, 0.5, ROWS)
    with pytest.raises(sky.InvalidInputError):
        at_b1875(1.0, 2.0, ROWS)
    with pytest.raises(sky.InvalidInputError):
        at(1.0, 0.5, math.nan, ROWS)
    with pytest.raises(sky.InvalidInputError):
        at_b1875(1.0, 0.5, [])
    with pytest.raises(ValueError, match="three bytes"):
        at_b1875(1.0, 0.5, [(0.0, TAU, -1.5, "Ab")])


def test_backends_agree() -> None:
    if sky.BACKEND != "pyo3":
        pytest.skip("the compiled pyo3 module is not built")
    cases = (("constellation_at", (1.0, 1.2, JD_B1875)), ("constellation_at_b1875", (1.0, 1.2)))
    for name, args in cases:
        one = sky._backend_function("ctypes", name)(*args, ROWS)
        two = sky._backend_function("pyo3", name)(*args, ROWS)
        assert one == two
