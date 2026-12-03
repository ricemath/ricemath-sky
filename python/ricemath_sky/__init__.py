# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _events, _native, _positions, _time_frames
from ._errors import InvalidInputError, NoConvergenceError, NoValueError, SkyError
from ._native import LibraryNotFoundError

CalendarDate = vars(_time_frames)["CalendarDate"]
Equatorial = vars(_time_frames)["Equatorial"]
Horizontal = vars(_time_frames)["Horizontal"]
Nutation = vars(_time_frames)["Nutation"]
angular_separation = vars(_time_frames)["angular_separation"]
calendar_date = vars(_time_frames)["calendar_date"]
delta_t = vars(_time_frames)["delta_t"]
ecliptic_to_equatorial = vars(_time_frames)["ecliptic_to_equatorial"]
equatorial_to_horizontal = vars(_time_frames)["equatorial_to_horizontal"]
greenwich_apparent_sidereal_time = vars(_time_frames)["greenwich_apparent_sidereal_time"]
greenwich_mean_sidereal_time = vars(_time_frames)["greenwich_mean_sidereal_time"]
julian_day = vars(_time_frames)["julian_day"]
mean_obliquity = vars(_time_frames)["mean_obliquity"]
nutation = vars(_time_frames)["nutation"]
tt_from_ut1 = vars(_time_frames)["tt_from_ut1"]
ut1_from_tt = vars(_time_frames)["ut1_from_tt"]

SunPosition = vars(_positions)["SunPosition"]
MoonPosition = vars(_positions)["MoonPosition"]
ObserverPosition = vars(_positions)["ObserverPosition"]
MoonIllumination = vars(_positions)["MoonIllumination"]
MoonQuarter = vars(_positions)["MoonQuarter"]
Quarter = vars(_positions)["Quarter"]
sun_position = vars(_positions)["sun_position"]
moon_position = vars(_positions)["moon_position"]
geocentric_observer = vars(_positions)["geocentric_observer"]
topocentric_equatorial = vars(_positions)["topocentric_equatorial"]
refraction_from_apparent = vars(_positions)["refraction_from_apparent"]
refraction_from_true = vars(_positions)["refraction_from_true"]
phase_angle = vars(_positions)["phase_angle"]
illuminated_fraction = vars(_positions)["illuminated_fraction"]
bright_limb_angle = vars(_positions)["bright_limb_angle"]
moon_illumination = vars(_positions)["moon_illumination"]
next_moon_quarter = vars(_positions)["next_moon_quarter"]
DayEvents = vars(_events)["DayEvents"]
BodyState = vars(_events)["BodyState"]
Twilight = vars(_events)["Twilight"]
sun_rise_set = vars(_events)["sun_rise_set"]
moon_rise_set = vars(_events)["moon_rise_set"]
twilight = vars(_events)["twilight"]
rise_transit_set = vars(_events)["rise_transit_set"]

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
__version__ = _native.LIB.rm_sky_version().decode()
