# Copyright (c) 2026 Kevin J. Rice
"""Translate each call's C detail into a Python exception."""

import ctypes as ct

from ._native import LIB

POSITION_UNIT = 256


class SkyError(Exception):
    """A C error with its argument position and diagnostic detail."""

    def __init__(self, code: int, detail: ct.Structure) -> None:
        """Copy diagnostics from the caller's detail."""
        self.code = code
        self.kind = LIB.rm_sky_error_kind(code)
        self.kind_name = LIB.rm_sky_error_kind_name(code).decode()
        self.position = (code >> 8) - 1 if code >= POSITION_UNIT else -1
        self.field, self.reason = detail.field.decode(), detail.reason.decode()
        super().__init__(f"{self.kind_name}: {self.field}: {self.reason}")


class InvalidInputError(SkyError, ValueError):
    """An input is invalid or outside its supported range."""


class NoValueError(SkyError, ArithmeticError):
    """The requested value does not exist."""


class NoConvergenceError(SkyError, ArithmeticError):
    """The numerical search did not converge."""


def check(code: int, detail: ct.Structure) -> None:
    """Raise the corresponding exception on failure."""
    if code:
        error = {1: InvalidInputError, 2: NoValueError, 3: NoConvergenceError}.get(
            LIB.rm_sky_error_kind(code),
            SkyError,
        )
        raise error(code, detail)
