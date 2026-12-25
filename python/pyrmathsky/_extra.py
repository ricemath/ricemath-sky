# Copyright (c) 2026 Kevin J. Rice
"""Calendar, solar, eclipse, apsis, node and frame functions; angles in radians, times in days."""

import ctypes as ct
from dataclasses import dataclass, make_dataclass

from ._errors import check
from ._native import FUNCTIONS, LIB, TYPES
from ._time_frames import _RESULTS, _bind

_CLASSES = {
    "ecliptic": "Ecliptic",
    "hour_angle_declination": "HourAngleDeclination",
    "galactic": "Galactic",
    "moon_apsis": "MoonApsis",
    "moon_node": "MoonNode",
    "lunar_eclipse": "LunarEclipse",
    "solar_eclipse": "SolarEclipse",
}
_PY = {"d": float, "i": int}
for _name in _CLASSES:
    _pairs = [(n, "i" if t is TYPES["i"] else "d") for n, t in TYPES[_name]._fields_]
    _fields = [(n, bool if n in ("perigee", "ascending") else _PY[t]) for n, t in _pairs]
    _RESULTS[_name] = make_dataclass(
        _CLASSES[_name],
        _fields,
        frozen=True,
        namespace={"__module__": __name__},
    )
    globals()[_CLASSES[_name]] = _RESULTS[_name]

_NAMES = [
    "day_of_week",
    "jd_from_unix",
    "unix_from_jd",
    "equation_of_time",
    "sun_hour_angle",
    "sun_horizontal",
    "next_moon_apsis",
    "next_moon_node",
    "next_lunar_eclipse",
    "next_solar_eclipse",
    "next_solar_longitude",
    "equinox_solstice",
    "parallactic_angle",
    "equatorial_to_ecliptic",
    "horizontal_to_equatorial",
    "precess_equatorial",
    "equatorial_to_galactic",
    "galactic_to_equatorial",
]
_PUBLIC_NAMES = []
for _line in FUNCTIONS.split(";"):
    _name, *_inputs, _, _output = _line.split()
    if _name in _NAMES:
        _kinds = tuple((n, t or "d") for n, _, t in (x.partition(":") for x in _inputs))
        globals()[_name] = _bind(_name, _kinds, _output)
        _PUBLIC_NAMES.append(_name)


@dataclass(frozen=True)
class ShadowRadii:
    """Umbra and penumbra radii of the Earth shadow at the Moon, in radians."""

    umbra: float
    penumbra: float


_shadow = LIB.rm_sky_lunar_shadow_radii
_shadow.argtypes = [
    ct.c_double,
    ct.POINTER(ct.c_double),
    ct.POINTER(ct.c_double),
    ct.POINTER(TYPES["error_detail"]),
]
_shadow.restype = ct.c_int32


def lunar_shadow_radii(jd_tt: float) -> ShadowRadii:
    """Return the umbra and penumbra radii (radians) at TT Julian day ``jd_tt``."""
    umbra, penumbra, detail = ct.c_double(), ct.c_double(), TYPES["error_detail"]()
    check(_shadow(jd_tt, ct.byref(umbra), ct.byref(penumbra), ct.byref(detail)), detail)
    return ShadowRadii(umbra.value, penumbra.value)


PUBLIC = (*_PUBLIC_NAMES, "lunar_shadow_radii")
