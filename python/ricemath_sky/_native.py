"""Mirror the C ABI and load its shared library."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository shared library cannot be loaded."""


TYPES = {
    name: getattr(ct, name)
    for name in (
        "c_int32",
        "c_uint32",
        "c_uint64",
        "c_double",
        "c_void_p",
    )
}
# Header order; fields use name:type. Character arrays carry their length.
_LAYOUTS = """
rm_sky_error_detail code:c_int32 set:c_uint32 expected:c_uint64 found:c_uint64 index:c_uint64 expected_value:c_double found_value:c_double field[32]:char reason[128]:char
rm_sky_equatorial right_ascension:c_double declination:c_double
rm_sky_horizontal azimuth:c_double altitude:c_double
rm_sky_nutation_values longitude:c_double obliquity:c_double
rm_sky_calendar_date_values year:c_int32 month:c_uint32 day:c_double
rm_sky_sun_position_values true_longitude:c_double apparent_longitude:c_double distance:c_double right_ascension:c_double declination:c_double
rm_sky_moon_position_values longitude:c_double latitude:c_double distance:c_double parallax:c_double apparent_longitude:c_double right_ascension:c_double declination:c_double
rm_sky_observer_position rho_sin:c_double rho_cos:c_double
rm_sky_moon_illumination_values elongation:c_double phase_angle:c_double illuminated_fraction:c_double
rm_sky_moon_quarter quarter:c_int32 jd_tt:c_double
rm_sky_body_state right_ascension:c_double declination:c_double standard_altitude:c_double
rm_sky_day_events rise:c_double transit:c_double set:c_double has_rise:c_int32 has_transit:c_int32 has_set:c_int32
"""
for _line in _LAYOUTS.splitlines():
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
        TYPES[_name] = type(_name, (ct.Structure,), {"_fields_": _layout})
TYPES["rm_sky_body_fn"] = ct.CFUNCTYPE(
    ct.c_int32,
    ct.c_void_p,
    ct.c_double,
    ct.POINTER(TYPES["rm_sky_body_state"]),
)
globals().update({name: value for name, value in TYPES.items() if name.startswith("rm_sky_")})
# One table: function name, input names/types, output type.
FUNCTIONS = (
    ("calendar_date", (("jd", "c_double"),), "rm_sky_calendar_date_values"),
    ("delta_t", (("year", "c_double"),), "c_double"),
    ("tt_from_ut1", (("jd_ut1", "c_double"), ("delta_t", "c_double")), "c_double"),
    ("ut1_from_tt", (("jd_tt", "c_double"), ("delta_t", "c_double")), "c_double"),
    ("mean_obliquity", (("jd_tt", "c_double"),), "c_double"),
    ("nutation", (("jd_tt", "c_double"),), "rm_sky_nutation_values"),
    (
        "ecliptic_to_equatorial",
        (("longitude", "c_double"), ("latitude", "c_double"), ("obliquity", "c_double")),
        "rm_sky_equatorial",
    ),
    (
        "equatorial_to_horizontal",
        (("hour_angle", "c_double"), ("declination", "c_double"), ("latitude", "c_double")),
        "rm_sky_horizontal",
    ),
    ("greenwich_mean_sidereal_time", (("jd_ut1", "c_double"),), "c_double"),
    (
        "greenwich_apparent_sidereal_time",
        (("jd_ut1", "c_double"), ("jd_tt", "c_double")),
        "c_double",
    ),
    (
        "angular_separation",
        (("ra1", "c_double"), ("dec1", "c_double"), ("ra2", "c_double"), ("dec2", "c_double")),
        "c_double",
    ),
    ("sun_position", (("jd_tt", "c_double"),), "rm_sky_sun_position_values"),
    ("moon_position", (("jd_tt", "c_double"),), "rm_sky_moon_position_values"),
    (
        "geocentric_observer",
        (("latitude", "c_double"), ("height_m", "c_double")),
        "rm_sky_observer_position",
    ),
    (
        "topocentric_equatorial",
        (
            ("right_ascension", "c_double"),
            ("declination", "c_double"),
            ("distance_km", "c_double"),
            ("latitude", "c_double"),
            ("height_m", "c_double"),
            ("local_sidereal_time", "c_double"),
        ),
        "rm_sky_equatorial",
    ),
    (
        "refraction_from_apparent",
        (("altitude", "c_double"), ("pressure_hpa", "c_double"), ("temperature_c", "c_double")),
        "c_double",
    ),
    (
        "refraction_from_true",
        (("altitude", "c_double"), ("pressure_hpa", "c_double"), ("temperature_c", "c_double")),
        "c_double",
    ),
    (
        "phase_angle",
        (
            ("elongation", "c_double"),
            ("sun_distance_km", "c_double"),
            ("moon_distance_km", "c_double"),
        ),
        "c_double",
    ),
    ("illuminated_fraction", (("phase_angle", "c_double"),), "c_double"),
    (
        "bright_limb_angle",
        (
            ("sun_right_ascension", "c_double"),
            ("sun_declination", "c_double"),
            ("moon_right_ascension", "c_double"),
            ("moon_declination", "c_double"),
        ),
        "c_double",
    ),
    ("moon_illumination", (("jd_tt", "c_double"),), "rm_sky_moon_illumination_values"),
    ("next_moon_quarter", (("jd_tt", "c_double"),), "rm_sky_moon_quarter"),
    (
        "sun_rise_set",
        (
            ("jd_ut1_start", "c_double"),
            ("delta_t", "c_double"),
            ("latitude", "c_double"),
            ("longitude", "c_double"),
        ),
        "rm_sky_day_events",
    ),
    (
        "moon_rise_set",
        (
            ("jd_ut1_start", "c_double"),
            ("delta_t", "c_double"),
            ("latitude", "c_double"),
            ("longitude", "c_double"),
        ),
        "rm_sky_day_events",
    ),
    (
        "twilight",
        (
            ("jd_ut1_start", "c_double"),
            ("delta_t", "c_double"),
            ("latitude", "c_double"),
            ("longitude", "c_double"),
            ("kind", "c_int32"),
        ),
        "rm_sky_day_events",
    ),
    (
        "rise_transit_set",
        (
            ("jd_ut1_start", "c_double"),
            ("delta_t", "c_double"),
            ("latitude", "c_double"),
            ("longitude", "c_double"),
            ("body", "rm_sky_body_fn"),
            ("ctx", "c_void_p"),
        ),
        "rm_sky_day_events",
    ),
    ("julian_day", (("year", "c_int32"), ("month", "c_uint32"), ("day", "c_double")), "c_double"),
)


def load() -> ct.CDLL:
    """Load the explicit environment path, otherwise the repository library."""
    filename = {"darwin": "libricemath_sky_capi.dylib", "win32": "ricemath_sky_capi.dll"}.get(
        sys.platform, "libricemath_sky_capi.so"
    )
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    chosen = os.environ.get("RICEMATH_SKY_LIB", str(default))
    try:
        library = ct.CDLL(chosen)
    except OSError as error:
        message = f"Cannot load RICEMATH_SKY_LIB={chosen!r}; repository library: {default}"
        raise LibraryNotFoundError(message) from error
    for name, parameters, output in FUNCTIONS:
        function = getattr(library, "rm_sky_" + name)
        function.argtypes = [TYPES[t] for _, t in parameters] + [
            ct.POINTER(TYPES[output]),
            ct.POINTER(TYPES["rm_sky_error_detail"]),
        ]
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
