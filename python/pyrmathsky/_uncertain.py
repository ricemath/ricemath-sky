# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: C901, PLR0912, PLR0913, PLR0915, PLR0917
# pyright: reportAttributeAccessIssue=false, reportArgumentType=false, reportOperatorIssue=false
"""Accept duck-typed measured arguments by calling the C `_propagate` exports.

A measured object has `nominal` and `std_dev`, and supports subtraction, multiplication by a
float and addition. It may offer `covariance(other)` returning the covariance with another
measured object. Nothing here imports a measured-number package.
"""

import ctypes as ct
import dataclasses
import math
import warnings
from collections.abc import Callable, Mapping

from ._errors import check
from ._native import LIB, TYPES


class NearLimitWarning(UserWarning):
    """An input or a seam is near a limit, so the standard deviation is less reliable."""


_NOTE_UNAVAILABLE = 2
_UNAVAILABLE_STATUS = 8
_EXTENDED: dict[type, type] = {}
_READY: set[str] = set()
LIB.rm_sky_note_text.restype = ct.c_char_p
LIB.rm_sky_note_text.argtypes = [ct.c_int32]


def is_measured(value: object) -> bool:
    """Return whether the value offers nominal and std_dev."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _function(name: str, integers: int) -> Callable[..., int] | None:
    """Return the `_propagate` export with its argument types, or None when it is absent."""
    function = getattr(LIB, f"rm_sky_{name}_propagate", None)
    if function is None:
        return None
    if name not in _READY:
        pointer = ct.POINTER(ct.c_double)
        function.argtypes = [
            *[ct.c_int32] * integers,
            *[pointer] * 5,
            ct.POINTER(ct.c_int32),
            pointer,
            ct.POINTER(TYPES["error_detail"]),
        ]
        function.restype = ct.c_int32
        _READY.add(name)
    return function


def _correlation(measured: list[object], std: list[float]) -> list[float] | None:
    """Build the row-major input correlation matrix, or None when no input has covariance."""
    size = len(measured)
    if not any(callable(getattr(m, "covariance", None)) for m in measured):
        return None
    matrix = [0.0] * (size * size)
    for i in range(size):
        matrix[i * size + i] = 1.0
        for j in range(i + 1, size):
            cov = getattr(measured[i], "covariance", None)
            if std[i] > 0.0 and std[j] > 0.0 and callable(cov):
                value = cov(measured[j])
                if value is not None and math.isfinite(value):
                    matrix[i * size + j] = matrix[j * size + i] = value / (std[i] * std[j])
    return matrix


def _extended(cls: type) -> type:
    """Return the result class with an extra `unavailable` mapping field."""
    if cls not in _EXTENDED:
        _EXTENDED[cls] = dataclasses.make_dataclass(
            cls.__name__,
            [("unavailable", dict, dataclasses.field(default_factory=dict))],
            bases=(cls,),
            frozen=True,
            namespace={"__module__": cls.__module__},
        )
    return _EXTENDED[cls]


def propagate(
    name: str,
    params: tuple[tuple[str, str], ...],
    output: str,
    arguments: Mapping[str, object],
    results: Mapping[str, object],
    plain: Callable[..., object],
) -> object:
    """Evaluate a plain function on measured arguments; return None when not possible."""
    real = [(n, arguments[n]) for n, kind in params if kind == "d"]
    integers = [arguments[n] for n, kind in params if kind != "d"]
    if (
        not any(is_measured(v) for _, v in real)
        or (function := _function(name, len(integers))) is None
    ):
        return None
    for _, value in real:
        if not isinstance(value, int | float) and not is_measured(value):
            return None
    size = len(real)
    nominal = [v.nominal if is_measured(v) else float(v) for _, v in real]
    std = [float(v.std_dev) if is_measured(v) else 0.0 for _, v in real]
    measured = [v if is_measured(v) else None for _, v in real]
    matrix = None
    positions = [i for i, m in enumerate(measured) if m is not None]
    if positions:
        small = _correlation([measured[i] for i in positions], [std[i] for i in positions])
        if small is not None:
            matrix = [0.0] * (size * size)
            for i in range(size):
                matrix[i * size + i] = 1.0
            for a, i in enumerate(positions):
                for b, j in enumerate(positions):
                    matrix[i * size + j] = small[a * len(positions) + b]
    fields = _fields(output)
    count = len(fields)
    arrays = [(ct.c_double * size)(*nominal), (ct.c_double * size)(*std)]
    corr = (ct.c_double * (size * size))(*matrix) if matrix else None
    out_value, out_std = (ct.c_double * count)(), (ct.c_double * count)()
    out_note, out_grad = (ct.c_int32 * count)(), (ct.c_double * (count * size))()
    detail = TYPES["error_detail"]()
    status = function(
        *integers,
        *arrays,
        corr,
        out_value,
        out_std,
        out_note,
        out_grad,
        ct.byref(detail),
    )
    if status == _UNAVAILABLE_STATUS:
        detail.field = detail.field or output.encode()
    check(status, detail)
    values: dict[str, object] = {}
    unavailable: dict[str, str] = {}
    warned: list[str] = []
    for k, field in enumerate(fields):
        note = out_note[k]
        kind, index = note & 255, (note >> 8) - 1
        if kind == _NOTE_UNAVAILABLE:
            values[field] = None
            unavailable[field] = LIB.rm_sky_note_text(note).decode()
            continue
        if kind:
            names = real[index][0] if 0 <= index < size else None
            text = LIB.rm_sky_note_text(note).decode()
            message = f"{name}: {field}: {text}" + (f" (input {names})" if names else "")
            if message not in warned:
                warned.append(message)
                warnings.warn(message, NearLimitWarning, stacklevel=4)
        result = out_value[k]
        for i in positions:
            result = result + out_grad[k * size + i] * (measured[i] - nominal[i])
        values[field] = result
    if not values or all(v is None for v in values.values()):
        detail.field, detail.reason = output.encode(), b"every output is unavailable"
        check(_UNAVAILABLE_STATUS, detail)
    if output == "d":
        return values[""]
    return _build(output, results, plain, nominal, values, unavailable)


def _fields(output: str) -> tuple[str, ...]:
    """Return the names of the uncertain outputs, in C order."""
    if output == "d":
        return ("",)
    if output == "moon_quarter":
        return ("jd_tt",)
    return tuple(n for n, kind in TYPES[output]._fields_ if kind is ct.c_double)


def _build(
    output: str,
    results: Mapping[str, object],
    plain: Callable[..., object],
    nominal: list[float],
    values: dict[str, object],
    unavailable: dict[str, str],
) -> object:
    """Make the multi-field result with None for unavailable fields."""
    cls = results[output]
    if output == "moon_quarter":
        cls = type(plain(*nominal))
        base = dataclasses.asdict(plain(*nominal))
    else:
        base = {}
    cls = _extended(cls)
    names = [f.name for f in dataclasses.fields(cls) if f.name != "unavailable"]
    merged = {n: base.get(n) for n in names} | values
    return cls(**merged, unavailable=unavailable)
