# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001
"""Fresh route-O replay and boundary inventory through the ctypes binding (SVERIF F2)."""

import inspect
import math
import time
from pathlib import Path

import pytest
import ricemath_sky as sky

_POINTS = (
    Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "fresh_points.tsv"
)
_INTEGER_ARGS = {"julian_day": (0, 1), "gregorian_easter": (0,), "day_of_year": (0, 1, 2)}
_SKIPPED = {"phase_angle_extreme"}
_MIN_COVERED = 25
_MIN_ROWS = 100
_TIME_LIMIT = 5.0
_KIND_NO_VALUE = 2
_TWILIGHT = ["civil", "nautical", "astronomical"]


def _expect(condition: object, message: str) -> None:
    """Fail the test with a message when the condition is false."""
    if not condition:
        pytest.fail(message)


def _rows() -> list[list[str]]:
    """Read the generated oracle tuples, leaving out the separate extreme witness."""
    rows = []
    for line in _POINTS.read_text().splitlines():
        if line and not line.startswith("#") and not line.startswith("function\t"):
            cells = line.split("\t")
            if cells[0] not in _SKIPPED:
                rows.append(cells)
    return rows


def _wrap(delta: float, period: str) -> float:
    """Return the absolute difference, wrapped to a half turn for angles."""
    return abs(math.atan2(math.sin(delta), math.cos(delta))) if period == "tau" else abs(delta)


def _call(name: str, variant: str, args: list[float]) -> object:
    """Call one public function with integers where the signature has integers."""
    function = getattr(sky, name)
    values: list[object] = list(args)
    for index in _INTEGER_ARGS.get(name, ()):
        values[index] = int(args[index])
    if name == "twilight":
        values.append(_TWILIGHT.index(variant.split("/", 1)[0]))
    if name == "rise_transit_set":
        state = sky.BodyState(*args[4:7])
        return function(*args[:4], lambda _jd, state=state: state)
    return function(*values)


def _field(result: object, field: str) -> float | None:
    """Read a numeric field, a tuple member or an optional time."""
    if isinstance(result, (int, float)):
        return float(result)
    if isinstance(result, tuple):
        return float(result[("month", "day").index(field)])
    value = getattr(result, field)
    return None if value is None else float(value)


def test_fresh_oracle_fields_through_ctypes() -> None:
    """Given fresh O tuples, when replayed by ctypes, then each field is within its bound."""
    started = time.perf_counter()
    covered: set[str] = set()
    count = 0
    for c in _rows():
        name, variant = c[0], c[1]
        if not hasattr(sky, name):
            continue
        args = [float(x) for x in c[2:9] if x != "-"]
        field = variant.split("/")[-1]
        got = _field(_call(name, variant, args), field)
        _expect(got is not None, f"{name}/{variant}: unexpected absent time")
        error = _wrap(got - float(c[10]), c[13])
        _expect(math.isfinite(got), f"{name}/{variant}")
        _expect(error <= float(c[12]), f"{name}/{variant}: {got}, error {error}")
        covered.add(name)
        count += 1
    _expect(
        len(covered) >= _MIN_COVERED,
        sorted(covered),
        "'len(covered) >= _MIN_COVERED, sorted(covered)'",
    )
    _expect(count > _MIN_ROWS, "'count > _MIN_ROWS'")
    _expect(time.perf_counter() - started < _TIME_LIMIT, "'time.perf_counter() - started < 5'")


def test_present_surface_inventory_is_explicit() -> None:
    """Given the oracle operation list, when compared, then absent names are not graded."""
    names = {c[0] for c in _rows()}
    present = {n for n in names if hasattr(sky, n)}
    _expect(
        {"julian_day", "twilight", "rise_transit_set", "moon_position"} <= present,
        "'{'julian_day', 'twilight', 'rise_transit_set', 'moon_positi",
    )
    # Absent surfaces are a limitation of this recheck, never a defect (D5.17).
    _expect(len(present) >= _MIN_COVERED, "'len(present) >= _MIN_COVERED'")
    _expect(present <= names, "'present <= names'")


def test_signatures_and_constants() -> None:
    """Given the declared signatures, when inspected, then argument names match the stubs."""
    expected = {
        "calendar_date": ["jd"],
        "delta_t": ["year"],
        "tt_from_ut1": ["jd_ut1", "delta_t"],
        "julian_day": ["year", "month", "day"],
        "rise_transit_set": ["jd_ut1_start", "delta_t", "latitude", "longitude", "body"],
        "twilight": ["jd_ut1_start", "delta_t", "latitude", "longitude", "kind"],
    }
    for name, params in expected.items():
        _expect(
            list(inspect.signature(getattr(sky, name)).parameters) == params,
            name,
            "'list(inspect.signature(getattr(sky, name)).parameters) == p",
        )
    _expect(
        issubclass(sky.InvalidInputError, ValueError),
        "'issubclass(sky.InvalidInputError, ValueError)'",
    )
    _expect(
        issubclass(sky.NoValueError, ArithmeticError),
        "'issubclass(sky.NoValueError, ArithmeticError)'",
    )
    _expect(
        issubclass(sky.LibraryNotFoundError, OSError),
        "'issubclass(sky.LibraryNotFoundError, OSError)'",
    )


def test_errors_carry_position_field_and_reason() -> None:
    """Given NaN and infinities, then kind, field, position and reason are set."""
    for bad in (math.nan, math.inf, -math.inf):
        with pytest.raises(sky.InvalidInputError) as raised:
            sky.phase_angle(0.7, bad, 1.0)
        error = raised.value
        _expect(error.kind == 1, "'error.kind == 1'")
        _expect(error.position == 1, "'error.position == 1'")
        _expect(error.field == "sun_distance_km", "'error.field == 'sun_distance_km''")
        _expect(error.reason, "'error.reason'")
        _expect(error.code == 256 * 2 + 1, "'error.code == 256 * 2 + 1'")
        _expect(error.kind_name, "'error.kind_name'")


def test_absent_events_are_none_and_callback_errors_propagate() -> None:
    """Given polar day and failing callbacks, then absent times are None and errors pass."""
    events = sky.sun_rise_set(2451727.5, 64.0, math.pi / 2, 0.0)
    _expect(events.rise is None, "'events.rise is None'")
    _expect(events.set is None, "'events.set is None'")

    class MarkerError(Exception):
        """Callback failure that must reach the caller unchanged."""

    def failing(_jd: float) -> sky.BodyState:
        raise MarkerError

    with pytest.raises(MarkerError):
        sky.rise_transit_set(2451727.5, 64.0, 0.5, 0.0, failing)
    with pytest.raises(sky.NoValueError) as raised:
        sky.rise_transit_set(
            2451727.5,
            64.0,
            0.5,
            0.0,
            lambda _jd: sky.BodyState(math.nan, 0.0, 0.0),
        )
    _expect(raised.value.kind == _KIND_NO_VALUE, "'raised.value.kind == 2'")
    _expect(raised.value.reason, "'raised.value.reason'")
