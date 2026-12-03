# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _errors, _native, _time_frames

__all__ = ["CalendarDate", "Equatorial", "Horizontal", "Nutation"]
__all__ += ["InvalidInputError", "NoConvergenceError", "NoValueError", "SkyError"]
__all__ += ["LibraryNotFoundError", "__version__", "calendar_date", "delta_t", "julian_day"]
__all__ += ["mean_obliquity", "nutation", "tt_from_ut1", "ut1_from_tt"]
__all__ += ["ecliptic_to_equatorial", "equatorial_to_horizontal"]
__all__ += [
    "angular_separation",
    "greenwich_apparent_sidereal_time",
    "greenwich_mean_sidereal_time",
]
for _module in (_errors, _native, _time_frames):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
__version__ = _native.LIB.rm_sky_version().decode()
