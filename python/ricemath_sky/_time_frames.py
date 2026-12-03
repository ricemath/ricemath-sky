"""Time scales and frame transformations; angles are radians, times Julian days."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import FUNCTIONS, LIB, TYPES


@dataclass(frozen=True)
class CalendarDate:
    """Immutable CalendarDate result in C field order."""

    year: int
    month: int
    day: float


@dataclass(frozen=True)
class Nutation:
    """Immutable Nutation result in C field order."""

    longitude: float
    obliquity: float


@dataclass(frozen=True)
class Equatorial:
    """Immutable Equatorial result in C field order."""

    right_ascension: float
    declination: float


@dataclass(frozen=True)
class Horizontal:
    """Immutable Horizontal result in C field order."""

    azimuth: float
    altitude: float


_RESULTS = {
    "rm_sky_calendar_date_values": CalendarDate,
    "rm_sky_nutation_values": Nutation,
    "rm_sky_equatorial": Equatorial,
    "rm_sky_horizontal": Horizontal,
}
_PUBLIC = (
    "calendar_date",
    "delta_t",
    "tt_from_ut1",
    "ut1_from_tt",
    "mean_obliquity",
    "nutation",
    "ecliptic_to_equatorial",
    "equatorial_to_horizontal",
    "greenwich_mean_sidereal_time",
    "greenwich_apparent_sidereal_time",
    "angular_separation",
    "julian_day",
)


def _bind(name: str, parameters: tuple[tuple[str, str], ...], output: str) -> Callable[..., object]:
    signature = Signature(
        [
            Parameter(
                n,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if t in {"c_int32", "c_uint32"} else float,
            )
            for n, t in parameters
        ],
        return_annotation=_RESULTS.get(output, float),
    )

    def call(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        detail, result = TYPES["rm_sky_error_detail"](), TYPES[output]()
        for position, (field, kind) in enumerate(parameters):
            value = bound.arguments[field]
            if kind in {"c_int32", "c_uint32"}:
                if not isinstance(value, int):
                    message = f"{field} must be an int"
                    raise TypeError(message)
                lower, upper = (-(2**31), 2**31) if kind == "c_int32" else (0, 2**32)
                if not lower <= value < upper:
                    detail.field, detail.reason = field.encode(), b"integer outside C type range"
                    check(1 + 256 * (position + 1), detail)
        check(
            getattr(LIB, "rm_sky_" + name)(*bound.args, ct.byref(result), ct.byref(detail)), detail
        )
        return (
            _RESULTS[output](*(getattr(result, field) for field, _ in result._fields_))
            if output in _RESULTS
            else result.value
        )

    call.__name__, call.__doc__ = (
        name,
        f"Call rm_sky_{name}; angles in radians, times in Julian days.",
    )
    call.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()} | {
        "return": signature.return_annotation
    }
    call.__signature__ = signature
    return call


for _name, _parameters, _output in FUNCTIONS:
    if _name in _PUBLIC:
        globals()[_name] = _bind(_name, _parameters, _output)
