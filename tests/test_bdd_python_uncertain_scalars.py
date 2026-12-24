# Copyright (c) 2026 Kevin J. Rice
# pyright: reportMissingImports=false, reportAttributeAccessIssue=false, reportArgumentType=false, reportCallIssue=false
"""Scenarios of tests/features/python_uncertain_scalars.feature, written as plain pytest tests.

Needs the C library (RICEMATH_SKY_LIB or target/release). The measured class below tracks
gradients over independent base variables, so correlations between results are exact.
"""

import csv
import ctypes
import importlib
import inspect
import math
import os
import sys
import warnings
from collections.abc import Callable
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python"))
LIB = ROOT / "target" / "release" / "libricemath_sky_capi.so"
os.environ.setdefault("RICEMATH_SKY_LIB", str(LIB))
pyrmathsky = importlib.import_module("pyrmathsky")
_uncertain = importlib.import_module("pyrmathsky._uncertain")
HOOK = "_function"

Grads = dict[str, tuple[float, float]]


class Measured:
    """Offline measured number: nominal, std_dev, arithmetic and covariance."""

    def __init__(self, nominal: float, grads: Grads) -> None:
        """Store the nominal value and per-base (gradient, sigma) pairs."""
        self.nominal, self.grads = nominal, grads.copy()

    @classmethod
    def base(cls, nominal: float, sigma: float, key: str) -> "Measured":
        """Make an independent base variable."""
        return cls(nominal, {key: (1.0, sigma)})

    @property
    def std_dev(self) -> float:
        """Standard deviation over all base variables."""
        return math.sqrt(sum((g * s) ** 2 for g, s in self.grads.values()))

    def covariance(self, other: "Measured") -> float:
        """Covariance with another measured value."""
        return sum(
            g * other.grads[k][0] * s * s
            for k, (g, s) in self.grads.items()
            if k in other.grads
        )

    def _combine(self, other: "Measured", sign: int) -> Grads:
        grads = self.grads.copy()
        for k, (g, s) in other.grads.items():
            grads[k] = (grads.get(k, (0.0, s))[0] + sign * g, s)
        return grads

    def __add__(self, other: object) -> "Measured":
        """Add a measured value or a plain number."""
        if isinstance(other, Measured):
            return Measured(self.nominal + other.nominal, self._combine(other, 1))
        return Measured(self.nominal + float(other), self.grads)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Measured":
        """Subtract a measured value or a plain number."""
        if isinstance(other, Measured):
            return Measured(self.nominal - other.nominal, self._combine(other, -1))
        return Measured(self.nominal - float(other), self.grads)

    def __rsub__(self, other: float) -> "Measured":
        """Subtract from a plain number."""
        return Measured(
            other - self.nominal, {k: (-g, s) for k, (g, s) in self.grads.items()}
        )

    def __mul__(self, factor: float) -> "Measured":
        """Scale by a plain number."""
        grads = {k: (g * factor, s) for k, (g, s) in self.grads.items()}
        return Measured(self.nominal * factor, grads)

    __rmul__ = __mul__


def _rows() -> list[dict[str, str]]:
    text = (ROOT / "tests/data/uncertain_reference.tsv").read_text()
    lines = [x for x in text.splitlines() if not x.startswith("#")]
    return list(csv.DictReader(lines, delimiter="\t"))


class Trap(float):
    """A plain float that fails when its uncertainty attributes are read."""

    @property
    def nominal(self) -> float:
        """Fail: plain arguments are never inspected."""
        msg = "plain argument inspected"
        raise AssertionError(msg)


def test_python_plain_compatibility() -> None:
    """Scenario: Python plain compatibility."""
    assert "pyrmathuncertain" not in sys.modules
    assert list(inspect.signature(pyrmathsky.delta_t).parameters) == ["year"]
    assert pyrmathsky.delta_t.__annotations__["return"] is float
    assert pyrmathsky.delta_t(Trap(2000.0)) == pyrmathsky.delta_t(2000.0)
    assert isinstance(pyrmathsky.delta_t(2000.0), float)
    with pytest.raises(ctypes.ArgumentError):
        pyrmathsky.delta_t("x")


def test_python_mixed_measured_arguments() -> None:
    """Scenario: Python mixed measured arguments."""
    count = 0
    for row in _rows():
        function = getattr(pyrmathsky, row["function"])
        xs = [float(row[f"x{i}"]) for i in range(4) if row[f"x{i}"] != ""]
        grads = [float(row[f"g{i}"]) for i in range(len(xs))]
        for position in range(len(xs)):
            sigma = 1e-4
            args = xs.copy()
            args[position] = Measured.base(xs[position], sigma, "a")
            result = function(*args)
            field = (
                ""
                if isinstance(result, (float, Measured))
                else dataclass_field(result, int(row["output"]))
            )
            value = result if not field else getattr(result, field)
            plain = function(*xs)
            plain = plain if not field else getattr(plain, field)
            assert value.nominal == plain
            assert value.std_dev == pytest.approx(
                abs(grads[position]) * sigma, rel=1e-6
            )
            count += 1
    assert count > 10


