"""Generate lunar event references from the model, independently of Rust.

Run with Python, mpmath and numpy: python -I tools/oracle/gen_moon_apsides.py --date YYYY-MM-DD.
"""

from __future__ import annotations

import argparse
import importlib.util
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOW, HIGH = 2451545 - 365250, 2451545 + 365250
H = mp.mpf(1) / 128

def load_formulas() -> ModuleType:
    """Load the existing model without modifying its sources."""
    spec = importlib.util.spec_from_file_location("formulas", pathlib.Path(__file__).with_name(
        "formulas.py"))
    if spec is None or spec.loader is None:
        message = "cannot load formulas.py"
        raise RuntimeError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

FM = load_formulas()

def position(t: mp.mpf, field: str) -> mp.mpf:
    """Evaluate one field of the high precision model within its range."""
    if not LOW <= t <= HIGH:
        message = "sample outside model range"
        raise ValueError(message)
    return FM.moon_o(t)[field]

def residual(t: mp.mpf, *, apsis: bool) -> mp.mpf:
    """Evaluate the finite distance difference or latitude."""
    if apsis:
        return position(t + H, "distance") - position(t - H, "distance")
    return position(t, "latitude")

def event(start: mp.mpf, *, apsis: bool) -> tuple[mp.mpf, bool, mp.mpf, mp.mpf]:
    """Bracket the first crossing and verify it with an independent root solve."""
    step, count = (mp.mpf("0.25"), 80) if apsis else (mp.mpf(1), 16)
    a = start
    ga = residual(a, apsis=apsis)
    for _ in range(count):
        b = a + step
        gb = residual(b, apsis=apsis)
        if (ga < 0 <= gb) or (ga > 0 >= gb):
            rising = ga < 0
            while b - a > mp.mpf(2) ** -30:
                mid = (a + b) / 2
                if (residual(mid, apsis=apsis) < 0) == rising:
                    a = mid
                else:
                    b = mid
            root = (a + b) / 2
            slope = abs(mp.diff(lambda t: residual(t, apsis=apsis), root))
            exact = (lambda t: mp.diff(lambda u: position(u, "distance"), t)) if apsis else (
                lambda t: position(t, "latitude"))
            second = mp.findroot(exact, (root - H, root + H))
            # The finite difference defines the API; its O(h^2) bias is not roundoff.
            bias = abs(second - root)
            assert bias < (mp.mpf("0.00002") if apsis else mp.mpf("1e-9"))
            return root, rising, slope, bias
        a, ga = b, gb
    message = "no lunar event bracketed"
    raise RuntimeError(message)

def row(function: str, variant: str, start: float, value: mp.mpf | None,
        tolerance: mp.mpf) -> str:
    """Format one field row using the existing values.tsv columns."""
    fields = [function, variant, repr(start), *(["-"] * 6)]
    if value is None:
        fields += ["InvalidInput:jd_tt", *(["-"] * 5)]
    else:
        fields += ["-", repr(float(value)), mp.nstr(value, 30), repr(float(tolerance)), "-", "-"]
    return "\t".join(fields)

def main() -> None:
    """Write thirty epochs, boundary errors, and route S diagnostics."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 40
    starts = [float(LOW + 1), float(HIGH - 21), 2451545.0, 2461041.5]
    starts += [float(LOW + 30 + (HIGH - LOW - 60) * i / 25) for i in range(26)]
    lines = []
    biases = []
    for apsis in (True, False):
        function = "next_moon_apsis" if apsis else "next_moon_node"
        flag = "perigee" if apsis else "ascending"
        for start in starts:
            root, rising, slope, bias = event(mp.mpf(start), apsis=apsis)
            biases.append(bias)
            tol = mp.mpf("1e-8") + mp.mpf("1e-11") / slope
            lines += [row(function, flag, start, mp.mpf(int(rising)), mp.mpf(0)),
                      row(function, "jd_tt", start, root, tol)]
            if apsis:
                lines.append(row(function, "distance", start, position(root, "distance"),
                                 mp.mpf("1e-6")))
        invalid = [float("nan"), float("inf"), float("-inf"), float(LOW - 1), float(HIGH + 1),
                   float(HIGH), float(HIGH) - 0.001]
        if apsis:
            invalid.append(float(LOW))
        lines.extend(row(function, "jd_tt", start, None, mp.mpf(0)) for start in invalid)
    header = [
        (f"# generator: tools/oracle/gen_moon_apsides.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; date {args.date}; precision 40 digits"),
        "# route O: stated scans and bisection; |y - o| <= tol; x '-' (no route X values)",
        "# bounds: time 1e-8 + 1e-11 / |g'| day; distance 1e-6 km; flags exact",
        ("# route S: findroot of exact distance derivative or latitude; "
         "apsis O(h^2) bias <= 2e-5 day"),
        f"# maximum route O/S time difference (day): {mp.nstr(max(biases), 12)}",
        "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\to_dec\ttol\tperiod\tx",
    ]
    path = ROOT / "tests" / "data" / "moon_apsides.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(header + lines) + "\n", encoding="utf-8")

if __name__ == "__main__":
    main()
