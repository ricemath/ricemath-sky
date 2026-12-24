# Copyright (c) 2026 Kevin J. Rice
"""Time scales and frame transformations; angles are radians, times Julian days."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import FUNCTIONS, LIB, TYPES
from ._uncertain import propagate

_RESULT_FIELDS = {
    "calendar_date_values": ("CalendarDate", (("year", int), ("month", int), ("day", float))),
    "nutation_values": ("Nutation", (("longitude", float), ("obliquity", float))),
    "equatorial": ("Equatorial", (("right_ascension", float), ("declination", float))),
    "horizontal": ("Horizontal", (("azimuth", float), ("altitude", float))),
}
_RESULTS = {}
_NAMESPACE = {"__module__": __name__}
for _output, (_class, _fields) in _RESULT_FIELDS.items():
    _RESULTS[_output] = make_dataclass(_class, _fields, frozen=True, namespace=_NAMESPACE)
    globals()[_class] = _RESULTS[_output]
PUBLIC = (*(line.split()[0] for line in FUNCTIONS.split(";")[:11]), "julian_day")
_PYTHON = {"i": int, "u": int, "d": float}
_LIMITS = {"i": (-(2**31), 2**31), "u": (0, 2**32)}


def _bind(name: str, params: tuple[tuple[str, str], ...], output: str) -> Callable[..., object]:
    signature = Signature(
        [Parameter(n, Parameter.POSITIONAL_OR_KEYWORD, annotation=_PYTHON[t]) for n, t in params],
        return_annotation=_RESULTS.get(output, float),
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        detail, result = TYPES["error_detail"](), TYPES[output]()
        for position, (field, kind) in enumerate(params):
            value = bound.arguments[field]
            if kind in _LIMITS and not _LIMITS[kind][0] <= value < _LIMITS[kind][1]:
                detail.field, detail.reason = field.encode(), b"integer outside C type range"
                check(1 + 256 * (position + 1), detail)
        try:
            status = getattr(LIB, "rm_sky_" + name)(*bound.args, ct.byref(result), ct.byref(detail))
        except ct.ArgumentError:
            # Only here, after the plain path found a non-number, are nominal and std_dev read.
            measured = propagate(name, params, output, bound.arguments, _RESULTS, call)
            if measured is None:
                raise
            return measured
        check(status, detail)
        return (
            _RESULTS[output](*(getattr(result, field) for field, _ in result._fields_))
            if output in _RESULTS
            else result.value
        )

    call.__annotations__ = {n: _PYTHON[t] for n, t in params}
    call.__annotations__["return"] = signature.return_annotation
    for attribute, value in (
        ("__name__", name),
        ("__doc__", f"Call rm_sky_{name}; radians and Julian days."),
        ("__signature__", signature),
    ):
        setattr(call, attribute, value)
    return call


for _line in FUNCTIONS.split(";"):
    _name, *_inputs, _, _output = _line.split()
    if _name in PUBLIC:
        _parameters = tuple((n, t or "d") for n, _, t in (x.partition(":") for x in _inputs))
        globals()[_name] = _bind(_name, _parameters, _output)
