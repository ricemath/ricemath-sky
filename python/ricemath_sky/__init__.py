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
]
__all__ += list(_time_frames.PUBLIC)
globals().update(
    (name, value)
    for module in (_errors, _native, _time_frames)
    for name, value in vars(module).items()
    if name in __all__
)
__version__ = _native.LIB.rm_sky_version().decode()
