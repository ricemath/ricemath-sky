# Copyright (c) 2026 Kevin J. Rice
"""Positions, observer corrections and lunar phases in radians and Julian days."""

from dataclasses import dataclass, make_dataclass
from enum import IntEnum

from ._native import FUNCTIONS, TYPES
from ._time_frames import _RESULTS, _bind

Quarter = IntEnum("Quarter", "NEW FIRST_QUARTER FULL LAST_QUARTER", start=0)


@dataclass(frozen=True)
class MoonQuarter:
    """Next quarter and its TT Julian day."""

    quarter: Quarter
    jd_tt: float


for _output, _class in (
    ("sun_position_values", "SunPosition"),
    ("moon_position_values", "MoonPosition"),
    ("observer_position", "ObserverPosition"),
    ("moon_illumination_values", "MoonIllumination"),
):
    _RESULTS[_output] = make_dataclass(
        _class,
        [(name, float) for name, _ in TYPES[_output]._fields_],
        frozen=True,
        namespace={"__module__": __name__},
    )
    globals()[_class] = _RESULTS[_output]


def _moon_quarter(quarter: int, jd_tt: float) -> MoonQuarter:
    """Convert the native quarter number and time to a MoonQuarter."""
    return MoonQuarter(Quarter(quarter), jd_tt)


_RESULTS["moon_quarter"] = _moon_quarter
for _line in FUNCTIONS.split(";")[11:22]:
    _name, *_inputs, _, _output = _line.split()
    globals()[_name] = _bind(_name, tuple((n, "d") for n in _inputs), _output)
for _name, _output in (("moon_topocentric", "equatorial"), ("moon_horizontal", "horizontal")):
    globals()[_name] = _bind(
        _name,
        (
            ("jd_ut1", "d"),
            ("delta_t", "d"),
            ("latitude", "d"),
            ("longitude", "d"),
            ("height_m", "d"),
        ),
        _output,
    )