def dataclass_field(result: object, index: int) -> str:
    """Name the index-th value field of a multi-field result."""
    return [f for f in result.__dataclass_fields__ if f != "unavailable"][index]


def test_python_correlations_survive_calls() -> None:
    """Scenario: Python correlations survive calls."""
    x = Measured.base(2000.0, 0.01, "x")
    difference = pyrmathsky.delta_t(x) - pyrmathsky.delta_t(x)
    assert difference.nominal == 0.0
    assert difference.std_dev == 0.0
    sum_twice = pyrmathsky.delta_t(x) + pyrmathsky.delta_t(x)
    single = pyrmathsky.delta_t(x)
    assert sum_twice.std_dev == pytest.approx(2 * single.std_dev, rel=1e-12)
    seen = []
    original = getattr(_uncertain, HOOK)

    def spy(name: str, integers: int) -> Callable[..., object]:
        function = original(name, integers)

        def call(*args: object) -> object:
            seen.append(args[integers + 2])
            return function(*args)

        return call

    a = Measured.base(1.0, 0.01, "a")
    b = Measured(1.5, {"a": (1.0, 0.01), "b": (0.5, 0.02)})
    setattr(_uncertain, HOOK, spy)
    try:
        pyrmathsky.angular_separation(a, b, 0.3, 0.2)
    finally:
        setattr(_uncertain, HOOK, original)
    corr = seen[0]
    assert corr[0] == 1.0
    assert corr[1] == pytest.approx(a.covariance(b) / (a.std_dev * b.std_dev))
    assert corr[1] == corr[4]


def test_python_exact_and_invalid_inputs() -> None:
    """Scenario: Python exact and invalid inputs."""
    exact = Measured(2000.0, {})
    assert pyrmathsky.delta_t(exact).std_dev == 0.0
    assert pyrmathsky.delta_t(exact).nominal == pyrmathsky.delta_t(2000.0)
    a = Measured.base(1.0, 0.01, "a")
    assert pyrmathsky.angular_separation(a, Measured(1.5, {}), 0.3, 0.2).std_dev > 0
    with pytest.raises(pyrmathsky.InvalidInputError, match="std_dev"):
        pyrmathsky.delta_t(_Fixed(2000.0, float("nan")))
    with pytest.raises(pyrmathsky.InvalidInputError, match="year"):
        pyrmathsky.delta_t(_Fixed(float("nan"), 1.0))


class _Fixed:
    """A measured object with a fixed standard deviation and no arithmetic needs."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Store both values."""
        self.nominal, self.std_dev = nominal, std_dev


def test_python_limit_and_corner_warnings() -> None:
    """Scenario: Python limit and corner warnings."""
    latitude = Measured.base(math.pi / 2 - 1e-9, 1e-3, "lat")
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        result = pyrmathsky.geocentric_observer(latitude, 0.0)
    near = pyrmathsky.NearLimitWarning
    messages = [str(w.message) for w in caught if issubclass(w.category, near)]
    assert issubclass(pyrmathsky.NearLimitWarning, UserWarning)
    assert messages
    assert all("latitude" in m for m in messages)
    assert result.rho_sin.std_dev >= 0.0


def test_python_unavailable_outputs() -> None:
    """Scenario: Python unavailable outputs."""
    with pytest.raises(pyrmathsky.SkyError, match=r"delta_t|unavailable"):
        pyrmathsky.delta_t(Measured.base(1900.0, 1.0, "y"))
    height = Measured.base(0.0, 1.0, "h")
    printed = pyrmathsky.moon_horizontal(2451545.0, 69.0, 0.5, 0.1, height)
    assert "unavailable" in repr(printed)


def test_python_stubs_and_array_boundary() -> None:
    """Scenario: Python stubs and array boundary."""
    text = (ROOT / "python/pyrmathsky/__init__.pyi").read_text()
    plain = text.index("def delta_t(year: float) -> float")
    assert plain < text.index("def delta_t(year: float | Measured) -> Measured", plain)
    assert "NearLimitWarning" in text


def test_python_batch_samples_rejected() -> None:
    """Scenario: Python stubs and array boundary (uncertain samples in a batch array)."""
    with pytest.raises((TypeError, ctypes.ArgumentError)):
        pyrmathsky.constellation_at(Measured.base(1.0, 0.1, "a"), 0.1)
