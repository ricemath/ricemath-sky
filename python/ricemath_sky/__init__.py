# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _errors, _native, _time_frames

_EXPORTS = {
    name: getattr(module, name)
    for module, names in (
        (_time_frames, ("CalendarDate", "Equatorial", "Horizontal", "Nutation")),
        (_time_frames, _time_frames.PUBLIC),
        (_errors, ("SkyError", "InvalidInputError", "NoValueError", "NoConvergenceError")),
        (_native, ("LibraryNotFoundError",)),
    )
    for name in names
}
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
__version__ = _native.LIB.rm_sky_version().decode()


def __getattr__(name: str) -> object:
    """Resolve the public bindings generated from the C signature table."""
    try:
        return _EXPORTS[name]
    except KeyError as error:
        raise AttributeError(name) from error
