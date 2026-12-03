# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings for ricemath-sky."""

from . import _errors, _native, _time_frames

_EXPORTS = """
CalendarDate Nutation Equatorial Horizontal SkyError InvalidInputError NoValueError
NoConvergenceError LibraryNotFoundError __version__
"""
_EXTRA = _EXPORTS.split()
__all__ = []
__all__.extend(_time_frames.PUBLIC)
__all__.extend(_EXTRA)
for _module in (_errors, _native, _time_frames):
    globals().update({name: getattr(_module, name) for name in __all__ if hasattr(_module, name)})
__version__ = _native.LIB.rm_sky_version().decode()
