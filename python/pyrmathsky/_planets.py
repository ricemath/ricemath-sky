# Copyright (c) 2026 Kevin J. Rice
"""Planet apsides and planetary transits, with Python callbacks; TT Julian days, radians, au, km."""

import ctypes as ct
from collections.abc import Callable
from contextlib import suppress
from dataclasses import dataclass
from enum import IntEnum

from ._errors import SkyError, check
from ._native import LIB, TYPES

Apsis = IntEnum("Apsis", "PERIHELION APHELION", start=0)


@dataclass(frozen=True)
class ApsisEvent:
    """A perihelion or aphelion: TT Julian day and distance from the Sun in au."""

    jd_tt: float
    distance: float


@dataclass(frozen=True)
class SkyPosition:
    """Geocentric right ascension and declination in radians, and distance in au."""

    right_ascension: float
    declination: float
    distance: float


@dataclass(frozen=True)
class Transit:
    """Contacts of a transit in TT Julian days; ``interior`` is None for a grazing transit."""

    exterior_ingress: float
    interior: tuple[float, float] | None
    greatest: float
    exterior_egress: float
    min_separation: float


_I32 = ct.c_int32
_D = ct.c_double
_POINTER = ct.POINTER
_ERROR = TYPES["error_detail"]


class _ApsisEvent(ct.Structure):
    _fields_ = (("jd_tt", _D), ("distance", _D))


class _SkyPosition(ct.Structure):
    _fields_ = (("right_ascension", _D), ("declination", _D), ("distance", _D))


class _Transit(ct.Structure):
    _fields_ = (
        ("has_transit", _I32),
        ("has_interior", _I32),
        ("exterior_ingress", _D),
        ("interior_ingress", _D),
        ("greatest", _D),
        ("interior_egress", _D),
        ("exterior_egress", _D),
        ("min_separation", _D),
    )


_DISTANCE_FN = ct.CFUNCTYPE(_I32, ct.c_void_p, _D, _POINTER(_D))
_POSITION_FN = ct.CFUNCTYPE(_I32, ct.c_void_p, _D, _POINTER(_SkyPosition))

_kepler = LIB.rm_sky_next_apsis_kepler
_kepler.restype = _I32
_kepler.argtypes = [_D, _I32, _D, _D, _D, _D, _D, _POINTER(_ApsisEvent), _POINTER(_ERROR)]
_search = LIB.rm_sky_next_apsis_search
_search.restype = _I32
_search.argtypes = [
    _D,
    _I32,
    _D,
    _DISTANCE_FN,
    ct.c_void_p,
    _POINTER(_ApsisEvent),
    _POINTER(_ERROR),
]
_transit = LIB.rm_sky_planet_transit_search
_transit.restype = _I32
_transit.argtypes = [
    _D,
    _D,
    _D,
    _D,
    _POSITION_FN,
    _POSITION_FN,
    ct.c_void_p,
    _POINTER(_Transit),
    _POINTER(_ERROR),
]


_ORBIT_FIELDS = 5
_BODY_FIELDS = 4


def _apsis_code(apsis: int) -> int:
    """Return the C code of ``apsis``; an integer outside the C range is an invalid input."""
    if not -(2**31) <= apsis < 2**31:
        detail = _ERROR()
        detail.field, detail.reason = b"apsis", b"integer outside C type range"
        check(1 + 256 * 2, detail)
    return int(apsis)


def _run(call: Callable[[], None], kept: list[BaseException]) -> None:
    """Run a native call; raise the first callback exception with the library error as cause."""
    try:
        call()
    except SkyError as error:
        if kept:
            raise kept[0] from error
        raise


def next_apsis_kepler(
    jd_tt: float,
    apsis: Apsis | int,
    /,
    *orbit: float,
) -> ApsisEvent:
    """Next perihelion or aphelion after ``jd_tt`` of a two-body orbit.

    ``orbit`` is epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity.
    """
    code = _apsis_code(apsis)
    if len(orbit) != _ORBIT_FIELDS:
        message = f"next_apsis_kepler takes {_ORBIT_FIELDS} orbit numbers, got {len(orbit)}"
        raise TypeError(message)
    out, detail = _ApsisEvent(), _ERROR()
    arguments = (jd_tt, code, *orbit)
    check(_kepler(*arguments, ct.byref(out), ct.byref(detail)), detail)
    return ApsisEvent(out.jd_tt, out.distance)


def next_apsis_search(
    jd_tt: float,
    apsis: Apsis | int,
    step_days: float,
    distance_au: Callable[[float], float],
) -> ApsisEvent:
    """Next perihelion or aphelion after ``jd_tt`` found in a distance callable (TT days to au)."""
    code = _apsis_code(apsis)
    kept: list[BaseException] = []

    @_DISTANCE_FN
    def callback(_ctx: object, jd: float, out: object) -> int:
        with suppress(BaseException):
            try:
                out[0] = float(distance_au(jd))  # type: ignore[index]
            except BaseException as error:
                kept.append(error)
                raise
            return 0
        return 1

    out, detail = _ApsisEvent(), _ERROR()
    _run(
        lambda: check(
            _search(jd_tt, code, step_days, callback, None, ct.byref(out), ct.byref(detail)),
            detail,
        ),
        kept,
    )
    return ApsisEvent(out.jd_tt, out.distance)


def _reject_position() -> SkyPosition:
    """Raise the error for a body that returns the wrong type."""
    message = "body must return SkyPosition"
    raise TypeError(message)


def _position_callback(
    source: Callable[[float], SkyPosition],
    kept: list[BaseException],
) -> Callable[..., int]:
    """Wrap a Python position callable as a C callback."""

    def callback(_ctx: object, jd: float, out: object) -> int:
        with suppress(BaseException):
            try:
                value = source(jd)
                if not isinstance(value, SkyPosition):
                    value = _reject_position()
                out[0] = _SkyPosition(  # type: ignore[index]
                    value.right_ascension,
                    value.declination,
                    value.distance,
                )
            except BaseException as error:
                kept.append(error)
                raise
            return 0
        return 1

    return _POSITION_FN(callback)


def planet_transit_search(
    jd_tt_start: float,
    jd_tt_end: float,
    /,
    *bodies: float | Callable[[float], SkyPosition],
) -> Transit | None:
    """Find a geocentric transit in a window of at most 30 days; None when there is none.

    ``bodies`` is sun_radius_km, planet_radius_km, sun, planet.
    """
    if len(bodies) != _BODY_FIELDS:
        message = f"planet_transit_search takes {_BODY_FIELDS} body arguments, got {len(bodies)}"
        raise TypeError(message)
    sun_radius_km, planet_radius_km, sun, planet = bodies
    if not (callable(sun) and callable(planet)):
        message = "planet_transit_search needs callable sun and planet"
        raise TypeError(message)
    kept: list[BaseException] = []
    sun_callback = _position_callback(sun, kept)
    planet_callback = _position_callback(planet, kept)
    out, detail = _Transit(), _ERROR()
    _run(
        lambda: check(
            _transit(
                jd_tt_start,
                jd_tt_end,
                sun_radius_km,
                planet_radius_km,
                sun_callback,
                planet_callback,
                None,
                ct.byref(out),
                ct.byref(detail),
            ),
            detail,
        ),
        kept,
    )
    if not out.has_transit:
        return None
    interior = (out.interior_ingress, out.interior_egress) if out.has_interior else None
    return Transit(
        out.exterior_ingress,
        interior,
        out.greatest,
        out.exterior_egress,
        out.min_separation,
    )
