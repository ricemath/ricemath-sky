# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _events, _native, _positions, _time_frames
from ._errors import InvalidInputError, NoConvergenceError, NoValueError, SkyError
from ._native import LibraryNotFoundError

__all__ = [
    "BodyState",
    "CalendarDate",
    "DayEvents",
    "Equatorial",
    "Horizontal",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MoonIllumination",
    "MoonPosition",
    "MoonQuarter",
    "NoConvergenceError",
    "NoValueError",
    "Nutation",
    "ObserverPosition",
    "Quarter",
    "SkyError",
    "SunPosition",
    "Twilight",
    "__version__",
    "angular_separation",
    "bright_limb_angle",
    "calendar_date",
    "delta_t",
    "ecliptic_to_equatorial",
    "equatorial_to_horizontal",
    "geocentric_observer",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
    "illuminated_fraction",
    "julian_day",
    "mean_obliquity",
    "moon_illumination",
    "moon_position",
    "moon_rise_set",
    "next_moon_quarter",
    "nutation",
    "phase_angle",
    "refraction_from_apparent",
    "refraction_from_true",
    "rise_transit_set",
    "sun_position",
    "sun_rise_set",
    "topocentric_equatorial",
    "tt_from_ut1",
    "twilight",
    "ut1_from_tt",
]


def _public(name: str) -> object:
    """Return the public object that a binding module made at import time."""
    for module in (_time_frames, _positions, _events):
        if name in vars(module):
            return vars(module)[name]
    raise AttributeError(name)


BodyState = _public("BodyState")
CalendarDate = _public("CalendarDate")
DayEvents = _public("DayEvents")
Equatorial = _public("Equatorial")
Horizontal = _public("Horizontal")
MoonIllumination = _public("MoonIllumination")
MoonPosition = _public("MoonPosition")
MoonQuarter = _public("MoonQuarter")
Nutation = _public("Nutation")
ObserverPosition = _public("ObserverPosition")
Quarter = _public("Quarter")
SunPosition = _public("SunPosition")
Twilight = _public("Twilight")
angular_separation = _public("angular_separation")
bright_limb_angle = _public("bright_limb_angle")
calendar_date = _public("calendar_date")
delta_t = _public("delta_t")
ecliptic_to_equatorial = _public("ecliptic_to_equatorial")
equatorial_to_horizontal = _public("equatorial_to_horizontal")
geocentric_observer = _public("geocentric_observer")
greenwich_apparent_sidereal_time = _public("greenwich_apparent_sidereal_time")
greenwich_mean_sidereal_time = _public("greenwich_mean_sidereal_time")
illuminated_fraction = _public("illuminated_fraction")
julian_day = _public("julian_day")
mean_obliquity = _public("mean_obliquity")
moon_illumination = _public("moon_illumination")
moon_position = _public("moon_position")
moon_rise_set = _public("moon_rise_set")
next_moon_quarter = _public("next_moon_quarter")
nutation = _public("nutation")
phase_angle = _public("phase_angle")
refraction_from_apparent = _public("refraction_from_apparent")
refraction_from_true = _public("refraction_from_true")
rise_transit_set = _public("rise_transit_set")
sun_position = _public("sun_position")
sun_rise_set = _public("sun_rise_set")
topocentric_equatorial = _public("topocentric_equatorial")
tt_from_ut1 = _public("tt_from_ut1")
twilight = _public("twilight")
ut1_from_tt = _public("ut1_from_tt")
__version__ = _native.LIB.rm_sky_version().decode()
