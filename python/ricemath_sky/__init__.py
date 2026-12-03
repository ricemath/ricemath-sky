# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _native, _time_frames
from ._errors import InvalidInputError, NoConvergenceError, NoValueError, SkyError
from ._native import LibraryNotFoundError

CalendarDate = getattr(_time_frames, "CalendarDate")
Equatorial = getattr(_time_frames, "Equatorial")
Horizontal = getattr(_time_frames, "Horizontal")
Nutation = getattr(_time_frames, "Nutation")
angular_separation = getattr(_time_frames, "angular_separation")
calendar_date = getattr(_time_frames, "calendar_date")
delta_t = getattr(_time_frames, "delta_t")
ecliptic_to_equatorial = getattr(_time_frames, "ecliptic_to_equatorial")
equatorial_to_horizontal = getattr(_time_frames, "equatorial_to_horizontal")
greenwich_apparent_sidereal_time = getattr(_time_frames, "greenwich_apparent_sidereal_time")
greenwich_mean_sidereal_time = getattr(_time_frames, "greenwich_mean_sidereal_time")
julian_day = getattr(_time_frames, "julian_day")
mean_obliquity = getattr(_time_frames, "mean_obliquity")
nutation = getattr(_time_frames, "nutation")
tt_from_ut1 = getattr(_time_frames, "tt_from_ut1")
ut1_from_tt = getattr(_time_frames, "ut1_from_tt")

__all__ = [
    "CalendarDate",
    "Equatorial",
    "Horizontal",
    "Nutation",
    "SkyError",
    "LibraryNotFoundError",
]
__all__ += ["InvalidInputError", "NoConvergenceError", "NoValueError", "__version__"]
__all__ += [
    "angular_separation",
    "calendar_date",
    "delta_t",
    "julian_day",
    "mean_obliquity",
    "nutation",
]
__all__ += ["ecliptic_to_equatorial", "equatorial_to_horizontal"]
__all__ += ["greenwich_apparent_sidereal_time", "greenwich_mean_sidereal_time"]
__all__ += ["tt_from_ut1", "ut1_from_tt"]
__version__ = _native.LIB.rm_sky_version().decode()
