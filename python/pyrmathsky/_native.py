# Copyright (c) 2026 Kevin J. Rice
"""Mirror the C ABI and load its shared library."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository shared library cannot be loaded."""


TYPES: dict[str, type] = dict(
    zip("iuqdp", (ct.c_int32, ct.c_uint32, ct.c_uint64, ct.c_double, ct.c_void_p), strict=True),
)
_LAYOUTS = """
error_detail code:i set:u expected:q found:q index:q expected_value:d found_value:d field:char32
reason:char128; equatorial right_ascension:d declination:d; horizontal azimuth:d altitude:d;
nutation_values longitude:d obliquity:d; calendar_date_values year:i month:u day:d;
sun_position_values true_longitude:d apparent_longitude:d distance:d right_ascension:d
declination:d; moon_position_values longitude:d latitude:d distance:d parallax:d
apparent_longitude:d right_ascension:d declination:d; observer_position rho_sin:d rho_cos:d;
moon_illumination_values elongation:d phase_angle:d illuminated_fraction:d; moon_quarter quarter:i
jd_tt:d; body_state right_ascension:d declination:d standard_altitude:d; day_events rise:d transit:d
set:d has_rise:i has_transit:i has_set:i;
local_eclipse has_eclipse:i has_second_contact:i has_third_contact:i kind:i maximum_jd_tt:d
maximum_sun_altitude:d magnitude:d moon_sun_ratio:d first_contact_jd_tt:d
first_contact_sun_altitude:d second_contact_jd_tt:d second_contact_sun_altitude:d
third_contact_jd_tt:d third_contact_sun_altitude:d fourth_contact_jd_tt:d
fourth_contact_sun_altitude:d;
ecliptic longitude:d latitude:d; hour_angle_declination hour_angle:d declination:d;
galactic longitude:d latitude:d; moon_apsis perigee:i jd_tt:d distance:d;
moon_node ascending:i jd_tt:d; lunar_eclipse kind:i jd_tt:d separation:d umbral_magnitude:d
penumbral_magnitude:d; solar_eclipse kind:i jd_tt:d axis_distance:d;
sun_times_values sunrise:d noon:d sunset:d civil_dawn:d civil_dusk:d nautical_dawn:d
nautical_dusk:d astronomical_dawn:d astronomical_dusk:d has_sunrise:i has_noon:i has_sunset:i
has_civil_dawn:i has_civil_dusk:i has_nautical_dawn:i has_nautical_dusk:i has_astronomical_dawn:i
has_astronomical_dusk:i day_length:d kind:i delta_t:d
"""
TYPES.update({"s": ct.c_char_p, "char32": ct.c_char * 32, "char128": ct.c_char * 128})
for _line in _LAYOUTS.split(";"):
    _name, *_fields = _line.split()
    _layout = [(n, TYPES[t]) for n, t in (entry.split(":") for entry in _fields)]
    TYPES[_name] = type("rm_sky_" + _name, (ct.Structure,), {"_fields_": _layout})
