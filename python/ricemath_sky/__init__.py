# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _errors, _native, _time_frames

__all__ = ["CalendarDate", "Equatorial", "Horizontal", "Nutation"]
__all__ += ["InvalidInputError", "NoConvergenceError", "NoValueError", "SkyError"]
__all__ += ["LibraryNotFoundError", "__version__", "calendar_date", "delta_t", "julian_day"]
__all__ += ["angular_separation", "mean_obliquity", "nutation", "tt_from_ut1", "ut1_from_tt"]
__all__ += ["ecliptic_to_equatorial", "equatorial_to_horizontal"]
__all__ += ["greenwich_apparent_sidereal_time", "greenwich_mean_sidereal_time"]
CalendarDate = getattr(_time_frames, "CalendarDate")
Equatorial = getattr(_time_frames, "Equatorial")
Horizontal = getattr(_time_frames, "Horizontal")
Nutation = getattr(_time_frames, "Nutation")
calendar_date = getattr(_time_frames, "calendar_date")
delta_t = getattr(_time_frames, "delta_t")
julian_day = getattr(_time_frames, "julian_day")
angular_separation = getattr(_time_frames, "angular_separation")
mean_obliquity = getattr(_time_frames, "mean_obliquity")
nutation = getattr(_time_frames, "nutation")
tt_from_ut1 = getattr(_time_frames, "tt_from_ut1")
ut1_from_tt = getattr(_time_frames, "ut1_from_tt")
ecliptic_to_equatorial = getattr(_time_frames, "ecliptic_to_equatorial")
equatorial_to_horizontal = getattr(_time_frames, "equatorial_to_horizontal")
greenwich_apparent_sidereal_time = getattr(_time_frames, "greenwich_apparent_sidereal_time")
greenwich_mean_sidereal_time = getattr(_time_frames, "greenwich_mean_sidereal_time")
InvalidInputError = getattr(_errors, "InvalidInputError")
NoConvergenceError = getattr(_errors, "NoConvergenceError")
NoValueError = getattr(_errors, "NoValueError")
SkyError = getattr(_errors, "SkyError")
LibraryNotFoundError = getattr(_native, "LibraryNotFoundError")
__version__ = _native.LIB.rm_sky_version().decode()
