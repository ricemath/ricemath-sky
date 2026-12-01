"""Generate season fixtures offline: python -I tools/oracle/gen_seasons.py --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib.util
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable


def load_sun() -> Callable[[mp.mpf], dict[str, mp.mpf]]:
    """Load the authorized route O solar model without changing it."""
    path = pathlib.Path(__file__).with_name("formulas.py")
    spec = importlib.util.spec_from_file_location("formulas", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.sun_o


SUN = load_sun()
mp.mp.dps = 40
YEARS = [1001 + (1998 * i) // 19 for i in range(20)]
ROOT = pathlib.Path(__file__).resolve().parents[2]


def calendar_start(year: int, month: int) -> float:
    """Compute the proleptic Gregorian day number with integer arithmetic."""
    a = (14 - month) // 12
    y = year + 4800 - a
    m = month + 12 * a - 3
    return 1 + (153 * m + 2) // 5 + 365 * y + y // 4 - y // 100 + y // 400 - 32045.5


def solar_x(jd: float) -> float:
    """Evaluate the solar longitude independently in numpy float64."""
    t = np.float64((jd - 2451545) / 36525)
    l0 = 280.46646 + 36000.76983 * t + 0.0003032 * t * t
    m = np.fmod(357.52911 + 35999.05029 * t - 0.0001537 * t * t, 360) * np.pi / 180
    c = (1.914602 - 0.004817 * t - 0.000014 * t * t) * np.sin(m)
    c += (0.019993 - 0.000101 * t) * np.sin(2 * m) + 0.000289 * np.sin(3 * m)
    om = np.fmod(125.04 - 1934.136 * t, 360) * np.pi / 180
    return float(((np.fmod(l0, 360) + c - 0.00569 - 0.00478 * np.sin(om))
                  * np.pi / 180) % (2 * np.pi))


def roots(start: float, target: float) -> tuple[mp.mpf, float]:
    """Bracket daily, solve by Illinois, cross-check secant and float64 bisection."""
    angle = mp.mpf(target) % (2 * mp.pi)

    def residual(t: mp.mpf) -> mp.mpf:
        r = (SUN(t)["apparent_longitude"] - angle) % (2 * mp.pi)
        return r - 2 * mp.pi if r > mp.pi else r

    a = mp.mpf(start)
    ra = residual(a)
    for _ in range(370):
        b = a + 1
        rb = residual(b)
        if ra < 0 <= rb and rb - ra < 1:
            o = mp.findroot(residual, (a, b), solver="illinois", tol=mp.mpf("1e-30"))
            s = mp.findroot(residual, (a - 2, a - 1), solver="secant", tol=mp.mpf("1e-30"))
            assert abs(o - s) < mp.mpf("1e-20")
            lo, hi = float(a), float(b)
            while hi - lo > 2**-30:
                mid = (lo + hi) / 2
                r = (solar_x(mid) - target) % (2 * np.pi)
                if r > np.pi:
                    lo = mid
                else:
                    hi = mid
            x = (lo + hi) / 2
            assert abs(x - float(o)) <= 1e-8
            return o, x
        a, ra = b, rb
    msg = "no solar crossing bracketed"
    raise ValueError(msg)


def value_row(function: str, args: tuple[int | float, int | float], start: float,
              target: float) -> str:
    """Serialize a checked oracle row in the existing values.tsv columns."""
    o, x = roots(start, target)
    return "\t".join([function, "-", *map(str, args), *(["-"] * 5), "-",
                      repr(float(o)), mp.nstr(o, 30), "1e-8", "-", repr(x)])


def error_rows() -> list[str]:
    """Cover input ordering, nonfinite arguments, integer limits and model bounds."""
    cases = [("next_solar_longitude", a, b, name) for a, b, name in [
        ("nan", "nan", "jd_tt"), ("inf", "0", "jd_tt"), ("-inf", "0", "jd_tt"),
        ("2086294", "0", "jd_tt"), ("2816796", "0", "jd_tt"),
        ("2816795", "0", "jd_tt"), ("2451545", "nan", "longitude"),
        ("2451545", "inf", "longitude"), ("2451545", "-inf", "longitude"),
    ]]
    cases += [("equinox_solstice", a, b, name) for a, b, name in [
        ("2024", "4", "k"), ("2024", "4294967295", "k"),
        ("-10000", "4", "year"), ("10000", "0", "year"),
        ("9999", "0", "jd_tt"), ("-9999", "0", "jd_tt"),
    ]]
    return ["\t".join([f, "-", a, b, *(["-"] * 5), f"InvalidInput:{name}",
                       "-", "-", "0", "-", "-"]) for f, a, b, name in cases]


def main() -> None:
    """Write deterministic fixtures after all oracle routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = [value_row("equinox_solstice", (year, k), calendar_start(year, 3 + 3 * k),
                      float(k * mp.pi / 2)) for year in YEARS for k in range(4)]
    targets = [0.0, float(mp.pi / 2), float(mp.pi), float(3 * mp.pi / 2),
               1e-9, float(2 * mp.pi) - 1e-9]
    rows += [value_row("next_solar_longitude", (start, target), start, target)
             for year in YEARS for start in [calendar_start(year, 1)] for target in targets]
    header = [(f"# generator: tools/oracle/gen_seasons.py 1.0; python {platform.python_version()}; "
               f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
              "# route O: 40 digits, daily brackets, Illinois; route S: secant from another start",
              "# tol: 1e-8 day (C9 quarters); |y-o| <= tol; X: |y-x| <= tol + |x-o|",
              "\t".join(["function", "variant", *[f"a{i}" for i in range(1, 8)],
                         "error", "o", "o_dec", "tol", "period", "x"])]
    path = ROOT / "tests" / "data" / "seasons.tsv"
    path.write_text("\n".join([*header, *rows, *error_rows()]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
