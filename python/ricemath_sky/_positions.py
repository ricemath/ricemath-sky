# Copyright (c) 2026 Kevin J. Rice
"""Positions, observer corrections and lunar phases in radians and Julian days."""

from dataclasses import dataclass, make_dataclass
from enum import IntEnum

from ._native import FUNCTIONS, TYPES
from ._time_frames import _RESULTS, _bind


class Quarter(IntEnum):
    """C lunar quarter codes."""

    NEW = 0
    FIRST_QUARTER = 1
    FULL = 2
    LAST_QUARTER = 3


@dataclass(frozen=True)
class MoonQuarter:
    """Next quarter and its TT Julian day."""

    quarter: Quarter
    jd_tt: float

    def __post_init__(self) -> None:
        """Convert the native integer to the public enum."""
        object.__setattr__(self, "quarter", Quarter(self.quarter))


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
_RESULTS["moon_quarter"] = MoonQuarter
PUBLIC = tuple(line.split()[0] for line in FUNCTIONS.split(";")[11:22])
for _line in FUNCTIONS.split(";")[11:22]:
    _name, *_inputs, _, _output = _line.split()
    globals()[_name] = _bind(_name, tuple((n, "d") for n in _inputs), _output)
