# Copyright (c) 2026 Kevin J. Rice
"""ricemath-sky for Python: the compiled pyo3 module, otherwise the ctypes layer.

``import pyrmathsky`` uses ``pyrmathsky._native_pyo3`` when that compiled module can be imported
(the wheel holds it), and otherwise the standard-library ctypes layer over the C library.
``BACKEND`` names the layer in use. Both layers give the same public names, signatures, results
and errors.
"""

import dataclasses
import enum
import functools
import importlib
import types
import typing
from collections.abc import Callable
from types import ModuleType

from . import (
    _batch,
    _constellations,
    _eclipses,
    _events,
    _extra,
    _native,
    _planets,
    _positions,
    _sun_times,
    _time_frames,
)
from ._errors import InvalidInputError, NoConvergenceError, NoValueError, SkyError
from ._native import LibraryNotFoundError
from ._number_forms import _install
from ._uncertain import NearLimitWarning

__all__ = [
    "Apsis",
    "ApsisEvent",
    "BodyState",
    "CalendarDate",
    "DayEvents",
    "DayKind",
    "Ecliptic",
    "Equatorial",
    "Galactic",
    "Horizontal",
    "HourAngleDeclination",
    "InvalidInputError",
    "LibraryNotFoundError",
    "LocalContact",
    "LocalSolarEclipse",
    "LocalSolarEclipseKind",
    "LunarEclipse",
    "MoonApsis",
    "MoonIllumination",
    "MoonNode",
    "MoonPosition",
    "MoonQuarter",
    "NearLimitWarning",
    "NoConvergenceError",
    "NoValueError",
    "Nutation",
    "ObserverPosition",
    "Quarter",
    "ShadowRadii",
    "SkyError",
    "SkyPosition",
    "SolarEclipse",
    "SunPosition",
    "SunTimes",
    "Transit",
    "Twilight",
    "__version__",
    "angular_separation",
    "bright_limb_angle",
    "calendar_date",
    "constellation_at",
    "constellation_at_b1875",
    "day_of_week",
    "delta_t",
    "ecliptic_to_equatorial",
    "equation_of_time",
    "equatorial_to_ecliptic",
    "equatorial_to_galactic",
    "equatorial_to_horizontal",
    "equinox_solstice",
    "galactic_to_equatorial",
    "geocentric_observer",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
    "greenwich_mean_sidereal_time_batch",
    "horizontal_to_equatorial",
    "illuminated_fraction",
    "illuminated_fraction_batch",
    "jd_from_unix",
    "julian_day",
    "local_solar_eclipse",
    "lunar_shadow_radii",
    "mean_obliquity",
    "mean_obliquity_batch",
    "moon_horizontal",
    "moon_illumination",
    "moon_position",
    "moon_rise_set",
    "moon_topocentric",
    "next_apsis_kepler",
    "next_apsis_search",
    "next_lunar_eclipse",
    "next_moon_apsis",
    "next_moon_node",
    "next_moon_quarter",
    "next_solar_eclipse",
    "next_solar_longitude",
    "nutation",
    "parallactic_angle",
    "phase_angle",
    "planet_transit_search",
    "precess_equatorial",
    "refraction_from_apparent",
    "refraction_from_true",
    "rise_transit_set",
    "sun_horizontal",
    "sun_hour_angle",
    "sun_position",
    "sun_rise_set",
    "sun_times",
    "topocentric_equatorial",
    "tt_from_ut1",
    "tt_from_ut1_batch",
    "twilight",
    "unix_from_jd",
    "ut1_from_tt",
    "ut1_from_tt_batch",
]


def _ctypes_public(name: str) -> object:
    """Return the public object that a ctypes binding module made at import time."""
    for module in (
        _batch,
        _time_frames,
        _positions,
        _events,
        _eclipses,
        _planets,
        _constellations,
        _extra,
        _sun_times,
    ):
        if name in vars(module):
            return vars(module)[name]
    raise AttributeError(name)


