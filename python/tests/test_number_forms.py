# Copyright (c) 2026 Kevin J. Rice
"""Number type dispatch and generated coverage of the shared examples."""

import asyncio
import csv
import dataclasses
import os
import struct
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pytest

import pyrmathsky as sky
from pyrmathsky._number_forms_data import EXAMPLES, FORMS, OMISSIONS


def test_exact_time_form() -> None:
    """Integer and fraction arguments keep exact time arithmetic."""
    result = sky.tt_from_ut1(2451545, Fraction(64))
    if not isinstance(result, Fraction):
        pytest.fail("exact result is not a Fraction")
    if result != Fraction(2451545) + Fraction(64, 86400):
        pytest.fail("exact time result differs")


def test_rounded_large_integer_is_rejected() -> None:
    """A rounded form must not silently lose integer bits."""
    with pytest.raises((ValueError, OverflowError)):
        sky.jd_from_unix(2**53 + 1)


def _fraction(value: float) -> Fraction:
    """Convert the decimal spelling of an indexed example to a small exact ratio."""
    return Fraction(str(value))


def _plain(name: str) -> Callable[..., object]:
    """Get the selected backend before the number dispatcher."""
    return getattr(sky, name).__wrapped__


def _same(actual: object, expected: object, *, single: bool = False) -> None:
    """Compare records recursively, preserving enum and optional values."""
    if dataclasses.is_dataclass(expected):
        for field in dataclasses.fields(expected):
            _same(getattr(actual, field.name), getattr(expected, field.name), single=single)
    elif isinstance(expected, float):
        if single:
            expected = struct.unpack("f", struct.pack("f", expected))[0]
        if actual != expected:
            pytest.fail(f"{actual!r} differs from {expected!r}")
    elif actual != expected:
        pytest.fail(f"{actual!r} differs from {expected!r}")


@pytest.mark.parametrize("key", sorted(FORMS))
def test_every_indexed_form_example(key: str) -> None:
    """Each available form executes its indexed example through the public name."""
    name, form = key.rsplit("_", 1)
    fields = FORMS[key][:-2]
    examples = EXAMPLES[name]
    real = [i for i, (kind, _) in enumerate(fields) if kind in ("float", "rm_ratio", "int64_t")]
    if form == "f32":
        numpy = pytest.importorskip("numpy")
        convert = numpy.float32
    elif form == "ratio":
        convert = _fraction
    else:
        convert = int
    args = [convert(x) if i in real else x for i, x in enumerate(examples)]
    rounded = [float(x) if i in real else x for i, x in enumerate(args)]
    function = getattr(sky, name)
    try:
        expected = _plain(name)(*rounded)
    except sky.SkyError:
        with pytest.raises((sky.SkyError, ValueError)):
            function(*args)
        return
    actual = function(*args)
    if name in ("tt_from_ut1", "ut1_from_tt") and form != "f32":
        exact = args[0] + (1 if name == "tt_from_ut1" else -1) * args[1] / Fraction(86400)
        if not isinstance(actual, Fraction) or actual != exact:
            pytest.fail(f"{key}: expected exact {exact}, got {actual}")
    else:
        _same(actual, expected, single=form == "f32")


def test_index_coverage_and_documented_omissions() -> None:
    """Every indexed form is generated or named with a reason on the package page."""
    root = Path(__file__).resolve().parents[2]
    rows = csv.DictReader((root / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
    page = (root / "python/README.md").read_text()
    for row in rows:
        for column, suffix in (("f32", "f32"), ("ratio", "ratio"), ("integer", "i64")):
            if row[column] == "-":
                continue
            key = row["function"] + "_" + suffix
            if key not in FORMS and not (key in OMISSIONS and key in page):
                pytest.fail(f"missing form or documented omission: {key}")


@pytest.mark.parametrize("name", ["mean_obliquity", "tt_from_ut1", "julian_day"])
def test_bool_is_refused(name: str) -> None:
    """Booleans are refused before a numeric conversion."""
    args = list(EXAMPLES[name])
    args[-1] = True
    with pytest.raises(TypeError):
        getattr(sky, name)(*args)


def test_mixed_float_checks_integer_and_keeps_plain_backend() -> None:
    """Float mixed with integers selects the plain backend and checks each integer."""
    with pytest.raises((ValueError, OverflowError)):
        sky.tt_from_ut1(2**53 + 1, 64.0)
    _same(sky.tt_from_ut1(2451545, 64.0), _plain("tt_from_ut1")(2451545.0, 64.0))


def test_zero_denominator_and_ratio_field_overflow() -> None:
    """A zero denominator and integers outside the C ratio fields cannot be passed."""
    with pytest.raises(ZeroDivisionError):
        sky.tt_from_ut1(Fraction(1, 0), Fraction(0))
    with pytest.raises(OverflowError):
        sky.tt_from_ut1(2**63, 0)


def test_f32_range_and_mixed_types() -> None:
    """The f32 form refuses an infinite input and mixed precision arguments."""
    numpy = pytest.importorskip("numpy")
    with numpy.errstate(over="ignore"), pytest.raises(ValueError, match="finite"):
        sky.mean_obliquity(numpy.float32(1e40))
    with pytest.raises(TypeError):
        sky.tt_from_ut1(numpy.float32(2451545), 64.0)


def test_import_does_not_load_numpy() -> None:
    """Importing the package has no numpy dependency or import side effect."""
    code = "import sys; import pyrmathsky; assert 'numpy' not in sys.modules"

    async def run() -> None:
        child = await asyncio.create_subprocess_exec(sys.executable, "-c", code)
        if await asyncio.wait_for(child.wait(), timeout=10):
            pytest.fail("import loaded numpy")

    asyncio.run(run())


def test_plain_keywords_preserve_bits_and_backend() -> None:
    """Float keywords preserve result bits, and ratio keywords select exact arithmetic."""
    expected = _plain("tt_from_ut1")(2451545.0, 64.0)
    actual = sky.tt_from_ut1(delta_t=64.0, jd_ut1=2451545.0)
    if struct.pack("d", actual) != struct.pack("d", expected):
        pytest.fail("plain keyword call changed bits")
    exact = sky.tt_from_ut1(delta_t=Fraction(64), jd_ut1=2451545)
    if exact != Fraction(2451545) + Fraction(64, 86400):
        pytest.fail("ratio keyword call lost exactness")


def test_installed_compiled_backend_for_plain_calls() -> None:
    """The installed compiled backend supplies the same plain result bits."""
    if os.environ.get("PYRMATHSKY_EXPECT_BACKEND") != "pyo3":
        pytest.skip("the wheel step checks the installed compiled module")
    native = sys.modules["pyrmathsky._native_pyo3"]
    module_file = native.__file__
    if module_file is None:
        pytest.fail("the compiled module has no file")
    if sky.BACKEND != "pyo3" or not Path(module_file).resolve().is_relative_to(
        Path(sys.prefix).resolve(),
    ):
        pytest.fail("the installed compiled module is not in use")
    actual = sky.tt_from_ut1(2451545.0, 64.0)
    expected = native.tt_from_ut1(2451545.0, 64.0)
    if struct.pack("d", actual) != struct.pack("d", expected):
        pytest.fail("plain package and compiled module bits differ")