rm_sky_body_fn = ct.CFUNCTYPE(ct.c_int32, ct.c_void_p, ct.c_double, ct.POINTER(TYPES["body_state"]))
globals().update({"rm_sky_" + name: value for name, value in TYPES.items() if len(name) > 1})
TYPES["b"] = rm_sky_body_fn
# One table of all fallible functions, their named inputs, and outputs.
FUNCTIONS = """
calendar_date jd > calendar_date_values;delta_t year > d;tt_from_ut1 jd_ut1 delta_t > d;ut1_from_tt
jd_tt delta_t > d;mean_obliquity jd_tt > d;nutation jd_tt > nutation_values;ecliptic_to_equatorial
longitude latitude obliquity > equatorial;equatorial_to_horizontal hour_angle declination latitude >
horizontal;greenwich_mean_sidereal_time jd_ut1 > d;greenwich_apparent_sidereal_time jd_ut1 jd_tt >
d;angular_separation ra1 dec1 ra2 dec2 > d;sun_position jd_tt > sun_position_values;moon_position
jd_tt > moon_position_values;geocentric_observer latitude height_m >
observer_position;topocentric_equatorial right_ascension declination distance_km latitude height_m
local_sidereal_time > equatorial;refraction_from_apparent altitude pressure_hpa temperature_c >
d;refraction_from_true altitude pressure_hpa temperature_c > d;phase_angle elongation
sun_distance_km moon_distance_km > d;illuminated_fraction phase_angle > d;bright_limb_angle
sun_right_ascension sun_declination moon_right_ascension moon_declination > d;moon_illumination
jd_tt > moon_illumination_values;next_moon_quarter jd_tt > moon_quarter;sun_rise_set jd_ut1_start
delta_t latitude longitude > day_events;moon_rise_set jd_ut1_start delta_t latitude longitude >
day_events;twilight jd_ut1_start delta_t latitude longitude kind:i > day_events;rise_transit_set
jd_ut1_start delta_t latitude longitude body:b ctx:p > day_events;julian_day year:i month:u day > d;
moon_topocentric jd_ut1 delta_t latitude longitude height_m > equatorial;
moon_horizontal jd_ut1 delta_t latitude longitude height_m > horizontal;
error_kind code:i = i;error_kind_name code:i = s;version = s;local_solar_eclipse
jd_tt delta_t latitude longitude height_m > local_eclipse;
day_of_week jd > u;jd_from_unix seconds > d;unix_from_jd jd > d;equation_of_time jd_tt > d;
sun_hour_angle jd_ut1 delta_t longitude > d;sun_horizontal jd_ut1 delta_t latitude longitude >
horizontal;next_moon_apsis jd_tt > moon_apsis;next_moon_node jd_tt > moon_node;next_lunar_eclipse
jd_tt > lunar_eclipse;next_solar_eclipse jd_tt > solar_eclipse;next_solar_longitude jd_tt longitude
> d;equinox_solstice year:i k:u > d;parallactic_angle hour_angle declination latitude > d;
equatorial_to_ecliptic right_ascension declination obliquity > ecliptic;horizontal_to_equatorial
azimuth altitude latitude > hour_angle_declination;precess_equatorial right_ascension declination
jd_tt_from jd_tt_to > equatorial;equatorial_to_galactic right_ascension declination >
galactic;galactic_to_equatorial longitude latitude > equatorial;
sun_times year:i month:i day:i utc_offset_hours latitude_deg longitude_deg > sun_times_values
"""


def _module_file() -> str | None:
    """Return the file of the pyo3 module without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return None if spec is None else spec.origin


def load() -> ct.CDLL:
    """Load RICEMATH_SKY_LIB, _lib/, the repository library, then the pyo3 module file."""
    filename = "libricemath_sky_capi" + (".dylib" if sys.platform == "darwin" else ".so")
    if sys.platform == "win32":
        filename = "ricemath_sky_capi.dll"
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_SKY_LIB")
    module = _module_file()
    if explicit:
        chosen = explicit
    elif bundled.is_file():
        chosen = str(bundled)
    elif default.is_file() or module is None:
        chosen = str(default)
    else:
        chosen = module
    try:
        library = ct.CDLL(chosen)
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_SKY_LIB={explicit!r}; wheel library: {bundled}; "
            f"repository library: {default}; pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message) from error
    for line in FUNCTIONS.split(";"):
        name, *parameters, marker, output = line.split()
        function = getattr(library, "rm_sky_" + name)
        arguments = [TYPES[t.split(":")[-1] if ":" in t else "d"] for t in parameters]
        if marker == ">":
            arguments += [ct.POINTER(TYPES[output]), ct.POINTER(TYPES["error_detail"])]
        for attribute, value in (
            ("argtypes", arguments),
            ("restype", TYPES[output] if marker == "=" else ct.c_int32),
        ):
            setattr(function, attribute, value)
    return library


LIB = load()
