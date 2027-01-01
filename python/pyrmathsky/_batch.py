# Copyright (c) 2026 Kevin J. Rice
"""Evaluate native scalar table calls with caller-owned double buffers."""

from __future__ import annotations

import ctypes as ct
import sys
from typing import cast

from ._errors import SkyError, check
from ._native import LIB, TYPES


def _view(value: object, *, writable: bool = False) -> memoryview[float]:
    """Require a one-dimensional buffer of native doubles."""
    view = memoryview(cast("memoryview[float]", value))
    native = "<d" if sys.byteorder == "little" else ">d"
    if view.ndim != 1 or view.format not in {"d", "@d", "=d", native}:
        msg = "batch buffers must be one-dimensional native doubles"
        raise TypeError(msg)
    if writable and view.readonly:
        msg = "batch output buffer must be writable"
        raise TypeError(msg)
    normalized = view if view.format == "d" else view.cast("B").cast("d")
    return cast("memoryview[float]", normalized)


def _call(name: str, inputs: tuple[object, ...], out: object) -> None:
    """Validate buffers, call C once, and copy all rows before raising errors."""
    views = [_view(value) for value in inputs]
    target = _view(out, writable=True)
    if any(len(view) != len(target) for view in views):
        msg = "batch input and output lengths must match"
        raise ValueError(msg)
    arrays = [(ct.c_double * len(view)).from_buffer_copy(view.tobytes()) for view in views]
    result = (ct.c_double * len(target))()
    function = getattr(LIB, "rm_sky_" + name + "_batch")
    pointer = ct.POINTER(ct.c_double)
    function.argtypes = [item for _ in arrays for item in (pointer, ct.c_size_t)] + [
        pointer,
        ct.c_size_t,
        ct.POINTER(TYPES["error_detail"]),
    ]
    function.restype = ct.c_int32
    arguments = [item for array in arrays for item in (array, len(array))]
    detail = TYPES["error_detail"]()
    code = function(*arguments, result, len(target), ct.byref(detail))
    for index, value in enumerate(result):
        target[index] = value
    try:
        check(code, detail)
    except SkyError as error:
        error.index = detail.index if detail.set & 4 else None
        package = sys.modules[cast("str", __package__)]
        kind = getattr(package, type(error).__name__)
        if kind is type(error):
            raise
        converted = kind(str(error))
        for field in ("code", "kind", "kind_name", "position", "field", "reason", "index"):
            setattr(converted, field, getattr(error, field))
        raise converted from error


def mean_obliquity_batch(jd_tt: object, out: object) -> None:
    """Write scalar-identical rows into a writable native-double buffer.

    All buffers must have equal lengths. Failed rows get NaN. After all rows
    are written, the first scalar exception is raised with its row index.
    """
    _call("mean_obliquity", (jd_tt,), out)


def greenwich_mean_sidereal_time_batch(jd_ut1: object, out: object) -> None:
    """Write scalar-identical rows into a writable native-double buffer.

    All buffers must have equal lengths. Failed rows get NaN. After all rows
    are written, the first scalar exception is raised with its row index.
    """
    _call("greenwich_mean_sidereal_time", (jd_ut1,), out)


def illuminated_fraction_batch(phase_angle: object, out: object) -> None:
    """Write scalar-identical rows into a writable native-double buffer.

    All buffers must have equal lengths. Failed rows get NaN. After all rows
    are written, the first scalar exception is raised with its row index.
    """
    _call("illuminated_fraction", (phase_angle,), out)


def tt_from_ut1_batch(jd_ut1: object, delta_t: object, out: object) -> None:
    """Write scalar-identical rows into a writable native-double buffer.

    All buffers must have equal lengths. Failed rows get NaN. After all rows
    are written, the first scalar exception is raised with its row index.
    """
    _call("tt_from_ut1", (jd_ut1, delta_t), out)


def ut1_from_tt_batch(jd_tt: object, delta_t: object, out: object) -> None:
    """Write scalar-identical rows into a writable native-double buffer.

    All buffers must have equal lengths. Failed rows get NaN. After all rows
    are written, the first scalar exception is raised with its row index.
    """
    _call("ut1_from_tt", (jd_tt, delta_t), out)
