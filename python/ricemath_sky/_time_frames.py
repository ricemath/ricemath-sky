# Copyright (c) 2026 Kevin J. Rice
"""Time scales and frame transformations; angles are radians, times Julian days."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import FUNCTIONS, LIB, TYPES

_RESULT_FIELDS = {
    "calendar_date_values": ("CalendarDate", (("year", int), ("month", int), ("day", float))),
    "nutation_values": ("Nutation", (("longitude", float), ("obliquity", float))),
    "equatorial": ("Equatorial", (("right_ascension", float), ("declination", float))),
    "horizontal": ("Horizontal", (("azimuth", float), ("altitude", float))),
}
_RESULTS = {}
for _output, (_class, _fields) in _RESULT_FIELDS.items():
    _RESULTS[_output] = make_dataclass(
        _class,
        _fields,
        frozen=True,
        namespace={"__module__": __name__},
    )
    globals()[_class] = _RESULTS[_output]
PUBLIC = (*(line.split()[0] for line in FUNCTIONS.strip().splitlines()[:11]), "julian_day")
_PYTHON = {"i": int, "u": int, "d": float}


def _bind(name: str, parameters: tuple[tuple[str, str], ...], output: str) -> Callable[..., object]:
    signature = Signature(
        [
            Parameter(n, Parameter.POSITIONAL_OR_KEYWORD, annotation=_PYTHON[t])
            for n, t in parameters
        ],
        return_annotation=_RESULTS.get(output, float),
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        detail, result = TYPES["error_detail"](), TYPES[output]()
        for position, (field, kind) in enumerate(parameters):
            value = bound.arguments[field]
            if kind in {"i", "u"}:
                if not isinstance(value, int):
                    message = f"{field} must be an int"
                    raise TypeError(message)
                lower, upper = (-(2**31), 2**31) if kind == "i" else (0, 2**32)
                if not lower <= value < upper:
                    detail.field, detail.reason = field.encode(), b"integer outside C type range"
                    check(1 + 256 * (position + 1), detail)
        check(
            getattr(LIB, "rm_sky_" + name)(*bound.args, ct.byref(result), ct.byref(detail)),
            detail,
        )
        return (
            _RESULTS[output](*(getattr(result, field) for field, _ in result._fields_))
            if output in _RESULTS
            else result.value
        )

    call.__name__, call.__doc__ = name, f"Call rm_sky_{name}; radians and Julian days."
    call.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()} | {
        "return": signature.return_annotation,
    }
    call.__signature__ = signature
    return call


for _line in FUNCTIONS.replace("\n>", " >").splitlines():
    if _line:
        _name, *_inputs, _, _output = _line.split()
        if _name in PUBLIC:
            _parameters = tuple(tuple(x.split(":")) if ":" in x else (x, "d") for x in _inputs)
            globals()[_name] = _bind(_name, _parameters, _output)
