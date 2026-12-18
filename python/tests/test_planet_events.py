# Copyright (c) 2026 Kevin J. Rice
"""Planet apsides and transits through both layers, against closed forms and each other.

The closed forms are those of tests/planet_events.rs: Kepler's equation, the apsis distances
a (1 -+ e), and the right spherical triangle cos(sep) = cos(b) cos(x). Both layers must give
the same bits, because both call the Rust core.
"""

import math
from collections.abc import Callable
from dataclasses import astuple
from typing import cast

import pytest

# isort: split
import pyrmathsky as sky

T0 = 2_451_600.25
MID = 2_458_800.3
RATE = 0.02
AU_KM = 149_597_870.7
SUN_KM = 700_000.0
PLANET_KM = 6_000.0
BACKENDS = ["ctypes", *(["pyo3"] if sky.BACKEND == "pyo3" else [])]


def _fn(backend: str, name: str) -> Callable[..., object]:
    return cast("Callable[..., object]", vars(sky)["_backend_function"](backend, name))


def _sun(_jd: float) -> sky.SkyPosition:
    return sky.SkyPosition(0.0, 0.0, 1.0)


def _planet(b: float, distance: float) -> Callable[[float], sky.SkyPosition]:
    def at(t: float) -> sky.SkyPosition:
        return sky.SkyPosition((-RATE * (t - MID)) % math.tau, b, distance)

    return at


@pytest.mark.parametrize("backend", BACKENDS)
def test_kepler_apsides_match_closed_form(backend: str) -> None:
    """Given a two-body orbit, when the apsides are asked, then they match a(1 -+ e)."""
    a, e, p = 0.387, 0.2056, 87.969
    args = (T0, 0.0, math.tau / p, a, e)
    peri = cast(
        "sky.ApsisEvent",
        _fn(backend, "next_apsis_kepler")(T0 + 1.0, sky.Apsis.PERIHELION, *args),
    )
    aph = cast("sky.ApsisEvent", _fn(backend, "next_apsis_kepler")(T0 + 1.0, 1, *args))
    assert abs(peri.jd_tt - (T0 + p)) < 1e-8
    assert abs(peri.distance - a * (1 - e)) < 1e-15
    assert abs(aph.jd_tt - (T0 + p / 2)) < 1e-8
    assert abs(aph.distance - a * (1 + e)) < 1e-15
    assert isinstance(peri, sky.ApsisEvent)


@pytest.mark.parametrize("backend", BACKENDS)
def test_search_apsis_matches_closed_form(backend: str) -> None:
    """Given a distance callable, when the search runs, then it finds the cosine extremum."""

    def distance(t: float) -> float:
        return 1.0 - 0.1 * math.cos(math.tau * (t - T0) / 100.0)

    found = cast(
        "sky.ApsisEvent",
        _fn(backend, "next_apsis_search")(T0 + 1.0, sky.Apsis.PERIHELION, 5.0, distance),
    )
    assert abs(found.jd_tt - (T0 + 100.0)) < 1e-3
    assert abs(found.distance - 0.9) < 1e-9


def test_layers_agree_bit_for_bit() -> None:
    """Given the same inputs, when both layers run, then the results are equal."""
    if sky.BACKEND != "pyo3":
        pytest.skip("pyo3 module not installed")
    for name, args in (
        ("next_apsis_kepler", (T0 + 1.0, 0, T0, 0.0, math.tau / 88.0, 0.387, 0.2056)),
        (
            "planet_transit_search",
            (MID - 0.9, MID + 1.1, SUN_KM, PLANET_KM, _sun, _planet(0.002, 0.7)),
        ),
        (
            "planet_transit_search",
            (MID - 0.9, MID + 1.1, SUN_KM, PLANET_KM, _sun, _planet(0.02, 0.7)),
        ),
    ):
        assert _fn("ctypes", name)(*args) == _fn("pyo3", name)(*args)


@pytest.mark.parametrize("backend", BACKENDS)
def test_transit_contacts_match_spherical_triangle(backend: str) -> None:
    """Given a planet crossing the Sun, when searched, then the contacts match the triangle."""
    b = 0.002
    s = math.asin(SUN_KM / AU_KM)
    p = math.asin(PLANET_KM / (0.7 * AU_KM))

    def half(r: float) -> float:
        return math.acos(math.cos(r) / math.cos(b)) / RATE

    got = cast(
        "sky.Transit",
        _fn(backend, "planet_transit_search")(
            MID - 0.9,
            MID + 1.1,
            SUN_KM,
            PLANET_KM,
            _sun,
            _planet(b, 0.7),
        ),
    )
    assert isinstance(got, sky.Transit)
    assert abs(got.greatest - MID) < 1e-4
    assert abs(got.min_separation - b) < 1e-10
    assert abs(got.exterior_ingress - (MID - half(s + p))) < 1e-6
    assert abs(got.exterior_egress - (MID + half(s + p))) < 1e-6
    assert got.interior is not None
    assert abs(got.interior[0] - (MID - half(s - p))) < 1e-6
    assert abs(got.interior[1] - (MID + half(s - p))) < 1e-6
    assert len(astuple(got)) == 5


@pytest.mark.parametrize("backend", BACKENDS)
def test_graze_and_misses(backend: str) -> None:
    """Given a graze, a miss and a body behind the Sun, then only the graze is a transit."""
    s = math.asin(SUN_KM / AU_KM)
    run = _fn(backend, "planet_transit_search")
    graze = cast("sky.Transit", run(MID - 0.9, MID + 1.1, SUN_KM, PLANET_KM, _sun, _planet(s, 0.7)))
    assert graze.interior is None
    assert run(MID - 0.9, MID + 1.1, SUN_KM, PLANET_KM, _sun, _planet(0.02, 0.7)) is None
    assert run(MID - 0.9, MID + 1.1, SUN_KM, PLANET_KM, _sun, _planet(0.0, 1.4)) is None


@pytest.mark.parametrize("backend", BACKENDS)
def test_errors(backend: str) -> None:
    """Given bad inputs or failing callbacks, then the errors have the C detail."""
    kepler = _fn(backend, "next_apsis_kepler")
    good = (T0, 0.0, 0.07, 0.387, 0.2)
    with pytest.raises(sky.InvalidInputError) as bad_code:
        kepler(T0, 2, *good)
    assert bad_code.value.field == "apsis"
    assert bad_code.value.position == 1
    with pytest.raises(sky.InvalidInputError) as far:
        kepler(T0, 2**31, *good)
    assert (far.value.field, far.value.position) == ("apsis", 1)
    with pytest.raises(sky.SkyError) as nan:
        kepler(math.nan, 0, *good)
    assert nan.value.field == "jd_tt"

    def boom(_jd: float) -> float:
        message = "boom"
        raise RuntimeError(message)

    with pytest.raises(RuntimeError) as failed:
        _fn(backend, "next_apsis_search")(T0, 0, 5.0, boom)
    assert isinstance(failed.value.__cause__, sky.InvalidInputError)
    with pytest.raises(TypeError):
        _fn(backend, "planet_transit_search")(
            MID - 0.9,
            MID + 1.1,
            SUN_KM,
            PLANET_KM,
            lambda _jd: None,
            _planet(0.0, 0.7),
        )
    with pytest.raises(sky.InvalidInputError):
        _fn(backend, "planet_transit_search")(
            MID,
            MID + 40.0,
            SUN_KM,
            PLANET_KM,
            _sun,
            _planet(0.0, 0.7),
        )