def _load_pyo3() -> ModuleType | None:
    """Return the compiled module pyrmathsky._native_pyo3, or None when it cannot be imported."""
    try:
        return importlib.import_module("pyrmathsky._native_pyo3")
    except ImportError:
        return None


def _to_public(kind: object, value: object) -> object:
    """Convert a pyo3 tuple result to the ctypes layer's dataclass (enum fields included)."""
    if callable(kind) and not isinstance(kind, type):
        # A ctypes result converter (for example DayEvents): use the class it returns.
        kind = typing.get_type_hints(kind).get("return")
    if typing.get_origin(kind) in (types.UnionType, typing.Union):
        # An optional result: None stays None, otherwise use the dataclass of the union.
        members = [m for m in typing.get_args(kind) if m is not type(None)]
        if value is None or len(members) != 1:
            return value
        kind = members[0]
    if not (isinstance(kind, type) and dataclasses.is_dataclass(kind)):
        return value
    hints = typing.get_type_hints(kind)
    values = []
    for field, item in zip(
        dataclasses.fields(kind),
        typing.cast("tuple[object, ...]", value),
        strict=True,
    ):
        hint = hints[field.name]
        is_enum = isinstance(hint, type) and issubclass(hint, enum.Enum)
        values.append(hint(item) if is_enum and item is not None else item)
    return kind(*values)


def _pyo3_function(native: ModuleType, name: str) -> Callable[..., object]:
    """Wrap one pyo3 function with the ctypes signature and dataclass results."""
    ctypes_function = typing.cast("Callable[..., object]", _ctypes_public(name))
    native_function = getattr(native, name)
    kind = typing.get_type_hints(ctypes_function).get("return")
    convert = functools.partial(_to_public, kind)
    if ctypes_function is _eclipses.local_solar_eclipse:
        convert = _eclipses.from_values  # nested contacts

    @functools.wraps(ctypes_function)
    def call(*args: object, **kwargs: object) -> object:
        return convert(native_function(*args, **kwargs))

    return call


def _backend_function(backend: str, name: str) -> Callable[..., object]:
    """Return public function ``name`` of ``backend`` ("ctypes" or "pyo3"); tests use it."""
    if backend == "ctypes":
        return typing.cast("Callable[..., object]", _ctypes_public(name))
    native = _load_pyo3()
    if backend != "pyo3" or native is None:
        raise LookupError(backend)
    return _pyo3_function(native, name)


_PYO3 = _load_pyo3()
BACKEND = "ctypes" if _PYO3 is None else "pyo3"
_ERROR_NAMES = ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")
if _PYO3 is not None:
    SkyError, InvalidInputError, NoValueError, NoConvergenceError = (
        getattr(_PYO3, n) for n in _ERROR_NAMES
    )


def _public(name: str) -> object:
    """Return the public object of the layer in use: a pyo3 wrapper for each function."""
    found = _ctypes_public(name)
    if _PYO3 is not None and isinstance(found, types.FunctionType) and hasattr(_PYO3, name):
        return _pyo3_function(_PYO3, name)
    return found


