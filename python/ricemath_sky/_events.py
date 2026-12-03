# Copyright (c) 2026 Kevin J. Rice
"""Daily events, with optional UT1 times and Python body callbacks."""

import ctypes as ct
from collections.abc import Callable
from contextlib import suppress
from dataclasses import dataclass
from enum import IntEnum

from ._errors import SkyError, check
from ._native import FUNCTIONS, LIB, TYPES, rm_sky_body_fn
from ._time_frames import _RESULTS, _bind


@dataclass(frozen=True)
class DayEvents:
    """First rise, upper transit and set, absent when no crossing occurs."""

    rise: float | None
    transit: float | None
    set: float | None


@dataclass(frozen=True)
class BodyState:
    """Apparent equatorial coordinates and standard altitude in radians."""

    right_ascension: float
    declination: float
    standard_altitude: float


class Twilight(IntEnum):
    """C twilight codes."""

    CIVIL = 0
    NAUTICAL = 1
    ASTRONOMICAL = 2


def _call(name: str, args: tuple[object, ...]) -> DayEvents:
    result, detail = TYPES["day_events"](), TYPES["error_detail"]()
    check(getattr(LIB, "rm_sky_" + name)(*args, ct.byref(result), ct.byref(detail)), detail)
    return DayEvents(
        *(
            getattr(result, n) if getattr(result, "has_" + n) else None
            for n in ("rise", "transit", "set")
        ),
    )


def _day_events(*values: float) -> DayEvents:
    """Convert the native values and presence flags to optional times."""
    return DayEvents(*(v if flag else None for v, flag in zip(values[:3], values[3:], strict=True)))


_RESULTS["day_events"] = _day_events
for _line in FUNCTIONS.split(";")[22:25]:
    _name, *_inputs, _, _output = _line.split()
    _params = tuple((n, t or "d") for n, _, t in (x.partition(":") for x in _inputs))
    globals()[_name] = _bind(_name, _params, _output)


def rise_transit_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    body: Callable[[float], BodyState],
) -> DayEvents:
    """Find events for a callable receiving TT days; preserve callback exceptions."""
    kept: list[BaseException] = []

    @rm_sky_body_fn
    def callback(_ctx: object, jd_tt: float, out: ct._Pointer) -> int:
        with suppress(BaseException):
            try:
                state = body(jd_tt)
                if not isinstance(state, BodyState):
                    message = "body must return BodyState"
                    raise TypeError(message)
                out[0] = TYPES["body_state"](
                    state.right_ascension,
                    state.declination,
                    state.standard_altitude,
                )
            except BaseException as error:
                kept.append(error)
                raise
            return 0
        return 1

    try:
        return _call(
            "rise_transit_set",
            (jd_ut1_start, delta_t, latitude, longitude, callback, None),
        )
    except SkyError as error:
        if kept:
            raise kept[0] from error
        raise
