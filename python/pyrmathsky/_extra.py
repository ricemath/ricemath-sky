# Copyright (c) 2026 Kevin J. Rice
"""Calendar, solar, eclipse, apsis, node and frame functions; angles in radians, times in days."""

import ctypes as ct
from dataclasses import dataclass, make_dataclass

from ._errors import check
from ._native import LIB, TYPES
from ._time_frames import _RESULTS, _bind

_STRUCTS = """
ecliptic longitude:d latitude:d; hour_angle_declination hour_angle:d declination:d;
galactic longitude:d latitude:d; moon_apsis perigee:i jd_tt:d distance:d;
moon_node ascending:i jd_tt:d; lunar_eclipse kind:i jd_tt:d separation:d umbral_magnitude:d
penumbral_magnitude:d; solar_eclipse kind:i jd_tt:d axis_distance:d
"""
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
for _line in " ".join(_STRUCTS.split()).split(";"):
    _name, *_fields = _line.split()
    _pairs = [tuple(f.split(":")) for f in _fields]
    TYPES[_name] = type(
        "rm_sky_" + _name,
        (ct.Structure,),
        {"_fields_": [(n, TYPES[t]) for n, t in _pairs]},
    )
    _RESULTS[_name] = make_dataclass(
        _CLASSES[_name],
        [(n, _PY[t]) for n, t in _pairs],
        frozen=True,
        namespace={"__module__": __name__},
    )
    globals()[_CLASSES[_name]] = _RESULTS[_name]

# name, inputs (name:kind, kind d by default), output
_TABLE = """
day_of_week jd > u;jd_from_unix seconds > d;unix_from_jd jd > d;equation_of_time jd_tt > d;
sun_hour_angle jd_ut1 delta_t longitude > d;sun_horizontal jd_ut1 delta_t latitude longitude >
horizontal;next_moon_apsis jd_tt > moon_apsis;next_moon_node jd_tt > moon_node;next_lunar_eclipse
jd_tt > lunar_eclipse;next_solar_eclipse jd_tt > solar_eclipse;next_solar_longitude jd_tt longitude
> d;equinox_solstice year:i k:u > d;parallactic_angle hour_angle declination latitude > d;
equatorial_to_ecliptic right_ascension declination obliquity > ecliptic;horizontal_to_equatorial
azimuth altitude latitude > hour_angle_declination;precess_equatorial right_ascension declination
jd_tt_from jd_tt_to > equatorial;equatorial_to_galactic right_ascension declination >
galactic;galactic_to_equatorial longitude latitude > equatorial
"""
_PUBLIC_NAMES = []
for _line in " ".join(_TABLE.split()).split(";"):
    _name, *_inputs, _, _output = _line.split()
    _kinds = tuple((n, t or "d") for n, _, t in (x.partition(":") for x in _inputs))
    _function = getattr(LIB, "rm_sky_" + _name)
    _function.argtypes = [TYPES[t] for _, t in _kinds] + [
        ct.POINTER(TYPES[_output]),
        ct.POINTER(TYPES["error_detail"]),
    ]
    _function.restype = ct.c_int32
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
