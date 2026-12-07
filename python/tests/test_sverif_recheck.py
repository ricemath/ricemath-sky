#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Fresh route-O replay and boundary inventory through the ctypes binding (SVERIF F2)."""

import functools
import inspect
import math
import time
from collections.abc import Callable
from pathlib import Path

import ricemath_sky as sky

_POINTS = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
_INTEGER_ARGS = {"julian_day": (0, 1), "gregorian_easter": (0,), "day_of_year": (0, 1, 2)}
_MIN_COVERED, _MIN_ROWS, _TIME_LIMIT, _NO_VALUE = 25, 100, 5.0, 2


def _expect(condition: object, message: str) -> None:
    """Fail the test with a message when the condition is false."""
    if not condition:
        raise AssertionError(message)


def _raises(error: type[Exception], call: Callable[[], object]) -> Exception:
    """Return the exception that the call raises; fail when it raises none of that type."""
    try:
        call()
    except error as raised:
        return raised
    raise AssertionError(error.__name__)


def _rows() -> list[list[str]]:
    """Read the generated oracle tuples, leaving out the separate extreme witness."""
    lines = _POINTS.read_text().splitlines()
    rows = [line.split("\t") for line in lines if line and not line.startswith(("#", "function\t"))]
    return [cells for cells in rows if cells[0] != "phase_angle_extreme"]


def _field(name: str, variant: str, args: list[float]) -> float:
    """Call one public function and return the field that the variant names, or NaN for no time."""
    values: list[object] = [*args]
    for index in _INTEGER_ARGS.get(name, ()):
        values[index] = int(args[index])
    if name == "twilight":
        values.append(["civil", "nautical", "astronomical"].index(variant.split("/", 1)[0]))
    if name == "rise_transit_set":
        state = sky.BodyState(*args[4:7])
        values = [*args[:4], lambda _jd: state]
    result = getattr(sky, name)(*values)
    field = variant.rsplit("/", maxsplit=1)[-1]
    if isinstance(result, tuple):
        result = result[("month", "day").index(field)]
    value = result if isinstance(result, (int, float)) else getattr(result, field)
    return math.nan if value is None else float(value)


def test_fresh_oracle_fields_through_ctypes() -> None:
    """Given fresh O tuples, when replayed by ctypes, then each field is within its bound."""
    started = time.perf_counter()
    rows = [c for c in _rows() if hasattr(sky, c[0])]
    for c in rows:
        got = _field(c[0], c[1], [float(x) for x in c[2:9] if x != "-"])
        delta = got - float(c[10])
        error = abs(math.atan2(math.sin(delta), math.cos(delta))) if c[13] == "tau" else abs(delta)
        _expect(error <= float(c[12]), f"{c[0]}/{c[1]}: {got}, error {error}")
    # Absent surfaces are a limitation of this recheck, never a defect (D5.17).
    _expect(len({c[0] for c in rows}) >= _MIN_COVERED and len(rows) > _MIN_ROWS, "coverage")
    _expect(time.perf_counter() - started < _TIME_LIMIT, "replay took 5 s or more")


def test_signatures_errors_and_constants() -> None:
    """Given the declared signatures and NaN input, then names, error fields and classes match."""
    expected = {
        "calendar_date": ["jd"],
        "tt_from_ut1": ["jd_ut1", "delta_t"],
        "julian_day": ["year", "month", "day"],
        "rise_transit_set": ["jd_ut1_start", "delta_t", "latitude", "longitude", "body"],
        "twilight": ["jd_ut1_start", "delta_t", "latitude", "longitude", "kind"],
    }
    for name, params in expected.items():
        _expect(list(inspect.signature(getattr(sky, name)).parameters) == params, name)
    _expect(issubclass(sky.InvalidInputError, ValueError), "InvalidInputError base")
    _expect(issubclass(sky.NoValueError, ArithmeticError), "NoValueError base")
    _expect(issubclass(sky.LibraryNotFoundError, OSError), "LibraryNotFoundError base")
    for bad in (math.nan, math.inf, -math.inf):
        error = _raises(sky.InvalidInputError, lambda bad=bad: sky.phase_angle(0.7, bad, 1.0))
        if isinstance(error, sky.InvalidInputError):
            _expect((error.kind, error.position, error.code) == (1, 1, 513), repr(error))
            _expect(error.field == "sun_distance_km" and error.reason and error.kind_name, "text")


def test_absent_events_are_none_and_callback_errors_propagate() -> None:
    """Given polar day and failing callbacks, then absent times are None and errors pass."""
    events = sky.sun_rise_set(2451727.5, 64.0, math.pi / 2, 0.0)
    _expect(events.rise is None and events.set is None, "polar day events")

    def failing(_jd: float) -> sky.BodyState:
        raise LookupError

    call = functools.partial(sky.rise_transit_set, 2451727.5, 64.0, 0.5, 0.0)
    _raises(LookupError, lambda: call(failing))
    nan_state = sky.BodyState(math.nan, 0.0, 0.0)
    error = _raises(sky.NoValueError, lambda: call(lambda _jd: nan_state))
    _expect(isinstance(error, sky.NoValueError) and error.kind == _NO_VALUE, "NoValue kind")
    _expect(isinstance(error, sky.NoValueError) and error.reason, "NoValue reason")
