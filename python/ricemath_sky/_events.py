# Copyright (c) 2026 Kevin J. Rice
"""Daily events, with optional UT1 times and Python body callbacks."""

import ctypes as ct
from collections.abc import Callable
from contextlib import suppress
from dataclasses import dataclass
from enum import IntEnum

from ._errors import SkyError, check
from ._native import LIB, TYPES, rm_sky_body_fn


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


def sun_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents:
    """Find daily solar events; inputs are UT1 days, seconds and radians."""
    return _call("sun_rise_set", (jd_ut1_start, delta_t, latitude, longitude))


def moon_rise_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
) -> DayEvents:
    """Find daily lunar events; inputs are UT1 days, seconds and radians."""
    return _call("moon_rise_set", (jd_ut1_start, delta_t, latitude, longitude))


def twilight(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    kind: Twilight | int,
) -> DayEvents:
    """Find daily twilight events for a C twilight code."""
    return _call("twilight", (jd_ut1_start, delta_t, latitude, longitude, kind))


def rise_transit_set(
    jd_ut1_start: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    body: Callable[[float], BodyState],
) -> DayEvents:
    """Find events for a callable receiving TT days; preserve callback exceptions."""
    kept: list[BaseException] = []

    def state_at(jd_tt: float) -> ct.Structure:
        state = body(jd_tt)
        if not isinstance(state, BodyState):
            message = "body must return BodyState"
            raise TypeError(message)
        return TYPES["body_state"](
            state.right_ascension,
            state.declination,
            state.standard_altitude,
        )

    @rm_sky_body_fn
    def callback(_ctx: object, jd_tt: float, out: ct._Pointer) -> int:
        with suppress(BaseException):
            try:
                out[0] = state_at(jd_tt)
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
