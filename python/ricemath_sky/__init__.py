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
for _module in (_errors, _native, _time_frames):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
__version__ = _native.LIB.rm_sky_version().decode()
