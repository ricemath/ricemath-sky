# Copyright (c) 2026 Kevin J. Rice
"""Dispatch real scalar arguments to generated C number forms under one Python name."""

import ctypes as ct
import functools
import inspect
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import SupportsFloat, cast

from . import _eclipses, _extra, _planets
from ._errors import SkyError, check
from ._native import LIB, TYPES
from ._number_forms_data import FORMS, LAYOUTS
from ._time_frames import _RESULTS

_C_TYPES: dict[str, type] = {
    "float": ct.c_float,
    "double": ct.c_double,
    "int32_t": ct.c_int32,
    "uint32_t": ct.c_uint32,
    "int64_t": ct.c_int64,
}


class _Ratio(ct.Structure):
    """Signed numerator and denominator of a native exact result."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]
    num: int
    den: int


_C_TYPES["rm_ratio"] = _Ratio
for _name, _fields in LAYOUTS.items():
    if _name != "rm_ratio":
        _C_TYPES[_name] = type(
            _name,
            (ct.Structure,),
            {"_fields_": [(n, _C_TYPES[t]) for t, n in _fields]},
        )


def _float32(value: object) -> bool:
    """Recognise numpy.float32 only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: object) -> float:
    """Convert a plain mixed argument and refuse loss of integer bits."""
    result = float(cast("SupportsFloat", value))
    if isinstance(value, int) and result != value:
        message = "integer cannot be represented exactly as a float"
        raise ValueError(message)
    return result


def _ratio(value: int | Fraction) -> ct.Structure:
    """Encode a reduced ratio without overflowing the signed C fields."""
    fraction = Fraction(value)
    if not -(2**63) <= fraction.numerator < 2**63 or not 0 < fraction.denominator < 2**63:
        message = "ratio numerator or denominator outside signed 64-bit range"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _eclipse(out: ct.Structure) -> object:
    """Convert a native eclipse record using the established public result builder."""
    if not out.has_eclipse:
        return None

    def pair(name: str) -> tuple[float, float]:
        return getattr(out, name + "_jd_tt"), getattr(out, name + "_sun_altitude")

    return _eclipses.from_values(
        (
            out.kind,
            pair("maximum"),
            out.magnitude,
            out.moon_sun_ratio,
            pair("first_contact"),
            pair("second_contact") if out.has_second_contact else None,
            pair("third_contact") if out.has_third_contact else None,
            pair("fourth_contact"),
        ),
    )


def _result(out: object, ctype: str) -> object:
    """Preserve the plain binding's result classes, enums and optional fields."""
    if ctype == "rm_ratio":
        ratio = cast("_Ratio", out)
        return Fraction(ratio.num, ratio.den)
    if not isinstance(out, ct.Structure):
        return cast("ct.c_float | ct.c_double | ct.c_int32 | ct.c_uint32 | ct.c_int64", out).value
    base = ctype.removeprefix("rm_sky_").removesuffix("_f32")
    if base == "local_eclipse":
        return _eclipse(out)
    converters = _RESULTS | {"shadow_radii": _extra.ShadowRadii, "apsis_event": _planets.ApsisEvent}
    return converters[base](*(getattr(out, field[0]) for field in out._fields_))


def _native(key: str, values: list[object]) -> object:
    """Call the generated ABI with caller-owned result and diagnostics."""
    fields = FORMS[key]
    output = fields[-2][0]
    result, detail = _C_TYPES[output](), TYPES["error_detail"]()
    function = getattr(LIB, "rm_sky_" + key)
    function.argtypes = [_C_TYPES[t] for t, _ in fields[:-2]] + [
        ct.POINTER(_C_TYPES[output]),
        ct.POINTER(TYPES["error_detail"]),
    ]
    function.restype = ct.c_int32
    try:
        check(function(*values, ct.byref(result), ct.byref(detail)), detail)
    except SkyError as error:
        assert __package__ is not None
        package = sys.modules[__package__]
        kind = getattr(package, type(error).__name__)
        if kind is type(error):
            raise
        converted = kind(str(error))
        for field in ("code", "kind", "kind_name", "position", "field", "reason"):
            setattr(converted, field, getattr(error, field))
        raise converted from error
    return _result(result, output)


def _wrap(plain: Callable[..., object], name: str) -> Callable[..., object]:
    """Wrap a binding once, keeping its signature and plain backend call."""
    signature = inspect.signature(plain)
    fields = FORMS.get(name + "_ratio", FORMS.get(name + "_f32"))
    real = [i for i, (kind, _) in enumerate(fields[:-2]) if kind in ("float", "rm_ratio")]

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = list(bound.arguments.values())
        numbers = [values[i] for i in real]
        if any(isinstance(x, bool) for x in values):
            message = "bool is not a real number argument"
            raise TypeError(message)
        if numbers and all(_float32(x) for x in numbers):
            return _native(
                name + "_f32",
                [float(v) if i in real else v for i, v in enumerate(values)],
            )
        if any(_float32(x) for x in numbers):
            message = "all real arguments must be numpy.float32 for the f32 form"
            raise TypeError(message)
        if numbers and any(isinstance(x, (int, Fraction)) for x in numbers):
            if all(isinstance(x, (int, Fraction)) for x in numbers):
                return _native(
                    name + "_ratio",
                    [_ratio(v) if i in real else v for i, v in enumerate(values)],
                )
            if all(isinstance(x, (int, float, Fraction)) for x in numbers):
                for i in real:
                    values[i] = _checked_float(values[i])
                return plain(*values)
        return plain(*args, **kwargs)

    return call


def _install(namespace: dict[str, object]) -> None:
    """Install generated forms only for names already exported by the package."""
    names = {key.rsplit("_", 1)[0] for key in FORMS}
    for name in names:
        plain = namespace.get(name)
        if callable(plain):
            namespace[name] = _wrap(plain, name)
