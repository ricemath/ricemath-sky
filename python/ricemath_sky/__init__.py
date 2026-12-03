# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _errors, _native, _time_frames

__all__ = [
    "CalendarDate",
    "Equatorial",
    "Horizontal",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "Nutation",
    "SkyError",
    "__version__",
    "angular_separation",
    "calendar_date",
    "delta_t",
    "ecliptic_to_equatorial",
    "equatorial_to_horizontal",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
    "julian_day",
    "mean_obliquity",
    "nutation",
    "tt_from_ut1",
    "ut1_from_tt",
]
CalendarDate, Equatorial, Horizontal, Nutation = (
    _time_frames.__dict__[name] for name in ("CalendarDate", "Equatorial", "Horizontal", "Nutation")
)
calendar_date = _time_frames.__dict__["calendar_date"]
delta_t = _time_frames.__dict__["delta_t"]
julian_day = _time_frames.__dict__["julian_day"]
angular_separation = _time_frames.__dict__["angular_separation"]
mean_obliquity = _time_frames.__dict__["mean_obliquity"]
nutation = _time_frames.__dict__["nutation"]
tt_from_ut1 = _time_frames.__dict__["tt_from_ut1"]
ut1_from_tt = _time_frames.__dict__["ut1_from_tt"]
ecliptic_to_equatorial = _time_frames.__dict__["ecliptic_to_equatorial"]
equatorial_to_horizontal = _time_frames.__dict__["equatorial_to_horizontal"]
greenwich_apparent_sidereal_time = _time_frames.__dict__["greenwich_apparent_sidereal_time"]
greenwich_mean_sidereal_time = _time_frames.__dict__["greenwich_mean_sidereal_time"]
InvalidInputError = _errors.InvalidInputError
NoConvergenceError = _errors.NoConvergenceError
NoValueError = _errors.NoValueError
SkyError = _errors.SkyError
LibraryNotFoundError = _native.LibraryNotFoundError
__version__ = _native.LIB.rm_sky_version().decode()