Apsis = _public("Apsis")
ApsisEvent = _public("ApsisEvent")
BodyState = _public("BodyState")
CalendarDate = _public("CalendarDate")
DayEvents = _public("DayEvents")
DayKind = _public("DayKind")
Equatorial = _public("Equatorial")
Horizontal = _public("Horizontal")
LocalContact = _public("LocalContact")
LocalSolarEclipse = _public("LocalSolarEclipse")
LocalSolarEclipseKind = _public("LocalSolarEclipseKind")
MoonIllumination = _public("MoonIllumination")
MoonPosition = _public("MoonPosition")
MoonQuarter = _public("MoonQuarter")
Nutation = _public("Nutation")
ObserverPosition = _public("ObserverPosition")
Quarter = _public("Quarter")
SkyPosition = _public("SkyPosition")
SunPosition = _public("SunPosition")
SunTimes = _public("SunTimes")
Transit = _public("Transit")
Twilight = _public("Twilight")
angular_separation = _public("angular_separation")
bright_limb_angle = _public("bright_limb_angle")
calendar_date = _public("calendar_date")
constellation_at = _public("constellation_at")
constellation_at_b1875 = _public("constellation_at_b1875")
delta_t = _public("delta_t")
ecliptic_to_equatorial = _public("ecliptic_to_equatorial")
equatorial_to_horizontal = _public("equatorial_to_horizontal")
geocentric_observer = _public("geocentric_observer")
greenwich_apparent_sidereal_time = _public("greenwich_apparent_sidereal_time")
greenwich_mean_sidereal_time = _public("greenwich_mean_sidereal_time")
illuminated_fraction = _public("illuminated_fraction")
julian_day = _public("julian_day")
local_solar_eclipse = _public("local_solar_eclipse")
mean_obliquity = _public("mean_obliquity")
moon_illumination = _public("moon_illumination")
moon_horizontal = _public("moon_horizontal")
moon_position = _public("moon_position")
moon_rise_set = _public("moon_rise_set")
moon_topocentric = _public("moon_topocentric")
next_apsis_kepler = _public("next_apsis_kepler")
next_apsis_search = _public("next_apsis_search")
next_moon_quarter = _public("next_moon_quarter")
nutation = _public("nutation")
phase_angle = _public("phase_angle")
planet_transit_search = _public("planet_transit_search")
refraction_from_apparent = _public("refraction_from_apparent")
refraction_from_true = _public("refraction_from_true")
rise_transit_set = _public("rise_transit_set")
sun_position = _public("sun_position")
sun_rise_set = _public("sun_rise_set")
sun_times = _public("sun_times")
topocentric_equatorial = _public("topocentric_equatorial")
tt_from_ut1 = _public("tt_from_ut1")
twilight = _public("twilight")
ut1_from_tt = _public("ut1_from_tt")
Ecliptic = _public("Ecliptic")
Galactic = _public("Galactic")
HourAngleDeclination = _public("HourAngleDeclination")
LunarEclipse = _public("LunarEclipse")
MoonApsis = _public("MoonApsis")
MoonNode = _public("MoonNode")
ShadowRadii = _public("ShadowRadii")
SolarEclipse = _public("SolarEclipse")
day_of_week = _public("day_of_week")
jd_from_unix = _public("jd_from_unix")
unix_from_jd = _public("unix_from_jd")
equation_of_time = _public("equation_of_time")
sun_hour_angle = _public("sun_hour_angle")
sun_horizontal = _public("sun_horizontal")
next_moon_apsis = _public("next_moon_apsis")
next_moon_node = _public("next_moon_node")
next_lunar_eclipse = _public("next_lunar_eclipse")
next_solar_eclipse = _public("next_solar_eclipse")
next_solar_longitude = _public("next_solar_longitude")
equinox_solstice = _public("equinox_solstice")
parallactic_angle = _public("parallactic_angle")
equatorial_to_ecliptic = _public("equatorial_to_ecliptic")
horizontal_to_equatorial = _public("horizontal_to_equatorial")
precess_equatorial = _public("precess_equatorial")
equatorial_to_galactic = _public("equatorial_to_galactic")
galactic_to_equatorial = _public("galactic_to_equatorial")
lunar_shadow_radii = _public("lunar_shadow_radii")
__version__ = _native.LIB.rm_sky_version().decode()

<<<<<<< HEAD
mean_obliquity_batch = _batch.mean_obliquity_batch

greenwich_mean_sidereal_time_batch = _batch.greenwich_mean_sidereal_time_batch

illuminated_fraction_batch = _batch.illuminated_fraction_batch

tt_from_ut1_batch = _batch.tt_from_ut1_batch

ut1_from_tt_batch = _batch.ut1_from_tt_batch
=======
_install(globals())
>>>>>>> 0af1f99234d1ff6d6d3c1a95763ed6559b769345
