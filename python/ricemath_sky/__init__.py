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
globals().update(_EXPORTS)
__all__ = list(_EXPORTS)
__all__ += ["__version__"]
__version__ = _native.LIB.rm_sky_version().decode()
