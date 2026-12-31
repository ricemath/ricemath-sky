"""Exercise repository-specific record and callback example conversions."""

import math
import unittest
from collections.abc import Callable
from dataclasses import dataclass
from functools import wraps
from typing import NamedTuple

import check_assistant as checker


@dataclass
class Direction:
    """Synthetic direction for callback conversion tests."""

    right_ascension: float
    declination: float
    distance: float


class ExampleConversionTests(unittest.TestCase):
    """Check structured examples without importing the native package."""

    def test_record_round_trip(self) -> None:
        """Record fields survive construction and JSON conversion."""
        fields = {"right_ascension": 1.0, "declination": 0.3, "distance": 2.0}
        record = checker.build(Direction, fields)
        assert isinstance(record, Direction)
        assert (record.right_ascension, record.declination, record.distance) == (1.0, 0.3, 2.0)
        assert checker.simple(record) == fields

    def test_nested_records(self) -> None:
        """Lists and tuples retain structured record results."""
        assert checker.simple([Direction(1.0, 0.3, 2.0), (None, True)]) == [
            {"right_ascension": 1.0, "declination": 0.3, "distance": 2.0},
            [None, True],
        ]

    def test_named_tuple_result(self) -> None:
        """Named tuple results retain field names and nested JSON values."""

        class Result(NamedTuple):
            direction: Direction
            visible: bool

        record = Result(Direction(1.0, 0.3, 2.0), visible=True)
        assert record.direction == Direction(1.0, 0.3, 2.0)
        assert record.visible
        assert checker.simple(record) == {
            "direction": {"right_ascension": 1.0, "declination": 0.3, "distance": 2.0},
            "visible": True,
        }

    def test_boundary_rows(self) -> None:
        """Mixed-type tuple fields retain the boundary label."""
        assert checker.build(list[tuple[float, float, float, str]], [[0, 1, -1, "All"]]) == [
            (0, 1, -1, "All"),
        ]

    def test_constant_callback(self) -> None:
        """A constant callback constructs the annotated record, not a string."""
        callback = checker.build(
            Callable[[float], Direction],
            {
                "model": "constant",
                "fields": {"right_ascension": 1.0, "declination": 0.3, "distance": 2.0},
            },
        )
        assert callable(callback)
        assert callback(0) == Direction(1.0, 0.3, 2.0)

    def test_distance_callback(self) -> None:
        """The synthetic orbit distance reaches the stated extrema."""
        callback = checker.build(
            Callable[[float], float],
            {"model": "cosine_distance", "mean": 1, "amplitude": 0.1, "epoch": 0, "period": 100},
        )
        assert callable(callback)
        minimum, maximum = callback(0), callback(50)
        assert isinstance(minimum, float)
        assert isinstance(maximum, float)
        assert math.isclose(minimum, 0.9)
        assert math.isclose(maximum, 1.1)

    def test_position_callback(self) -> None:
        """A moving direction wraps its right ascension into one turn."""
        callback = checker.build(
            Callable[[float], Direction],
            {"model": "linear_position", "epoch": 0, "rate": -1, "declination": 0, "distance": 1},
        )
        assert callable(callback)
        assert callback(1) == Direction(math.tau - 1, 0, 1)

    def test_reject_unknown_callback(self) -> None:
        """Unknown callback models fail instead of silently changing the example."""
        caught_text = None
        try:
            checker.build(Callable[[float], float], {"model": "unknown"})
        except ValueError as error:
            caught_text = str(error)
        assert caught_text is not None
        assert caught_text.startswith("unknown example callback model")

    def test_wrapped_callback_annotations(self) -> None:
        """Wrapped backends retain the original callback argument conversion."""

        def original(callback: Callable[[float], Direction]) -> Direction:
            return callback(0)

        @wraps(original, assigned=("__name__", "__doc__"))
        def wrapped(**arguments: Callable[[float], Direction]) -> Direction:
            return original(**arguments)

        fields = {"right_ascension": 1.0, "declination": 0.3, "distance": 2.0}
        entry = {"example": {"arguments": {"callback": {"model": "constant", "fields": fields}}}}
        assert checker.run(wrapped, entry) == fields

    def test_numeric_comparison(self) -> None:
        """Rounding tolerance accepts last digits but rejects meaningful changes."""
        assert checker.same({"value": [1.0]}, {"value": [1.0 + 1e-13]})
        assert not checker.same({"value": [1.0]}, {"value": [1.01]})
        assert not checker.same([1.0], [1.0, 2.0])
        assert not checker.same({"x": 1}, {"y": 1})


if __name__ == "__main__":
    unittest.main()
