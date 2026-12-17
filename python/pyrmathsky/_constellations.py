# Copyright (c) 2026 Kevin J. Rice
"""Constellation lookup in caller-supplied boundary rows; angles in radians, TT Julian days."""

import ctypes as ct
from collections.abc import Sequence

from ._errors import check
from ._native import LIB, TYPES

Row = tuple[float, float, float, str | bytes]
_LABEL_LEN = 3


class _Boundary(ct.Structure):
    """Mirror rm_sky_constellation_boundary."""

    _fields_ = (
        ("ra_low", ct.c_double),
        ("ra_high", ct.c_double),
        ("dec_low", ct.c_double),
        ("abbreviation", ct.c_uint8 * 3),
    )


class _Match(ct.Structure):
    """Mirror rm_sky_constellation."""

    _fields_ = (("has_match", ct.c_int32), ("abbreviation", ct.c_uint8 * 3))


_COMMON = (
    ct.POINTER(_Boundary),
    ct.c_size_t,
    ct.POINTER(_Match),
    ct.POINTER(TYPES["error_detail"]),
)
_D = ct.c_double
LIB.rm_sky_constellation_at.argtypes = [_D, _D, _D, *_COMMON]
LIB.rm_sky_constellation_at_b1875.argtypes = [_D, _D, *_COMMON]
LIB.rm_sky_constellation_at.restype = ct.c_int32
LIB.rm_sky_constellation_at_b1875.restype = ct.c_int32


def _rows(boundaries: Sequence[Row]) -> ct.Array[_Boundary]:
    """Copy the boundary rows to a C array; a label is three ASCII characters or bytes."""
    array = (_Boundary * len(boundaries))()
    for index, (ra_low, ra_high, dec_low, label) in enumerate(boundaries):
        data = label.encode("ascii") if isinstance(label, str) else bytes(label)
        if len(data) != _LABEL_LEN:
            message = "a boundary label is three bytes"
            raise ValueError(message)
        array[index] = _Boundary(ra_low, ra_high, dec_low, (ct.c_uint8 * 3)(*data))
    return array


def _label(result: _Match) -> str | None:
    """Return the label of a match as text, or None."""
    return bytes(result.abbreviation).decode("ascii") if result.has_match else None


def constellation_at(
    right_ascension: float,
    declination: float,
    jd_tt: float,
    boundaries: Sequence[Row],
) -> str | None:
    """Constellation label of a direction of the equinox of jd_tt, or None; rows are B1875.0."""
    rows, detail, result = _rows(boundaries), TYPES["error_detail"](), _Match()
    code = LIB.rm_sky_constellation_at(
        right_ascension,
        declination,
        jd_tt,
        rows,
        len(rows),
        ct.byref(result),
        ct.byref(detail),
    )
    check(code, detail)
    return _label(result)


def constellation_at_b1875(
    right_ascension: float,
    declination: float,
    boundaries: Sequence[Row],
) -> str | None:
    """Constellation label of a B1875.0 direction, or None."""
    rows, detail, result = _rows(boundaries), TYPES["error_detail"](), _Match()
    code = LIB.rm_sky_constellation_at_b1875(
        right_ascension,
        declination,
        rows,
        len(rows),
        ct.byref(result),
        ct.byref(detail),
    )
    check(code, detail)
    return _label(result)
