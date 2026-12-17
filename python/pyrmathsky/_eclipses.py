# Copyright (c) 2026 Kevin J. Rice
"""Local circumstances of a solar eclipse for one observer."""

import ctypes as ct
from dataclasses import dataclass
from enum import IntEnum

from ._errors import check
from ._native import LIB, TYPES

LocalSolarEclipseKind = IntEnum("LocalSolarEclipseKind", "PARTIAL ANNULAR TOTAL", start=1)


@dataclass(frozen=True)
class LocalContact:
    """One instant: TT Julian day and the Sun altitude in radians, without refraction."""

    jd_tt: float
    sun_altitude: float


@dataclass(frozen=True)
class LocalSolarEclipse:
    """A local solar eclipse; the second and third contacts are None for a partial eclipse."""

    kind: LocalSolarEclipseKind
    maximum: LocalContact
    magnitude: float
    moon_sun_ratio: float
    first_contact: LocalContact
    second_contact: LocalContact | None
    third_contact: LocalContact | None
    fourth_contact: LocalContact


_Pair = tuple[float, float]
_Values = tuple[int, _Pair, float, float, _Pair, _Pair | None, _Pair | None, _Pair]


def from_values(values: _Values | None) -> LocalSolarEclipse | None:
    """Build the public result from the nested tuple that either layer reads."""
    if values is None:
        return None
    kind, maximum, magnitude, ratio, first, second, third, fourth = values
    return LocalSolarEclipse(
        LocalSolarEclipseKind(kind),
        LocalContact(*maximum),
        magnitude,
        ratio,
        LocalContact(*first),
        None if second is None else LocalContact(*second),
        None if third is None else LocalContact(*third),
        LocalContact(*fourth),
    )


def local_solar_eclipse(
    jd_tt: float,
    delta_t: float,
    latitude: float,
    longitude: float,
    height_m: float,
) -> LocalSolarEclipse | None:
    """Return the eclipse within 0.25 day of jd_tt that this observer sees, otherwise None."""
    out, detail = TYPES["local_eclipse"](), TYPES["error_detail"]()
    code = LIB.rm_sky_local_solar_eclipse(
        jd_tt,
        delta_t,
        latitude,
        longitude,
        height_m,
        ct.byref(out),
        ct.byref(detail),
    )
    check(code, detail)
    if not out.has_eclipse:
        return None

    def pair(name: str) -> _Pair:
        return (getattr(out, f"{name}_jd_tt"), getattr(out, f"{name}_sun_altitude"))

    return from_values(
        (
            out.kind,
            pair("maximum"),
            out.magnitude,
            out.moon_sun_ratio,
            pair("first_contact"),
            pair("second_contact") if out.has_second_contact else None,
            pair("third_contact") if out.has_third_contact else None,
            pair("fourth_contact"),
        ),
    )
