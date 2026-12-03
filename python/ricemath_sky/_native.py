# Copyright (c) 2026 Kevin J. Rice
"""Mirror the C ABI and load its shared library."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository shared library cannot be loaded."""


TYPES = dict(
    zip("iuqdp", (ct.c_int32, ct.c_uint32, ct.c_uint64, ct.c_double, ct.c_void_p), strict=True),
)
_LAYOUTS = """
error_detail code:i set:u expected:q found:q index:q expected_value:d found_value:d field[32]:char
reason[128]:char;
equatorial right_ascension:d declination:d;
horizontal azimuth:d altitude:d;
nutation_values longitude:d obliquity:d;
calendar_date_values year:i month:u day:d;
sun_position_values true_longitude:d apparent_longitude:d distance:d right_ascension:d
declination:d;
moon_position_values longitude:d latitude:d distance:d parallax:d apparent_longitude:d
right_ascension:d declination:d;
observer_position rho_sin:d rho_cos:d;
moon_illumination_values elongation:d phase_angle:d illuminated_fraction:d;
moon_quarter quarter:i jd_tt:d;
body_state right_ascension:d declination:d standard_altitude:d;
day_events rise:d transit:d set:d has_rise:i has_transit:i has_set:i
"""
for _line in _LAYOUTS.split(";"):
    if _line:
        _name, *_fields = _line.split()
        _layout = []
        for _field in _fields:
            _key, _kind = _field.split(":")
            if "[" in _key:
                _key, _length = _key[:-1].split("[")
                _type = ct.c_char * int(_length)
            else:
                _type = TYPES[_kind]
            _layout.append((_key, _type))
        TYPES[_name] = type("rm_sky_" + _name, (ct.Structure,), {"_fields_": _layout})
TYPES["b"] = ct.CFUNCTYPE(ct.c_int32, ct.c_void_p, ct.c_double, ct.POINTER(TYPES["body_state"]))
globals().update({"rm_sky_" + name: value for name, value in TYPES.items() if len(name) > 1})
rm_sky_body_fn = TYPES["b"]
# One table of all fallible functions, their named inputs, and outputs.
FUNCTIONS = """
calendar_date jd > calendar_date_values
delta_t year > d
tt_from_ut1 jd_ut1 delta_t > d
ut1_from_tt jd_tt delta_t > d
mean_obliquity jd_tt > d
nutation jd_tt > nutation_values
ecliptic_to_equatorial longitude latitude obliquity > equatorial
equatorial_to_horizontal hour_angle declination latitude > horizontal
greenwich_mean_sidereal_time jd_ut1 > d
greenwich_apparent_sidereal_time jd_ut1 jd_tt > d
angular_separation ra1 dec1 ra2 dec2 > d
sun_position jd_tt > sun_position_values
moon_position jd_tt > moon_position_values
geocentric_observer latitude height_m > observer_position
topocentric_equatorial right_ascension declination distance_km latitude height_m local_sidereal_time >
equatorial
refraction_from_apparent altitude pressure_hpa temperature_c > d
refraction_from_true altitude pressure_hpa temperature_c > d
phase_angle elongation sun_distance_km moon_distance_km > d
illuminated_fraction phase_angle > d
bright_limb_angle sun_right_ascension sun_declination moon_right_ascension moon_declination > d
moon_illumination jd_tt > moon_illumination_values
next_moon_quarter jd_tt > moon_quarter
sun_rise_set jd_ut1_start delta_t latitude longitude > day_events
moon_rise_set jd_ut1_start delta_t latitude longitude > day_events
twilight jd_ut1_start delta_t latitude longitude kind:i > day_events
rise_transit_set jd_ut1_start delta_t latitude longitude body:b ctx:p > day_events
julian_day year:i month:u day > d
"""


def load() -> ct.CDLL:
    """Load the explicit environment path, otherwise the repository library."""
    filename = {"darwin": "libricemath_sky_capi.dylib", "win32": "ricemath_sky_capi.dll"}.get(
        sys.platform,
        "libricemath_sky_capi.so",
    )
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    chosen = os.environ.get("RICEMATH_SKY_LIB", str(default))
    try:
        library = ct.CDLL(chosen)
    except OSError as error:
        message = f"Cannot load RICEMATH_SKY_LIB={chosen!r}; repository library: {default}"
        raise LibraryNotFoundError(message) from error
    for line in FUNCTIONS.replace(">\n", "> ").splitlines():
        if line:
            name, *parameters, _, output = line.split()
            function = getattr(library, "rm_sky_" + name)
            function.argtypes = [TYPES[t.split(":")[-1] if ":" in t else "d"] for t in parameters]
            function.argtypes += [ct.POINTER(TYPES[output]), ct.POINTER(TYPES["error_detail"])]
            function.restype = ct.c_int32
    for name, parameters, result in (
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_sky_" + name)
        function.argtypes, function.restype = parameters, result
    return library


LIB = load()
