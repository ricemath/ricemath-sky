#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Constellation lookup through ctypes and pyo3, with made-up rows (no real boundary table)."""

import math

import pytest

# The split below keeps one order that both ruff configs accept.
# isort: split
import pyrmathsky as sky

TAU = 2 * math.pi
# Made-up rows in the B1875.0 frame, ordered by non-increasing dec_low.
ROWS = [
    (0.0, math.pi, 1.0, "Aaa"),
    (0.0, TAU, 0.0, b"Bbb"),
    (0.0, TAU, -math.pi / 2, "Ccc"),
]
JD_B1875 = 2_405_889.25


def _check(condition: object, message: str) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        pytest.fail(message)


def _function(backend: str, name: str) -> object:
    """Return one layer's function. The chooser is private, so tests take it from the module dict."""
    chooser = vars(sky)["_backend_function"]
    return chooser(backend, name)


def _backends() -> list[str]:
    """Layers this process can call: ctypes always, pyo3 when that module is the active backend."""
    names = ["ctypes"]
    if sky.BACKEND == "pyo3":
        names.append("pyo3")
    return names


@pytest.mark.parametrize("backend", _backends())
def test_b1875_lookup_picks_first_matching_row(backend: str) -> None:
    """Given made-up rows, when B1875 lookup runs, then the first matching label is returned."""
    function = _function(backend, "constellation_at_b1875")
    _check(function(1.0, 1.2, ROWS) == "Aaa", "north cap")
    _check(function(4.0, 1.2, ROWS) == "Bbb", "outside the north cap in right ascension")
    _check(function(4.0, -1.0, ROWS) == "Ccc", "southern row")


@pytest.mark.parametrize("backend", _backends())
def test_any_epoch_lookup_at_b1875_equals_b1875_lookup(backend: str) -> None:
    """Given the B1875 epoch, when both lookups run, then they return the same label."""
    at = _function(backend, "constellation_at")
    at_b1875 = _function(backend, "constellation_at_b1875")
    for ra, dec in ((1.0, 1.2), (4.0, 0.5), (5.0, -0.7)):
        _check(at(ra, dec, JD_B1875, ROWS) == at_b1875(ra, dec, ROWS), f"{ra} {dec}")


@pytest.mark.parametrize("backend", _backends())
def test_no_row_gives_none(backend: str) -> None:
    """Given a row that misses the direction, when lookup runs, then the result is None."""
    function = _function(backend, "constellation_at_b1875")
    _check(function(1.0, 0.5, [(0.0, 0.5, 0.0, "Aaa")]) is None, "outside the row")


@pytest.mark.parametrize("backend", _backends())
def test_errors_are_invalid_input(backend: str) -> None:
    """Given a bad number, when lookup runs, then InvalidInputError is raised."""
    at = _function(backend, "constellation_at")
    at_b1875 = _function(backend, "constellation_at_b1875")
    with pytest.raises(sky.InvalidInputError):
        at_b1875(math.nan, 0.5, ROWS)
    with pytest.raises(sky.InvalidInputError):
        at_b1875(1.0, 2.0, ROWS)
    with pytest.raises(sky.InvalidInputError):
        at(1.0, 0.5, math.nan, ROWS)
    _check(at_b1875(1.0, 0.5, []) is None, "empty table")
    with pytest.raises(ValueError, match="three bytes"):
        at_b1875(1.0, 0.5, [(0.0, TAU, -1.5, "Ab")])


def test_backends_agree() -> None:
    """Given both layers, when the same made-up rows are used, then the labels are equal."""
    if sky.BACKEND != "pyo3":
        pytest.skip("the compiled pyo3 module is not built")
    cases = (("constellation_at", (1.0, 1.2, JD_B1875)), ("constellation_at_b1875", (1.0, 1.2)))
    for name, args in cases:
        one = _function("ctypes", name)(*args, ROWS)
        two = _function("pyo3", name)(*args, ROWS)
        _check(one == two, name)
