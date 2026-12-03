# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from ._errors import InvalidInputError, NoConvergenceError, NoValueError, SkyError
from ._native import LIB, LibraryNotFoundError
from ._time_frames import (
    CalendarDate,
    Equatorial,
    Horizontal,
    Nutation,
    angular_separation,
    calendar_date,
    delta_t,
    ecliptic_to_equatorial,
    equatorial_to_horizontal,
    greenwich_apparent_sidereal_time,
    greenwich_mean_sidereal_time,
    julian_day,
    mean_obliquity,
    nutation,
    tt_from_ut1,
    ut1_from_tt,
)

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
__version__ = LIB.rm_sky_version().decode()
