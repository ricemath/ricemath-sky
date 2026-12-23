"""Derivatives of the spherical-astronomy functions at 50 digits (mpmath).

The formulas are the textbook ones of spec/frames.yaml and spec/illumination.yaml, written
here again; the derivatives are taken by mpmath.diff on the formula, never read from the crate.
Writes tests/data/uncertain_reference.tsv. Run: python3 tools/oracle/uncertain_reference.py
Columns: function, output, inputs x0..x3, gradient g0..g3 (the gradient of that output).
The replay tolerance is relative 1e-9 (plus 1e-12 absolute near zero), see
tests/uncertain_reference.rs.
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

import mpmath

Real = Any

mp = mpmath


def ecl_ra(lon: Real, lat: Real, eps: Real) -> Real:
    """Return the formula of the spec."""
    x = mp.cos(lat) * mp.cos(lon)
    y = mp.cos(lat) * mp.sin(lon) * mp.cos(eps) - mp.sin(lat) * mp.sin(eps)
    return mp.atan2(y, x)


def ecl_dec(lon: Real, lat: Real, eps: Real) -> Real:
    """Return the formula of the spec."""
    return mp.asin(mp.sin(lat) * mp.cos(eps) + mp.cos(lat) * mp.sin(eps) * mp.sin(lon))


def hor_az(h: Real, d: Real, p: Real) -> Real:
    """Return the formula of the spec."""
    x = mp.sin(d) * mp.cos(p) - mp.cos(d) * mp.sin(p) * mp.cos(h)
    y = -mp.cos(d) * mp.sin(h)
    return mp.atan2(y, x)


def hor_alt(h: Real, d: Real, p: Real) -> Real:
    """Return the formula of the spec."""
    return mp.asin(mp.sin(p) * mp.sin(d) + mp.cos(p) * mp.cos(d) * mp.cos(h))


def sep(a1: Real, d1: Real, a2: Real, d2: Real) -> Real:
    """Return the formula of the spec."""
    da = a2 - a1
    num = mp.hypot(
        mp.cos(d2) * mp.sin(da),
        mp.cos(d1) * mp.sin(d2) - mp.sin(d1) * mp.cos(d2) * mp.cos(da),
    )
    return mp.atan2(num, mp.sin(d1) * mp.sin(d2) + mp.cos(d1) * mp.cos(d2) * mp.cos(da))


def phase(e: Real, s: Real, d: Real) -> Real:
    """Return the formula of the spec."""
    return mp.atan2(s * mp.sin(e), d - s * mp.cos(e))


def fraction(a: Real) -> Real:
    """Return the formula of the spec."""
    return mp.cos(a / 2) ** 2


ECL = [(1.0, 0.3, 0.409), (4.2, -0.7, 0.4091), (2.5, 0.1, 0.4)]
HOR = [(0.7, 0.2, 0.8), (2.0, -0.4, 0.5), (5.0, 0.9, -0.6)]
CASES = [
    ("ecliptic_to_equatorial", ecl_ra, 0, ECL),
    ("ecliptic_to_equatorial", ecl_dec, 1, ECL),
    ("equatorial_to_horizontal", hor_az, 0, HOR),
    ("equatorial_to_horizontal", hor_alt, 1, HOR),
    (
        "angular_separation",
        sep,
        0,
        [(1.0, 0.3, 1.4, -0.2), (3.0, 0.8, 2.2, 0.6), (0.1, -0.5, 5.9, 0.4)],
    ),
    ("phase_angle", phase, 0, [(1.0, 149597870.7, 384400.0), (2.5, 149597870.7, 380000.0)]),
    ("illuminated_fraction", fraction, 0, [(0.5,), (2.0,), (3.0,)]),
]


def main() -> None:
    """Write the TSV."""
    rows = []
    with mp.workdps(50):
        for name, fn, out, points in CASES:
            for pt in points:
                x = [mp.mpf(v) for v in pt]
                grad = []
                for i in range(len(x)):
                    order = tuple(1 if j == i else 0 for j in range(len(x)))
                    grad.append(mp.nstr(mp.diff(fn, x, order), 25))
                pad = [""] * (4 - len(pt))
                rows.append([name, str(out), *[repr(v) for v in pt], *pad, *grad, *pad])
    path = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
    head = [
        f"# generator: tools/oracle/uncertain_reference.py 1.0; mpmath {mp.__version__}; 50 digits",
        "# columns: function output x0 x1 x2 x3 g0 g1 g2 g3 (gradient of that output)",
        "function\toutput\tx0\tx1\tx2\tx3\tg0\tg1\tg2\tg3",
    ]
    body = ["\t".join(r) for r in rows]
    path.write_text("\n".join([*head, *body]) + "\n", encoding="utf-8")
    sys.stdout.write(f"{len(rows)} rows -> {path}\n")


if __name__ == "__main__":
    main()
